use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::mcp_types::{McpPrompt, PromptContent};
use crate::ledger_sessions::LedgerSessions;
use crate::ledger_servers::LedgerServers;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPromptsInput {
    pub session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPromptInput {
    pub session_id: String,
    pub prompt_name: String,
    pub arguments: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptListResponse {
    pub prompts: Vec<McpPrompt>,
}

pub fn list_prompts(session_id: &str) -> Result<PromptListResponse, String> {
    let sessions = LedgerSessions::load()
        .map_err(|e| format!("Failed to load sessions: {}", e))?;
    
    let session = sessions.get_session(session_id)
        .ok_or_else(|| format!("Session not found: {}", session_id))?;

    let servers = LedgerServers::load()
        .map_err(|e| format!("Failed to load servers: {}", e))?;
    
    let server = servers.get_server(&session.server_id)
        .ok_or_else(|| format!("Server not found: {}", session.server_id))?;

    // Create MCP request
    let request = serde_json::json!({
        "jsonrpc": "2.0",
        "id": crate::utils::generate_request_id(),
        "method": "prompts/list",
        "params": {}
    });

    // Create proper HTTP request using klave::https module
    let uri = server.url.parse::<http::Uri>()
        .map_err(|e| format!("Invalid server URL: {}", e))?;
    
    let http_request = http::Request::builder()
        .method("POST")
        .uri(uri)
        .header("Content-Type", "application/json")
        .body(request.to_string())
        .map_err(|e| format!("Failed to build request: {}", e))?;

    let response = klave::https::request(&http_request)
        .map_err(|e| format!("Failed to call server: {}", e))?;

    let response_body = response.body();
    
    // Handle empty response body (null case)
    if response_body.is_empty() {
        return Err("Empty response body received from MCP server".to_string());
    }

    // Handle SSE (Server-Sent Events) format response using improved parser
    let json_data = if response_body.starts_with("event:") || response_body.contains("data:") {
        // Use the improved SSE parser from mcp_session
        crate::mcp_session::extract_json_from_sse(response_body)
            .map_err(|e| format!("Failed to extract JSON from SSE response: {}", e))?
    } else {
        // Plain JSON response
        response_body.to_string()
    };

    let response_data: Value = serde_json::from_str(&json_data)
        .map_err(|e| format!("Failed to parse JSON response: {}", e))?;

    if let Some(result) = response_data.get("result") {
        if let Some(prompts_array) = result.get("prompts") {
            let prompts: Vec<McpPrompt> = serde_json::from_value(prompts_array.clone())
                .map_err(|e| format!("Failed to parse prompts: {}", e))?;
            
            return Ok(PromptListResponse { prompts });
        }
    }

    Err("Invalid response format".to_string())
}

pub fn get_prompt(session_id: &str, prompt_name: &str, arguments: &Option<Value>) -> Result<PromptContent, String> {
    let sessions = LedgerSessions::load()
        .map_err(|e| format!("Failed to load sessions: {}", e))?;
    
    let session = sessions.get_session(session_id)
        .ok_or_else(|| format!("Session not found: {}", session_id))?;

    let servers = LedgerServers::load()
        .map_err(|e| format!("Failed to load servers: {}", e))?;
    
    let server = servers.get_server(&session.server_id)
        .ok_or_else(|| format!("Server not found: {}", session.server_id))?;

    // Create MCP request
    let mut params = serde_json::json!({
        "name": prompt_name
    });

    if let Some(args) = arguments {
        params["arguments"] = args.clone();
    }

    let request = serde_json::json!({
        "jsonrpc": "2.0",
        "id": crate::utils::generate_request_id(),
        "method": "prompts/get",
        "params": params
    });

    // Create proper HTTP request using klave::https module
    let uri = server.url.parse::<http::Uri>()
        .map_err(|e| format!("Invalid server URL: {}", e))?;
    
    let http_request = http::Request::builder()
        .method("POST")
        .uri(uri)
        .header("Content-Type", "application/json")
        .body(request.to_string())
        .map_err(|e| format!("Failed to build request: {}", e))?;

    let response = klave::https::request(&http_request)
        .map_err(|e| format!("Failed to call server: {}", e))?;

    let response_body = response.body();
    
    // Handle empty response body (null case)
    if response_body.is_empty() {
        return Err("Empty response body received from MCP server".to_string());
    }

    // Handle SSE (Server-Sent Events) format response using improved parser
    let json_data = if response_body.starts_with("event:") || response_body.contains("data:") {
        // Use the improved SSE parser from mcp_session
        crate::mcp_session::extract_json_from_sse(response_body)
            .map_err(|e| format!("Failed to extract JSON from SSE response: {}", e))?
    } else {
        // Plain JSON response
        response_body.to_string()
    };

    let response_data: Value = serde_json::from_str(&json_data)
        .map_err(|e| format!("Failed to parse JSON response: {}", e))?;

    if let Some(result) = response_data.get("result") {
        let prompt_content: PromptContent = serde_json::from_value(result.clone())
            .map_err(|e| format!("Failed to parse prompt content: {}", e))?;
        
        return Ok(prompt_content);
    }

    if let Some(error) = response_data.get("error") {
        return Err(format!("Prompt get error: {}", error));
    }

    Err("Invalid response format".to_string())
}
