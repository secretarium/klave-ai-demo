use serde::{Deserialize, Serialize};
use crate::mcp_types::{AuthType, AuthConfig, InitConfig};
use crate::mcp_types::McpTool; // new import for persisted tools

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerDescription {
    pub brief: String,
    pub is_rag: bool
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateServerInput {
    pub name: String,
    pub url: String,
    pub auth_type: AuthType,
    pub auth_config: AuthConfig,
    pub init_config: Option<InitConfig>,
    pub description: Option<ServerDescription>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteServerInput {
    pub server_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateServerForUserInput {
    pub user_id: Option<String>, // None means create for all users (global)
    pub name: String,
    pub url: String,
    pub auth_type: AuthType,
    pub auth_config: AuthConfig,
    pub init_config: Option<InitConfig>,
    pub description: Option<ServerDescription>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListServersForUserInput {
    pub user_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServer {
    pub id: String,
    pub name: String,
    pub url: String,
    pub auth_type: AuthType,
    pub auth_config: AuthConfig,
    pub init_config: Option<InitConfig>,
    pub description: Option<ServerDescription>,
    pub created_at: String,
    pub last_connected: Option<String>,
    pub is_active: bool,
    pub tools: Option<Vec<McpTool>>, // persisted tools (optional)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerListResponse {
    pub servers: Vec<McpServer>,
}

impl McpServer {
    pub fn new(
        id: String,
        name: String,
        url: String,
        auth_type: AuthType,
        auth_config: AuthConfig,
        init_config: Option<InitConfig>,
        description: Option<ServerDescription>,
    ) -> Self {
        Self {
            id,
            name,
            url,
            auth_type,
            auth_config,
            init_config,
            description,
            created_at: crate::utils::current_timestamp(),
            last_connected: None,
            is_active: false,
            tools: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp_types::{AuthType, AuthConfig};

    #[test]
    fn test_create_server_input_parsing() {
        let json_input = r#"{
            "name":"secretarium-knowledge-base",
            "url":"https://jyq9wjf3pb-jeremie.secretarium.org:14544/https-to-scp",
            "auth_type":"None",
            "auth_config":{"auth_type":"None","token":null,"username":null,"password":null},
            "init_config":{"protocolVersion":"2024-11-05","capabilities":{"roots":{"list_changed":false},"sampling":{}},"clientInfo":{"name":"klave-ai-mcp-client","version":"1.0.0"}},
            "description":{"brief":"Klave MCP server for Secretarium RAG","is_rag":true}
        }"#;

        let result: Result<CreateServerInput, _> = serde_json::from_str(json_input);
        match result {
            Ok(input) => {
                println!("Parsed successfully: {:?}", input);
                assert_eq!(input.name, "secretarium-knowledge-base");
                assert!(input.description.is_some());
                let desc = input.description.unwrap();
                assert_eq!(desc.brief, "Klave MCP server for Secretarium RAG");
                assert_eq!(desc.is_rag, true);
            },
            Err(err) => {
                panic!("Failed to parse JSON: {}", err);
            }
        }
    }

    #[test]
    fn test_server_creation_flow() {
        use crate::ledger_servers::LedgerServers;
        
        let mut servers = LedgerServers::new();
        
        let description = Some(ServerDescription {
            brief: "Test server".to_string(),
            is_rag: false,
        });
        
        let auth_config = AuthConfig {
            auth_type: AuthType::None,
            token: None,
            username: None,
            password: None,
        };
        
        let result = servers.add_server(
            "test-server",
            "https://example.com",
            &AuthType::None,
            &auth_config,
            &None,
            &description,
        );
        
        match result {
            Ok(server_id) => {
                println!("Server created successfully: {}", server_id);
                assert!(!server_id.is_empty());
            },
            Err(err) => {
                panic!("Failed to create server: {}", err);
            }
        }
    }
}
