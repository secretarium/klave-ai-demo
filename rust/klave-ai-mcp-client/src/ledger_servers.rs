use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::mcp_server::{McpServer, ServerListResponse, ServerDescription};
use crate::mcp_types::{AuthConfig, AuthType, InitConfig, McpTool};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerServers {
    pub servers: HashMap<String, McpServer>,
    pub user_servers: HashMap<String, Vec<String>>, // user_id -> server_ids
    pub client_private_key: Option<String>,
    pub client_public_key: Option<String>,
}

impl LedgerServers {
    pub fn new() -> Self {
        Self {
            servers: HashMap::new(),
            user_servers: HashMap::new(),
            client_private_key: None,
            client_public_key: None,
        }
    }

    pub fn load() -> Result<Self, String> {
        // In test mode, always return a new instance
        if cfg!(test) {
            return Ok(Self::new());
        }
        
        match klave::ledger::get_table("mcp_servers").get("ALL") {
            Ok(data) => {
                if !data.is_empty() {
                    let mut servers: Self = serde_json::from_slice(&data)
                        .map_err(|e| format!("Failed to deserialize servers: {}", e))?;
                                        
                    Ok(servers)
                } else {
                    Ok(Self::new())
                }
            }
            Err(_) => Ok(Self::new()),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        // In test mode, skip the actual ledger save operation
        if cfg!(test) {
            // In tests, we just validate that serialization works
            let _data = serde_json::to_vec(self)
                .map_err(|e| format!("Failed to serialize servers: {}", e))?;
            return Ok(());
        }
        
        let data = serde_json::to_vec(self)
            .map_err(|e| format!("Failed to serialize servers: {}", e))?;
        
        klave::ledger::get_table("mcp_servers").set("ALL", &data)
            .map_err(|e| format!("Failed to write to ledger: {}", e))
    }

    pub fn add_server(
        &mut self,
        name: &str,
        url: &str,
        auth_type: &AuthType,
        auth_config: &AuthConfig,
        init_config: &Option<InitConfig>,
        description: &Option<ServerDescription>,
    ) -> Result<String, String> {
        // Validate URL scheme
        if !url.starts_with("http://") && !url.starts_with("https://") && !url.starts_with("local://") {
            return Err(format!("Unsupported URL scheme. Supported schemes: http://, https://, local://. Got: {}", url));
        }

        // For local:// URLs, validate the service name
        if url.starts_with("local://") {
            let service_name = url.strip_prefix("local://").unwrap_or("");
            if service_name.is_empty() {
                return Err("Invalid local:// URL: service name cannot be empty".to_string());
            }
            if service_name.contains('/') || service_name.contains('\\') {
                return Err("Invalid local:// URL: service name cannot contain path separators".to_string());
            }
        }

        let server_id = crate::utils::generate_uuid();
        let server = McpServer::new(
            server_id.clone(),
            name.to_string(),
            url.to_string(),
            auth_type.clone(),
            auth_config.clone(),
            init_config.clone(),
            description.clone(),
        );        
        self.servers.insert(server_id.clone(), server);

        // Check if this is a RAG-enabled server and create appropriate attestation chain
        let is_rag_server = description
            .as_ref()
            .map(|desc| desc.is_rag)
            .unwrap_or(false);

        println!("DEBUG: Server creation - is_rag_server: {}", is_rag_server);
        if let Some(desc) = description {
            println!("DEBUG: Description - brief: '{}', is_rag: {}", desc.brief, desc.is_rag);
        } else {
            println!("DEBUG: No description provided");
        }

        self.save()?;
        
        Ok(server_id)
    }

    pub fn delete_server(&mut self, server_id: &str) -> Result<(), String> {
        match self.servers.remove(server_id) {
            Some(_) => {
                self.save()?;
                Ok(())
            }
            None => Err(format!("Server not found: {}", server_id)),
        }
    }

    pub fn get_server(&self, server_id: &str) -> Option<&McpServer> {
        self.servers.get(server_id)
    }

    pub fn get_server_mut(&mut self, server_id: &str) -> Option<&mut McpServer> {
        self.servers.get_mut(server_id)
    }

    pub fn list_servers(&self) -> Result<ServerListResponse, String> {
        let servers: Vec<McpServer> = self.servers.values().cloned().collect();
        Ok(ServerListResponse { servers })
    }

    pub fn generate_client_keys(&mut self) -> Result<(), String> {
        // Generate simple client key pair for authentication
        let key_id = crate::utils::generate_uuid();
        let public_key = format!("mcp_client_pubkey_{}", &key_id[0..8]);
        let private_key = format!("mcp_client_privkey_{}", &key_id[0..8]);
        
        self.client_private_key = Some(private_key);
        self.client_public_key = Some(public_key);
        
        self.save()?;
        Ok(())
    }

    pub fn get_client_public_key(&self) -> Option<String> {
        self.client_public_key.clone()
    }

    pub fn get_client_private_key(&self) -> Option<String> {
        self.client_private_key.clone()
    }

    // New: persist tools for a server
    pub fn set_server_tools(&mut self, server_id: &str, tools: Vec<McpTool>) -> Result<(), String> {
        let server = self.servers.get_mut(server_id)
            .ok_or_else(|| format!("Server not found: {}", server_id))?;
        server.tools = Some(tools);
        self.save()
    }

    // User-scoped server management methods
    pub fn add_server_for_user(
        &mut self,
        user_id: &str,
        name: &str,
        url: &str,
        auth_type: &AuthType,
        auth_config: &AuthConfig,
        init_config: &Option<InitConfig>,
        description: &Option<ServerDescription>,
    ) -> Result<String, String> {
        // Create server same as regular add_server
        let server_id = self.add_server(name, url, auth_type, auth_config, init_config, description)?;
        
        // Associate with user
        self.user_servers
            .entry(user_id.to_string())
            .or_insert_with(Vec::new)
            .push(server_id.clone());
            
        // Save again to persist user association
        self.save()?;
        
        Ok(server_id)
    }
    
    pub fn list_servers_for_user(&self, user_id: &str) -> Result<ServerListResponse, String> {
        let empty_vec = Vec::new();
        let user_server_ids = self.user_servers.get(user_id).unwrap_or(&empty_vec);
        let mut servers = Vec::new();
        
        for server_id in user_server_ids {
            if let Some(server) = self.servers.get(server_id) {
                servers.push(server.clone());
            }
        }
        
        Ok(ServerListResponse { servers })
    }

    pub fn get_all_servers_for_user(&self, user_id: &str) -> Vec<McpServer> {
        // Get user-specific servers
        let mut all_servers = Vec::new();
        
        if let Some(user_server_ids) = self.user_servers.get(user_id) {
            for server_id in user_server_ids {
                if let Some(server) = self.servers.get(server_id) {
                    all_servers.push(server.clone());
                }
            }
        }
        
        // Add global servers (servers not associated with any specific user)
        let all_associated_server_ids: std::collections::HashSet<String> = self.user_servers
            .values()
            .flat_map(|ids| ids.iter())
            .cloned()
            .collect();
            
        for (server_id, server) in &self.servers {
            if !all_associated_server_ids.contains(server_id) {
                all_servers.push(server.clone());
            }
        }
        
        all_servers
    }
}
