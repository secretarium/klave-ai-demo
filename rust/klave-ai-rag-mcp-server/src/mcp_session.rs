use serde::{Serialize, Deserialize};

use crate::mcp_types::ClientInfo;

const SESSIONS_TABLE: &str = "JL_SessionTable";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpSession {
    pub session_id: String,
    pub client_info: Option<ClientInfo>,
    pub created_at: u64,
    pub initialized: bool,
    // Add more fields as needed (capabilities, status, etc.)
}

pub fn create_session(session: &McpSession) -> Result<&str, String> {
    klave::ledger::get_table(SESSIONS_TABLE).set(&session.session_id, serde_json::to_string(session).unwrap().as_bytes()).unwrap();
    Ok(&session.session_id)
}

pub fn get_session(session_id: &str) -> Result<Option<McpSession>, String> {
    let data = match klave::ledger::get_table(SESSIONS_TABLE).get(session_id) {
        Ok(data) => data,
        Err(e) => return Err(format!("Error retrieving session: {}", e)),
    };
    Ok(serde_json::from_slice::<McpSession>(&data).ok())
}
