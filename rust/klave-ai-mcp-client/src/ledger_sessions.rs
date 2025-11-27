use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::mcp_types::{SessionInfo, SessionStatus, McpServerCapabilities};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerSessions {
    pub sessions: HashMap<String, SessionInfo>,
}

impl LedgerSessions {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    pub fn load() -> Result<Self, String> {
        match klave::ledger::get_table("mcp_sessions").get("ALL") {
            Ok(data) => {
                if !data.is_empty() {
                    serde_json::from_slice(&data)
                        .map_err(|e| format!("Failed to deserialize sessions: {}", e))
                } else {
                    Ok(Self::new())
                }
            }
            Err(_) => Ok(Self::new()),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let data = serde_json::to_vec(self)
            .map_err(|e| format!("Failed to serialize sessions: {}", e))?;
        
        klave::ledger::get_table("mcp_sessions").set("ALL", &data)
            .map_err(|e| format!("Failed to write to ledger: {}", e))
    }

    pub fn create_session(
        &mut self,
        session_id: &str,
        server_id: &str,
        status: SessionStatus,
        capabilities: McpServerCapabilities,
    ) -> Result<(), String> {
        let session_info = SessionInfo {
            session_id: session_id.to_string(),
            server_id: server_id.to_string(),
            status,
            capabilities,
            created_at: crate::utils::current_timestamp(),
            last_activity: crate::utils::current_timestamp(),
            disabled_tools: None,
        };

        self.sessions.insert(session_id.to_string(), session_info);
        self.save()?;
        
        Ok(())
    }

    pub fn get_session(&self, session_id: &str) -> Option<SessionInfo> {
        self.sessions.get(session_id).cloned()
    }

    pub fn update_session_status(&mut self, session_id: &str, status: SessionStatus) -> Result<(), String> {
        match self.sessions.get_mut(session_id) {
            Some(session) => {
                session.status = status;
                session.last_activity = crate::utils::current_timestamp();
                self.save()?;
                Ok(())
            }
            None => Err(format!("Session not found: {}", session_id)),
        }
    }

    pub fn update_last_activity(&mut self, session_id: &str) -> Result<(), String> {
        match self.sessions.get_mut(session_id) {
            Some(session) => {
                session.last_activity = crate::utils::current_timestamp();
                self.save()?;
                Ok(())
            }
            None => Err(format!("Session not found: {}", session_id)),
        }
    }

    pub fn update_tool_availability(&mut self, session_id: &str, tool_name: &str, enabled: bool) -> Result<(), String> {
        match self.sessions.get_mut(session_id) {
            Some(session) => {
                if session.disabled_tools.is_none() {
                    session.disabled_tools = Some(std::collections::HashSet::new());
                }
                
                let disabled_tools = match session.disabled_tools.as_mut() {
                    Some(tools) => tools,
                    None => {
                        return Err("Failed to access disabled_tools".to_string());
                    }
                };
                
                if enabled {
                    disabled_tools.remove(tool_name);
                } else {
                    disabled_tools.insert(tool_name.to_string());
                }
                session.last_activity = crate::utils::current_timestamp();

                self.save()?;
                Ok(())
            }
            None => Err(format!("Session not found: {}", session_id)),
        }
    }

    pub fn close_session(&mut self, session_id: &str) -> Result<(), String> {
        match self.sessions.remove(session_id) {
            Some(_) => {
                self.save()?;
                Ok(())
            }
            None => Err(format!("Session not found: {}", session_id)),
        }
    }

    pub fn list_active_sessions(&self) -> Vec<SessionInfo> {
        self.sessions
            .values()
            .filter(|session| matches!(session.status, SessionStatus::Connected))
            .cloned()
            .collect()
    }

    pub fn cleanup_expired_sessions(&mut self, expiry_seconds: u64) -> Result<usize, String> {
        let current_time = crate::utils::current_timestamp_secs();
        let mut expired_sessions = Vec::new();

        for (session_id, session) in &self.sessions {
            if let Ok(last_activity_secs) = session.last_activity.parse::<u64>() {
                if current_time - last_activity_secs > expiry_seconds {
                    expired_sessions.push(session_id.clone());
                }
            }
        }

        let count = expired_sessions.len();
        for session_id in expired_sessions {
            self.sessions.remove(&session_id);
        }

        if count > 0 {
            self.save()?;
        }

        Ok(count)
    }
}
