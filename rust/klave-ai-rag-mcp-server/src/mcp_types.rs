use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// JSON-RPC 2.0 Error Codes
pub const PARSE_ERROR: i32 = -32700;        // Invalid JSON was received by the server
pub const INVALID_REQUEST: i32 = -32600;    // The JSON sent is not a valid Request object
pub const METHOD_NOT_FOUND: i32 = -32601;   // The method does not exist / is not available
pub const INVALID_PARAMS: i32 = -32602;     // Invalid method parameter(s)
pub const INTERNAL_ERROR: i32 = -32603;     // Internal JSON-RPC error

// Application-specific error codes (from -32000 to -32099)
pub const SERVER_ERROR: i32 = -32000;       // Generic server error
pub const DATABASE_ERROR: i32 = -32001;     // Database operation failed
pub const MODEL_ERROR: i32 = -32002;        // AI model operation failed
pub const RESOURCE_NOT_FOUND: i32 = -32003; // Requested resource not found
pub const AUTHENTICATION_ERROR: i32 = -32004; // Authentication failed
pub const AUTHORIZATION_ERROR: i32 = -32005;  // Authorization failed

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest<T> 
{
    pub jsonrpc: String,
    pub id: String,
    pub method: String,
    pub params: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse<T> 
{
    pub jsonrpc: String,
    pub id: String,
    pub result: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPToolCallInput {
    #[serde(rename = "agentPrompt")]
    pub agent_prompt: String,

    #[serde(rename = "nChunks")]
    pub n_chunks: i32,

    #[serde(rename = "contextWindow")]
    pub context_window: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RagChunkDetail {
    pub content: String,
    pub filename: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RagChunkDetailWithContext {
    pub content: String,
    pub filename: String,
    pub chunk_id: i32,
    pub previous_content: Option<String>,
    pub next_content: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextContent {
    #[serde(rename = "type")]
    pub content_type: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPToolCallOutput {
    pub content: Vec<TextContent>,
    #[serde(rename = "isError")]
    pub is_error: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPToolCall {
    #[serde(alias = "token_id")] // Accept both jwt_token and token_id for backward compatibility
    pub jwt_token: String,
    pub name: String,
    pub arguments: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPToolListInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPToolListResult {
    pub tools: Vec<MCPToolDescription>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPToolDescription {
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "inputSchema")]
    pub input_schema: Vec<MCPToolArg>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPToolArg {
    pub name: String,
    pub arg_type: String,
    pub description: String,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPInitializeResult {
    pub session_id: String,
    pub capabilities: MCPServerCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcError<T> {
    pub jsonrpc: String,
    pub id: Option<String>,
    pub error: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPError {
    pub code: i32,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPServerCapabilities {
    pub tools: Option<ToolCapabilities>,
    pub resources: Option<ResourceCapabilities>,
    pub prompts: Option<PromptCapabilities>,
    pub logging: Option<LoggingCapabilities>,
    pub sampling: Option<SamplingCapabilities>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCapabilities {
    #[serde(rename = "listChanged")]
    pub list_changed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceCapabilities {
    pub subscribe: Option<bool>,
    #[serde(rename = "listChanged")]
    pub list_changed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptCapabilities {
    #[serde(rename = "listChanged")]
    pub list_changed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingCapabilities {
    pub level: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamplingCapabilities {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientInfo {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Roots {
    #[serde(rename = "listChanged")]
    pub list_changed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capabilities {
    pub roots: Option<Roots>,
    pub sampling: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPClientInitializeInput {
    #[serde(rename = "protocolVersion")]
    pub protocol_version: String,
    pub capabilities: Capabilities,
    #[serde(rename = "clientInfo")]
    pub client_info: ClientInfo,
}
