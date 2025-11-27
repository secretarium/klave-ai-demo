use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::mcp_types::{McpTool, ToolCallResult};
use crate::ledger_sessions::LedgerSessions;
use crate::ledger_servers::LedgerServers;
use crate::mcp_client_wrapper::create_mcp_client;

const DEBUG_LOG_TOOLS: bool = false; // set false to silence debug logging

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListToolsInput {
    pub session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallToolInput {
    pub session_id: String,
    pub tool_name: String,
    pub arguments: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolListResponse {
    pub tools: Vec<McpTool>,
}

// New: update tools transaction input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateToolsInput {
    pub server_id: String,
    pub tools: Vec<McpTool>,
}

pub fn list_tools(session_id: &str) -> Result<ToolListResponse, String> {
    // Guard: detect accidental log contamination in session_id
    if session_id.contains("tools/list request") || session_id.contains("raw response") {
        return Err(format!("Invalid session id (contains diagnostic log text): {}", session_id));
    }
    let sessions = LedgerSessions::load()
        .map_err(|e| format!("Failed to load sessions: {}", e))?;
    let session = sessions.get_session(session_id)
        .ok_or_else(|| format!("Session not found: {}", session_id))?;
    let servers = LedgerServers::load()
        .map_err(|e| format!("Failed to load servers: {}", e))?;
    let server = servers.get_server(&session.server_id)
        .ok_or_else(|| format!("Server not found: {}", session.server_id))?;

    // Create unified MCP client based on server URL scheme
    let client = create_mcp_client(&server.url, Some(server.auth_config.clone()))
        .map_err(|e| format!("Failed to create MCP client: {}", e))?;

    // Create MCP request
    let request = serde_json::json!({
        "jsonrpc": "2.0",
        "id": crate::utils::generate_request_id(),
        "method": "tools/list",
        "params": {}
    });
    let request_str = request.to_string();
    if DEBUG_LOG_TOOLS { let _ = klave::notifier::send_string(&format!("[mcp_tools] tools/list request: {}", request_str)); }

    // Use unified client to make the request
    let response = client.mcp_tool_list(request_str)
        .map_err(|e| format!("Failed to call MCP server: {}", e))?;

    if DEBUG_LOG_TOOLS { 
        let snippet: String = response.chars().take(400).collect(); 
        let _ = klave::notifier::send_string(&format!("[mcp_tools] raw response (len={}, first 400): {}", response.len(), snippet)); 
    }

    // Handle empty response body (null case)
    if response.is_empty() {
        return Err("Empty response body received from MCP server".to_string());
    }

    // Handle SSE (Server-Sent Events) format response using improved parser
    let json_data = if response.starts_with("event:") || response.contains("data:") {
        // Use the improved SSE parser from mcp_session
        crate::mcp_session::extract_json_from_sse(&response)
            .map_err(|e| format!("Failed to extract JSON from SSE response: {}", e))?
    } else {
        // Plain JSON response
        response.to_string()
    };

    let response_data: Value = serde_json::from_str(&json_data)
        .map_err(|e| format!("Failed to parse JSON response: {}", e))?;

    if let Some(result) = response_data.get("result") {
        if let Some(tools_array) = result.get("tools") {
            let mut tools: Vec<McpTool> = serde_json::from_value(tools_array.clone())
                .map_err(|e| format!("Failed to parse tools: {}", e))?;

            // Apply session-specific tool filtering
            let sessions = LedgerSessions::load()
                .map_err(|e| format!("Failed to load sessions: {}", e))?;
            let session = sessions.get_session(session_id)
                .ok_or_else(|| format!("Session not found: {}", session_id))?;
            
            // Filter tools based on session preferences
            if let Some(disabled_tools) = &session.disabled_tools {
                tools.retain(|t| !disabled_tools.contains(&t.name));
            }
                
            if DEBUG_LOG_TOOLS { let _ = klave::notifier::send_string(&format!("[mcp_tools] parsed {} tools", tools.len())); }
            return Ok(ToolListResponse { tools });
        } else if DEBUG_LOG_TOOLS { let _ = klave::notifier::send_string("[mcp_tools] 'result' present but missing 'tools'"); }
    } else if DEBUG_LOG_TOOLS { let _ = klave::notifier::send_string("[mcp_tools] missing 'result' field"); }

    Err("Invalid response format".to_string())
}

pub fn call_tool(session_id: &str, tool_name: &str, arguments: &Value) -> Result<ToolCallResult, String> {
    let sessions = LedgerSessions::load()
        .map_err(|e| format!("Failed to load sessions: {}", e))?;
    
    let session = sessions.get_session(session_id)
        .ok_or_else(|| format!("Session not found: {}", session_id))?;

    let servers = LedgerServers::load()
        .map_err(|e| format!("Failed to load servers: {}", e))?;
    
    let server = servers.get_server(&session.server_id)
        .ok_or_else(|| format!("Server not found: {}", session.server_id))?;

    // Create unified MCP client based on server URL scheme
    let client = create_mcp_client(&server.url, Some(server.auth_config.clone()))
        .map_err(|e| format!("Failed to create MCP client: {}", e))?;

    // Create MCP request
    let request = serde_json::json!({
        "jsonrpc": "2.0",
        "id": crate::utils::generate_request_id(),
        "method": "tools/call",
        "params": {
            "name": tool_name,
            "arguments": arguments
        }
    });

    // Use unified client to make the request
    let response = client.mcp_tool_call(request.to_string())
        .map_err(|e| format!("Failed to call MCP server: {}", e))?;

    // Handle empty response body (null case)
    if response.is_empty() {
        return Err("Empty response body received from MCP server".to_string());
    }

    // Handle SSE (Server-Sent Events) format response using improved parser
    let json_data = if response.starts_with("event:") || response.contains("data:") {
        // Use the improved SSE parser from mcp_session
        crate::mcp_session::extract_json_from_sse(&response)
            .map_err(|e| format!("Failed to extract JSON from SSE response: {}", e))?
    } else {
        // Plain JSON response
        response.to_string()
    };

    let response_data: Value = serde_json::from_str(&json_data)
        .map_err(|e| format!("Failed to parse JSON response: {}", e))?;

    if let Some(result) = response_data.get("result") {
        let tool_result: ToolCallResult = serde_json::from_value(result.clone())
            .map_err(|e| format!("Failed to parse tool result: {}, {}", e, json_data))?;
        
        return Ok(tool_result);
    }

    if let Some(error) = response_data.get("error") {
        return Err(format!("Tool call error: {}", error));
    }

    Err("Invalid response format".to_string())
}

