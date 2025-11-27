use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::mcp_types::{McpResource, ResourceContent};
use crate::ledger_sessions::LedgerSessions;
use crate::ledger_servers::LedgerServers;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListResourcesInput {
    pub session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadResourceInput {
    pub session_id: String,
    pub resource_uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceListResponse {
    pub resources: Vec<McpResource>,
}

pub fn list_resources(session_id: &str) -> Result<ResourceListResponse, String> {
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
        "method": "resources/list",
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
        if let Some(resources_array) = result.get("resources") {
            let resources: Vec<McpResource> = serde_json::from_value(resources_array.clone())
                .map_err(|e| format!("Failed to parse resources: {}", e))?;
            
            return Ok(ResourceListResponse { resources });
        }
    }

    Err("Invalid response format".to_string())
}

pub fn read_resource(session_id: &str, resource_uri: &str) -> Result<ResourceContent, String> {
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
        "method": "resources/read",
        "params": {
            "uri": resource_uri
        }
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
        if let Some(contents_array) = result.get("contents") {
            if let Some(first_content) = contents_array.as_array().and_then(|arr| arr.first()) {
                let resource_content: ResourceContent = serde_json::from_value(first_content.clone())
                    .map_err(|e| format!("Failed to parse resource content: {}", e))?;
                
                return Ok(resource_content);
            }
        }
    }

    if let Some(error) = response_data.get("error") {
        return Err(format!("Resource read error: {}", error));
    }

    Err("Invalid response format".to_string())
}
