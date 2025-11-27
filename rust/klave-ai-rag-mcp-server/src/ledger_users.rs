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
pub struct GetUserRagsInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
}

// Core data structures

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerUsers {
    pub users: HashMap<String, UserInfo>, // jwt_token -> UserInfo
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub token_id: String,
    pub user_identifier: String, // derived from token_id or provided
    pub created_at: u64,
    pub last_activity: u64,
    pub owned_rags: Vec<String>, // RAG IDs owned by this user
    pub can_create_global_rags: bool, // Permission to create global RAGs
}

// Output types

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRagsResponse {
    pub user_id: String,
    pub owned_rags: Vec<String>,
    pub can_create_global_rags: bool,
}

// Implementation

impl LedgerUsers {
    pub fn new() -> Self {
        Self {
            users: HashMap::new(),
        }
    }

    pub fn load() -> Result<Self, String> {
        match klave::ledger::get_table("rag_users").get("ALL") {
            Ok(data) => {
                if !data.is_empty() {
                    serde_json::from_slice(&data)
                        .map_err(|e| format!("Failed to deserialize RAG users: {}", e))
                } else {
                    Ok(Self::new())
                }
            }
            Err(_) => Ok(Self::new()),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let data = serde_json::to_vec(self)
            .map_err(|e| format!("Failed to serialize RAG users: {}", e))?;
        
        klave::ledger::get_table("rag_users").set("ALL", &data)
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
            created_at: current_time,
            last_activity: current_time,
            owned_rags: Vec::new(),
            can_create_global_rags: false, // Default to user-scoped RAGs only
        };

        // Use the original JWT token as the key for user lookup
        self.users.insert(jwt_token.to_string(), user_info);
        self.save()?;
        
        Ok(user_id)
    }

    pub fn get_user_info(&self, jwt_token: &str) -> Result<&UserInfo, String> {
        self.users.get(jwt_token)
            .ok_or_else(|| format!("User with jwt_token not found"))
    }

    pub fn get_user_info_mut(&mut self, jwt_token: &str) -> Result<&mut UserInfo, String> {
        self.users.get_mut(jwt_token)
            .ok_or_else(|| format!("User with jwt_token not found"))
    }

    pub fn get_user_rags(&self, jwt_token: &str) -> Result<UserRagsResponse, String> {
        let user = self.get_user_info(jwt_token)?;

        Ok(UserRagsResponse {
            user_id: user.user_identifier.clone(),
            owned_rags: user.owned_rags.clone(),
            can_create_global_rags: user.can_create_global_rags,
        })
    }

    pub fn add_rag_to_user(&mut self, jwt_token: &str, rag_id: &str) -> Result<(), String> {
        let user = self.get_user_info_mut(jwt_token)?;
        if !user.owned_rags.contains(&rag_id.to_string()) {
            user.owned_rags.push(rag_id.to_string());
            user.last_activity = crate::utils::current_timestamp_secs();
            self.save()?;
        }
        Ok(())
    }

    pub fn remove_rag_from_user(&mut self, jwt_token: &str, rag_id: &str) -> Result<(), String> {
        let user = self.get_user_info_mut(jwt_token)?;
        user.owned_rags.retain(|id| id != rag_id);
        user.last_activity = crate::utils::current_timestamp_secs();
        self.save()?;
        Ok(())
    }

    pub fn can_user_access_rag(&self, jwt_token: &str, rag_id: &str, rag_owner: Option<&str>) -> Result<bool, String> {
        let user = self.get_user_info(jwt_token)?;
        
        // Check if user owns this RAG
        if user.owned_rags.contains(&rag_id.to_string()) {
            return Ok(true);
        }
        
        // Check if this is a global RAG (no owner or owner is empty)
        if rag_owner.is_none() || rag_owner == Some("") || rag_owner == Some("global") {
            return Ok(true);
        }
        
        // Check if user is the owner of the RAG
        if Some(user.user_identifier.as_str()) == rag_owner {
            return Ok(true);
        }
        
        Ok(false)
    }

    pub fn set_global_rag_permission(&mut self, jwt_token: &str, can_create_global: bool) -> Result<(), String> {
        let user = self.get_user_info_mut(jwt_token)?;
        user.can_create_global_rags = can_create_global;
        user.last_activity = crate::utils::current_timestamp_secs();
        self.save()?;
        Ok(())
    }

    pub fn update_user_activity(&mut self, jwt_token: &str) -> Result<(), String> {
        if let Some(user) = self.users.get_mut(jwt_token) {
            user.last_activity = crate::utils::current_timestamp_secs();
            self.save()?;
        }
        Ok(())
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

    // Ensure user is registered, register if not
    pub fn ensure_user_registered(&mut self, jwt_token: &str) -> Result<String, String> {
        if self.users.contains_key(jwt_token) {
            // Update activity and return user ID
            let user = self.get_user_info(jwt_token)?;
            let user_id = user.user_identifier.clone();
            self.update_user_activity(jwt_token)?;
            Ok(user_id)
        } else {
            // Register new user
            self.register_token(jwt_token, None)
        }
    }

    // Read-only validation for queries - does not modify the ledger
    pub fn validate_user_readonly(&self, jwt_token: &str) -> Result<String, String> {
        if let Some(user) = self.users.get(jwt_token) {
            // User exists, return their user ID
            Ok(user.user_identifier.clone())
        } else {
            // User doesn't exist, extract user ID from token without registering
            match crate::jwt_utils::extract_user_id(jwt_token) {
                Ok(user_id) => Ok(user_id),
                Err(err) => Err(format!("Failed to process token: {}", err)),
            }
        }
    }
}