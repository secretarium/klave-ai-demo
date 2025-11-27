use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::mcp_types::McpTool;
use crate::mcp_tools;
use crate::ledger_sessions::LedgerSessions;
use crate::ledger_servers::LedgerServers;
use crate::klave_ai::{GraphInitExecutionContextInput};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmContextCreateInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
    pub context: GraphInitExecutionContextInput,
    pub session_ids: Vec<String>, // MCP sessions to integrate
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmContextInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
    pub context_name: String,
    pub session_ids: Option<Vec<String>>,
    pub user_prompt: Option<String>,
    pub nb_pieces: Option<i32>,
    pub role: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphSaveComponentInput {
    pub name: String,
    pub metadata: ComponentMetadata,
    pub encryption_type: String,
    pub encryption_key: Vec<u8>,
    pub hash_type: String,
    pub hash: Vec<u8>,
    pub is_loaded: bool,
    pub access: String,
    pub inactivity_timeout: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentMetadata {
    #[serde(rename = "type")]
    pub component_type: String,
    pub local_path: String,
    pub url: String,
    pub description: ComponentDescription,
    pub format: String,
    pub engine_type: String,
    pub engine_config: EngineConfig,
    pub tensor_type: String,
    pub dependencies: Vec<String>,
    pub parent_component: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentDescription {
    pub brief: String,
    pub task: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfig {
    pub multimodal: bool,
    pub server_name: String,
    pub server_port: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphLoadByNameInput {
    pub model_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmToolCall {
    pub id: String,
    pub function: LlmFunctionCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmFunctionCall {
    pub name: String,
    pub arguments: String, // JSON string
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmToolDefinition {
    #[serde(rename = "type")]
    pub tool_type: String, // "function"
    pub function: LlmFunctionDefinition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmFunctionDefinition {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

// Helper: deterministic short alias for long tool names
fn alias_tool_name(original: &str) -> (String, bool) {
    const MAX_LEN: usize = 60; // stay well under 64 limit
    if original.len() <= MAX_LEN { return (original.to_string(), false); }
    // Simple FNV-1a 32-bit hash
    let mut hash: u32 = 0x811c9dc5;
    for b in original.as_bytes() { hash ^= *b as u32; hash = hash.wrapping_mul(0x01000193); }
    // Build compressed prefix from segments
    let mut prefix = String::new();
    for seg in original.split(|c: char| c == '-' || c == '_' ) {
        if seg.is_empty() { continue; }
        let take = seg.chars().take(4).collect::<String>();
        if prefix.len() + take.len() + 1 >= 40 { break; }
        if !prefix.is_empty() { prefix.push('_'); }
        prefix.push_str(&take);
    }
    if prefix.is_empty() { prefix = original.chars().take(12).collect(); }
    let alias = format!("{}_{}", prefix, format!("{:08x}", hash));
    let final_alias = if alias.len() > MAX_LEN { alias[..MAX_LEN].to_string() } else { alias };
    (final_alias, true)
}

// Resolve alias back to original tool name by checking against available tools
pub fn resolve_tool_alias(alias_name: &str, session_ids: &[String]) -> Result<String, String> {
    let sessions = LedgerSessions::load()
        .map_err(|e| format!("Failed to load sessions: {}", e))?;
    
    // Collect all tools from specified sessions
    for session_id in session_ids {
        if sessions.get_session(session_id).is_some() {
            match mcp_tools::list_tools(session_id) {
                Ok(tool_response) => {
                    // Check each tool to see if the alias matches
                    for tool in &tool_response.tools {
                        let (generated_alias, was_aliased) = alias_tool_name(&tool.name);
                        if was_aliased && generated_alias == alias_name {
                            return Ok(tool.name.clone());
                        }
                        // Also check if it's already the original name
                        if tool.name == alias_name {
                            return Ok(tool.name.clone());
                        }
                    }
                },
                Err(_) => continue, // Skip failed sessions
            }
        }
    }
    
    // If no mapping found, return the name as-is (might be original name)
    Ok(alias_name.to_string())
}

// Convert MCP tools to LLM tool definitions with aliasing
pub fn convert_mcp_tools_to_llm_format(mcp_tools: &[McpTool]) -> Vec<LlmToolDefinition> {
    mcp_tools
        .iter()
        .map(|tool| {
            let (alias, aliased) = alias_tool_name(&tool.name);
            let mut description = tool.description.clone().unwrap_or_else(|| "No description available".to_string());
            if aliased {
                description = format!("{}\n(Alias: '{}' maps to original '{}')", description, alias, tool.name);
            }
            LlmToolDefinition {
                tool_type: "function".to_string(),
                function: LlmFunctionDefinition {
                    name: alias,
                    description,
                    parameters: tool.input_schema.clone(),
                },
            }
        })
        .collect()
}

/// Add MCP tools directly to the LLM context using the new SDK tool management
pub fn add_tools_to_llm_context(context_name: &str, session_ids: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    // First clear any existing tools
    match klave::llm::inference::clear_tools(context_name) {
        Ok(_) => {},
        Err(err) => {
            return Err(format!("Failed to clear existing tools from context '{}': {}", context_name, err).into());
        }
    }

    for session_id in session_ids {
        let sessions = LedgerSessions::load()?;
        let session = sessions.get_session(session_id)
            .ok_or(format!("Session '{}' not found", session_id))?;

        let servers = LedgerServers::load().map_err(|_| "Failed to load servers")?;
        let _server = servers.get_server(&session.server_id)
            .ok_or(format!("Server '{}' not found", session.server_id))?;

        // Get tools from the MCP server
        let tools = match mcp_tools::list_tools(session_id) {
            Ok(tools) => tools,
            Err(err) => {
                klave::notifier::send_string(&format!(
                    "Warning: Failed to get tools from session '{}': {}, skipping",
                    session_id, err
                ));
                continue;
            }
        };

        // Add each tool to the LLM context
        for tool in tools.tools {
            if session.disabled_tools.as_ref().map_or(false, |set| set.contains(&tool.name)) {
                continue;
            }
            
            let tool_name = format!("{}", tool.name); // Use original name for logging
            
            // Convert MCP tool schema to JSON string
            let parameters_schema = match serde_json::to_string(&tool.input_schema) {
                Ok(schema) => schema,
                Err(err) => {
                    klave::notifier::send_string(&format!(
                        "Warning: Failed to serialize schema for tool '{}': {}, skipping",
                        tool.name, err
                    ));
                    continue;
                }
            };

            // Add the tool to the LLM context
            let description = tool.description.as_deref().unwrap_or("No description available");
            match klave::llm::inference::add_tool(context_name, &tool_name, description, &parameters_schema) {
                Ok(_) => (),
                Err(err) => {
                    klave::notifier::send_string(&format!(
                        "Warning: Failed to add tool '{}' to LLM context '{}': {}, skipping",
                        tool_name, context_name, err
                    ));
                }
            }
        }
    }

    Ok(())
}

/// Resolve tool alias back to original MCP tool name and session
pub fn resolve_tool_call(tool_name: &str, session_ids: &[String]) -> Result<(String, String), Box<dyn std::error::Error>> {
    // Tool names are prefixed with session_id, so we need to extract it
    for session_id in session_ids {
        let expected_prefix = format!("{}_", session_id);
        if tool_name.starts_with(&expected_prefix) {
            let original_tool_name = match tool_name.strip_prefix(&expected_prefix) {
                Some(name) => name.to_string(),
                None => {
                    return Err(format!("Failed to extract tool name from '{}'", tool_name).into());
                }
            };
            return Ok((session_id.clone(), original_tool_name));
        }
    }
    
    Err(format!("Tool '{}' not found in any of the provided sessions", tool_name).into())
}

// Input for tool calls with alias resolution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallWithAliasInput {
    pub session_ids: Vec<String>, // Sessions where tools are available
    pub tool_name: String,        // Could be alias or original name
    pub arguments: Value,
}

// Call tool with automatic alias resolution
pub fn call_tool_with_alias_resolution(input: ToolCallWithAliasInput) -> Result<crate::mcp_types::ToolCallResult, String> {
    // Resolve alias to original name
    let original_tool_name = resolve_tool_alias(&input.tool_name, &input.session_ids)?;
    
    // Find which session has this tool
    let sessions = LedgerSessions::load()
        .map_err(|e| format!("Failed to load sessions: {}", e))?;
    
    for session_id in &input.session_ids {
        if sessions.get_session(session_id).is_some() {
            match mcp_tools::list_tools(session_id) {
                Ok(tool_response) => {
                    // Check if this session has the tool
                    if tool_response.tools.iter().any(|tool| tool.name == original_tool_name) {
                        // Call the tool using the original name
                        return mcp_tools::call_tool(session_id, &original_tool_name, &input.arguments);
                    }
                },
                Err(_) => continue, // Skip failed sessions
            }
        }
    }
    
    Err(format!("Tool '{}' (resolved from '{}') not found in any of the specified sessions", original_tool_name, input.tool_name))
}
