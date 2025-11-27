use serde::{Deserialize, Serialize};
use crate::mcp_types::{McpServerCapabilities, SessionStatus, SessionInfo};
use crate::ledger_sessions::LedgerSessions;
use crate::mcp_client_wrapper::create_mcp_client;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitializeInput {
    pub server_id: String,
    pub capabilities: McpServerCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusInput {
    pub session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloseInput {
    pub session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInput {
    pub session_id: String,
    pub tool_name: String,
    pub enabled: bool,
}

pub fn mcp_server_initialize(server_url: &str, init_config: &crate::mcp_types::InitConfig, auth_config: &crate::mcp_types::AuthConfig) -> Result<McpServerCapabilities, String> {
    // Create unified MCP client based on server URL scheme
    let client = create_mcp_client(server_url, Some(auth_config.clone()))
        .map_err(|e| format!("Failed to create MCP client: {}", e))?;

    // Step 1: MCP initialization request
    let init_request = serde_json::json!({
        "jsonrpc": "2.0",
        "id": "1",
        "method": "initialize",
        "params": {
            "protocolVersion": init_config.protocol_version,
            "capabilities": {
                "roots": { "listChanged": init_config.capabilities.roots.as_ref().and_then(|r| r.list_changed).unwrap_or(true) },
                "sampling": {}
            },
            "clientInfo": {
                "name": init_config.client_info.name,
                "version": init_config.client_info.version,
            }
        }
    });

    // Use unified client to make the request
    let response = client.mcp_initialize(init_request.to_string())
        .map_err(|e| format!("MCP initialization failed: {}", e))?;

    // Step 2: Parse server response for capabilities
    let capabilities = parse_mcp_init_response(&response)?;

    // Step 3: Send "initialized" notification to complete handshake
    send_initialized_notification_unified(&client)?;

    Ok(capabilities)
}

fn parse_mcp_init_response(response_body: &str) -> Result<McpServerCapabilities, String> {
    // Handle empty response body (null case)
    if response_body.is_empty() {
        return Err("Empty response body received from MCP server".to_string());
    }

    // Handle SSE (Server-Sent Events) format response
    let json_data = if response_body.starts_with("event:") || response_body.contains("data:") {
        // Extract JSON from SSE format
        extract_json_from_sse(response_body)?
    } else {
        // Plain JSON response
        response_body.to_string()
    };

    let response_json: serde_json::Value = serde_json::from_str(&json_data)
        .map_err(|e| format!("Invalid JSON response: {}", e))?;

    if let Some(error) = response_json.get("error") {
        return Err(format!("MCP server error: {}", error));
    }

    let result = response_json.get("result")
        .ok_or_else(|| "No result in MCP response".to_string())?;

    let server_capabilities = result.get("capabilities")
        .ok_or_else(|| "No capabilities in MCP response".to_string())?;

    // Parse server capabilities
    let tools = server_capabilities.get("tools").map(|_| 
        crate::mcp_types::ToolCapabilities { list_changed: Some(true) }
    );
    
    let resources = server_capabilities.get("resources").map(|_| 
        crate::mcp_types::ResourceCapabilities { 
            subscribe: Some(true), 
            list_changed: Some(true) 
        }
    );
    
    let prompts = server_capabilities.get("prompts").map(|_| 
        crate::mcp_types::PromptCapabilities { list_changed: Some(true) }
    );
    
    let logging = server_capabilities.get("logging").map(|l| 
        crate::mcp_types::LoggingCapabilities { 
            level: l.get("level").and_then(|v| v.as_str()).map(|s| s.to_string()) 
        }
    );
    
    let sampling = server_capabilities.get("sampling").map(|_| 
        crate::mcp_types::SamplingCapabilities {}
    );

    Ok(McpServerCapabilities {
        tools,
        resources,
        prompts,
        logging,
        sampling,
    })
}

pub fn extract_json_from_sse(sse_data: &str) -> Result<String, String> {
    // Handle empty SSE data
    if sse_data.is_empty() {
        return Err("Empty SSE data provided".to_string());
    }

    // Parse SSE format: look for "data: " lines and extract JSON
    for line in sse_data.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("data: ") {
            let json_part = &trimmed[6..]; // Remove "data: " prefix
            if json_part.starts_with("{") && json_part.ends_with("}") {
                return Ok(json_part.to_string());
            }
        }
    }
    
    // Fallback: try to extract first JSON object (existing logic)
    extract_first_json_object(sse_data)
        .ok_or_else(|| "No valid JSON found in SSE response".to_string())
}

fn send_initialized_notification_unified(client: &Box<dyn crate::mcp_client_wrapper::McpClient>) -> Result<(), String> {
    // Step 3: Send "initialized" notification to complete the MCP handshake
    let initialized_notification = serde_json::json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    });

    // Use unified client - note: there's no specific "initialized" method, so we'll use a generic approach
    // This is a notification, so we don't expect a response
    // For now, we'll use mcp_initialize method but this should ideally be a separate notification method
    let _ = client.mcp_initialize(initialized_notification.to_string())
        .map_err(|e| format!("Failed to send initialized notification: {}", e))?;

    Ok(())
}

pub fn initialize_session(server_id: &str, capabilities: &McpServerCapabilities) -> Result<SessionInfo, String> {
    // Persist session
    let session_id = crate::utils::generate_uuid();
    let mut sessions = match LedgerSessions::load() {
        Ok(sessions) => sessions,
        Err(err) => {
            klave::notifier::send_string(&format!("Failed to load sessions, creating new: {}", err));
            LedgerSessions::new()
        }
    };
    sessions.create_session(&session_id, server_id, SessionStatus::Connected, capabilities.clone())?;

    Ok(SessionInfo {
        session_id: session_id.clone(),
        server_id: server_id.to_string(),
        status: SessionStatus::Connected,
        capabilities: capabilities.clone(),
        created_at: crate::utils::current_timestamp_secs().to_string(),
        last_activity: crate::utils::current_timestamp_secs().to_string(),
        disabled_tools: None,
    })
}

pub fn get_session_status(session_id: &str) -> Result<SessionInfo, String> {
    let sessions = LedgerSessions::load()
        .map_err(|e| format!("Failed to load sessions: {}", e))?;
    
    sessions.get_session(session_id)
        .ok_or_else(|| format!("Session not found: {}", session_id))
        .map(|s| s.clone())
}

pub fn update_session(session_id: &str, tool_name: &str, enabled: bool) -> Result<(), String> {
    let mut sessions = LedgerSessions::load()
        .map_err(|e| format!("Failed to load sessions: {}", e))?;

    sessions.update_tool_availability(session_id, tool_name, enabled)?;
    Ok(())
}

pub fn close_session(session_id: &str) -> Result<(), String> {
    let mut sessions = LedgerSessions::load()
        .map_err(|e| format!("Failed to load sessions: {}", e))?;
    
    sessions.close_session(session_id)?;
    Ok(())
}

fn extract_first_json_object(body: &str) -> Option<String> {
    // Find first '{' and attempt to match braces
    let bytes = body.as_bytes();
    let mut start_idx = None;
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'{' {
            start_idx = Some(i);
            break;
        }
    }
    let start = start_idx?;
    let mut depth: i32 = 0;
    for (i, b) in bytes.iter().enumerate().skip(start) {
        match *b {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 { return Some(body[start..=i].to_string()); }
            },
            _ => {}
        }
    }
    None
}
