use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Input/Output types for user management

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterTokenInput {
    #[serde(alias = "token_id")] // Accept both jwt_token and token_id for backward compatibility
    pub jwt_token: String,
    pub user_identifier: Option<String>, // Optional custom user identifier
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetContextsInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetSessionsInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssociateContextInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
    pub context_id: String,
    pub context_name: String,
    pub session_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanupInput {
    pub inactivity_threshold_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckTokenLimitInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetTokenLimitInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
    pub token_limit: u64, // tokens per period
    pub period_seconds: u64, // reset period in seconds
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUsageInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateContextUsageInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
    pub context_id: String,
    pub tokens_used: u64,
}

// Core data structures

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerUsers {
    pub users: HashMap<String, UserInfo>, // token_id -> UserInfo
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub token_id: String,
    pub user_identifier: String, // derived from token_id or provided
    pub contexts: Vec<ContextInfo>,
    pub created_at: u64,
    pub last_activity: u64,
    // Usage tracking
    pub token_limit: Option<u64>, // tokens per period (None = no limit)
    pub period_seconds: u64, // reset period in seconds (default 24h)
    pub current_usage: u64, // tokens consumed in current period
    pub usage_period_start: u64, // when current period started
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextInfo {
    pub context_id: String,
    pub context_name: String,
    pub session_ids: Vec<String>,
    pub created_at: u64,
    pub total_tokens_used: u64, // Track cumulative token usage for this context
    pub last_updated: u64, // When usage was last updated
}

// Output types

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserContextsResponse {
    pub user_id: String,
    pub contexts: Vec<ContextInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSessionsResponse {
    pub user_id: String,
    pub session_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenLimitCheckResponse {
    pub user_id: String,
    pub has_limit: bool,
    pub token_limit: Option<u64>,
    pub current_usage: u64,
    pub remaining_tokens: Option<u64>, // None if no limit
    pub period_seconds: u64,
    pub period_reset_in: u64, // seconds until period resets
    pub is_over_limit: bool,
}

// Implementation stubs

impl LedgerUsers {
    pub fn new() -> Self {
        Self {
            users: HashMap::new(),
        }
    }

    pub fn load() -> Result<Self, String> {
        match klave::ledger::get_table("user_contexts").get("ALL") {
            Ok(data) => {
                if !data.is_empty() {
                    serde_json::from_slice(&data)
                        .map_err(|e| format!("Failed to deserialize users: {}", e))
                } else {
                    Ok(Self::new())
                }
            }
            Err(_) => Ok(Self::new()),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let data = serde_json::to_vec(self)
            .map_err(|e| format!("Failed to serialize users: {}", e))?;
        
        klave::ledger::get_table("user_contexts").set("ALL", &data)
            .map_err(|e| format!("Failed to write to ledger: {}", e))
    }

    pub fn register_token(&mut self, jwt_token: &str, user_identifier: Option<&str>) -> Result<String, String> {
        // Extract user ID from JWT token if it's a JWT, otherwise use the token as-is
        let extracted_user_id = match crate::jwt_utils::extract_user_id(jwt_token) {
            Ok(user_id) => user_id,
            Err(err) => return Err(format!("Failed to process token: {}", err)),
        };
        
        // Use provided user_identifier or fall back to extracted user ID
        let user_id = user_identifier.unwrap_or(&extracted_user_id).to_string();
        let current_time = crate::utils::current_timestamp_secs();
        
        let user_info = UserInfo {
            token_id: jwt_token.to_string(), // Store the original token (JWT or simple)
            user_identifier: user_id.clone(),
            contexts: Vec::new(),
            created_at: current_time,
            last_activity: current_time,
            token_limit: None, // No limit by default
            period_seconds: 24 * 60 * 60, // 24 hours default
            current_usage: 0,
            usage_period_start: current_time,
        };

        // Use the original JWT token as the key for user lookup
        self.users.insert(jwt_token.to_string(), user_info);
        self.save()?;
        
        Ok(user_id)
    }

    pub fn associate_context(&mut self, jwt_token: &str, context_id: &str, context_name: &str, session_ids: Option<&[String]>) -> Result<(), String> {
        let user = self.users.get_mut(jwt_token)
            .ok_or_else(|| format!("User with jwt_token '{}' not found", jwt_token))?;

        let context_info = ContextInfo {
            context_id: context_id.to_string(),
            context_name: context_name.to_string(),
            session_ids: session_ids.map(|ids| ids.to_vec()).unwrap_or_default(),
            created_at: crate::utils::current_timestamp_secs(),
            total_tokens_used: 0,
            last_updated: crate::utils::current_timestamp_secs(),
        };

        user.contexts.push(context_info);
        user.last_activity = crate::utils::current_timestamp_secs();
        self.save()?;
        
        Ok(())
    }

    pub fn get_user_contexts(&self, jwt_token: &str) -> Result<UserContextsResponse, String> {
        let user = self.users.get(jwt_token)
            .ok_or_else(|| format!("User with jwt_token '{}' not found", jwt_token))?;

        Ok(UserContextsResponse {
            user_id: user.user_identifier.clone(),
            contexts: user.contexts.clone(),
        })
    }

    pub fn get_user_sessions(&self, jwt_token: &str) -> Result<UserSessionsResponse, String> {
        let user = self.users.get(jwt_token)
            .ok_or_else(|| format!("User with jwt_token '{}' not found", jwt_token))?;

        let all_session_ids: Vec<String> = user.contexts
            .iter()
            .flat_map(|context| context.session_ids.iter())
            .cloned()
            .collect();

        Ok(UserSessionsResponse {
            user_id: user.user_identifier.clone(),
            session_ids: all_session_ids,
        })
    }

    pub fn cleanup_inactive_users(&mut self, inactivity_threshold_seconds: u64) -> Result<usize, String> {
        let current_time = crate::utils::current_timestamp_secs();
        let threshold = current_time.saturating_sub(inactivity_threshold_seconds);
        
        let initial_count = self.users.len();
        self.users.retain(|_, user| user.last_activity >= threshold);
        let final_count = self.users.len();
        
        if initial_count != final_count {
            self.save()?;
        }
        
        Ok(initial_count - final_count)
    }

    pub fn update_user_activity(&mut self, jwt_token: &str) -> Result<(), String> {
        if let Some(user) = self.users.get_mut(jwt_token) {
            user.last_activity = crate::utils::current_timestamp_secs();
            self.save()?;
        }
        Ok(())
    }

    pub fn set_token_limit(&mut self, jwt_token: &str, token_limit: u64, period_seconds: u64) -> Result<(), String> {
        let user = self.users.get_mut(jwt_token)
            .ok_or_else(|| format!("User with jwt_token '{}' not found", jwt_token))?;
        
        let current_time = crate::utils::current_timestamp_secs();
        user.token_limit = Some(token_limit);
        user.period_seconds = period_seconds;
        
        // Reset usage period if changing period length
        if user.period_seconds != period_seconds {
            user.usage_period_start = current_time;
            user.current_usage = 0;
        }
        
        user.last_activity = current_time;
        self.save()?;
        
        Ok(())
    }

    pub fn update_usage(&mut self, jwt_token: &str) -> Result<u64, String> {
        let current_time = crate::utils::current_timestamp_secs();
        
        let user = self.users.get_mut(jwt_token)
            .ok_or_else(|| format!("User with jwt_token '{}' not found", jwt_token))?;
        
        // Check if we need to reset the period
        if current_time >= user.usage_period_start + user.period_seconds {
            user.usage_period_start = current_time;
            user.current_usage = 0;
        }
        
        // Calculate total token usage across all contexts
        let total_tokens: u64 = user.contexts
            .iter()
            .map(|context| context.total_tokens_used)
            .sum();
        
        user.current_usage = total_tokens;
        user.last_activity = current_time;
        self.save()?;
        
        Ok(total_tokens)
    }

    // Method to update token usage for a specific context
    pub fn update_context_usage(&mut self, jwt_token: &str, context_id: &str, tokens_used: u64) -> Result<(), String> {
        let user = self.users.get_mut(jwt_token)
            .ok_or_else(|| format!("User with jwt_token '{}' not found", jwt_token))?;

        // Find the context and update its usage
        let context = user.contexts
            .iter_mut()
            .find(|c| c.context_id == context_id)
            .ok_or_else(|| format!("Context '{}' not found for user", context_id))?;

        context.total_tokens_used = tokens_used;
        context.last_updated = crate::utils::current_timestamp_secs();
        user.last_activity = crate::utils::current_timestamp_secs();
        
        self.save()?;
        Ok(())
    }

    pub fn check_token_limit(&mut self, jwt_token: &str) -> Result<TokenLimitCheckResponse, String> {
        let current_time = crate::utils::current_timestamp_secs();
        let mut needs_save = false;
        
        let user = self.users.get_mut(jwt_token)
            .ok_or_else(|| format!("User with jwt_token '{}' not found", jwt_token))?;
        
        // Check if we need to reset the period
        if current_time >= user.usage_period_start + user.period_seconds {
            user.usage_period_start = current_time;
            user.current_usage = 0;
            needs_save = true;
        }
        
        let period_end = user.usage_period_start + user.period_seconds;
        let period_reset_in = if current_time < period_end {
            period_end - current_time
        } else {
            0
        };
        
        let (remaining_tokens, is_over_limit) = match user.token_limit {
            Some(limit) => {
                let remaining = if user.current_usage < limit {
                    limit - user.current_usage
                } else {
                    0
                };
                (Some(remaining), user.current_usage >= limit)
            },
            None => (None, false),
        };
        
        let response = TokenLimitCheckResponse {
            user_id: user.user_identifier.clone(),
            has_limit: user.token_limit.is_some(),
            token_limit: user.token_limit,
            current_usage: user.current_usage,
            remaining_tokens,
            period_seconds: user.period_seconds,
            period_reset_in,
            is_over_limit,
        };
        
        // Save after creating response to avoid borrow issues
        if needs_save {
            self.save()?;
        }
        
        Ok(response)
    }
}