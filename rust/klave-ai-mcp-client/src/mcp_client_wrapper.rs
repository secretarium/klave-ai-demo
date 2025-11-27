use crate::mcp_types::*;
use base64::{engine::general_purpose, Engine};

/// Common interface for MCP clients (both local RPC and HTTP)
pub trait McpClient {
    fn mcp_initialize(&self, cmd: String) -> Result<String, String>;
    fn mcp_tool_list(&self, cmd: String) -> Result<String, String>;
    fn mcp_tool_call(&self, cmd: String) -> Result<String, String>;
    fn mcp_resource_list(&self, cmd: String) -> Result<String, String>;
    fn mcp_resource_read(&self, cmd: String) -> Result<String, String>;
    fn mcp_prompt_list(&self, cmd: String) -> Result<String, String>;
    fn mcp_prompt_get(&self, cmd: String) -> Result<String, String>;
    fn mcp_completion(&self, cmd: String) -> Result<String, String>;
    fn mcp_logging_set_level(&self, cmd: String) -> Result<String, String>;
    fn mcp_sampling_create(&self, cmd: String) -> Result<String, String>;
}

/// Local RPC implementation of MCP client
pub struct LocalMcpClient {
    service_name: String,
}

impl LocalMcpClient {
    pub fn new(service_name: impl Into<String>) -> Self {
        Self {
            service_name: service_name.into(),
        }
    }
}

impl McpClient for LocalMcpClient {
    fn mcp_initialize(&self, cmd: String) -> Result<String, String> {
        klave::local_rpc::local_rpc_query(&self.service_name, "mcp-initialize", &cmd)
            .map_err(|e| e.to_string())
    }

    fn mcp_tool_list(&self, cmd: String) -> Result<String, String> {
        klave::local_rpc::local_rpc_query(&self.service_name, "mcp-tool-list", &cmd)
            .map_err(|e| e.to_string())
    }

    fn mcp_tool_call(&self, cmd: String) -> Result<String, String> {
        klave::local_rpc::local_rpc_query(&self.service_name, "mcp-tool-call", &cmd)
            .map_err(|e| e.to_string())
    }

    fn mcp_resource_list(&self, cmd: String) -> Result<String, String> {
        klave::local_rpc::local_rpc_query(&self.service_name, "mcp-resource-list", &cmd)
            .map_err(|e| e.to_string())
    }

    fn mcp_resource_read(&self, cmd: String) -> Result<String, String> {
        klave::local_rpc::local_rpc_query(&self.service_name, "mcp-resource-read", &cmd)
            .map_err(|e| e.to_string())
    }

    fn mcp_prompt_list(&self, cmd: String) -> Result<String, String> {
        klave::local_rpc::local_rpc_query(&self.service_name, "mcp-prompt-list", &cmd)
            .map_err(|e| e.to_string())
    }

    fn mcp_prompt_get(&self, cmd: String) -> Result<String, String> {
        klave::local_rpc::local_rpc_query(&self.service_name, "mcp-prompt-get", &cmd)
            .map_err(|e| e.to_string())
    }

    fn mcp_completion(&self, cmd: String) -> Result<String, String> {
        klave::local_rpc::local_rpc_query(&self.service_name, "mcp-completion", &cmd)
            .map_err(|e| e.to_string())
    }

    fn mcp_logging_set_level(&self, cmd: String) -> Result<String, String> {
        klave::local_rpc::local_rpc_query(&self.service_name, "mcp-logging-set-level", &cmd)
            .map_err(|e| e.to_string())
    }

    fn mcp_sampling_create(&self, cmd: String) -> Result<String, String> {
        klave::local_rpc::local_rpc_query(&self.service_name, "mcp-sampling-create", &cmd)
            .map_err(|e| e.to_string())
    }
}

/// HTTP implementation of MCP client
pub struct HttpMcpClient {
    base_url: String,
    auth_config: AuthConfig,
}

impl HttpMcpClient {
    pub fn new(base_url: impl Into<String>, auth_config: AuthConfig) -> Self {
        Self {
            base_url: base_url.into(),
            auth_config,
        }
    }

    fn make_http_request(&self, _method: &str, body: &str) -> Result<String, String> {
        // Create proper HTTP request using klave::https module
        let uri = self.base_url.parse::<http::Uri>()
            .map_err(|e| format!("Invalid server URL: {}", e))?;
        
        let mut request_builder = http::Request::builder()
            .method("POST")
            .uri(uri)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json, text/event-stream");

        // Add auth headers if needed
        request_builder = add_auth_headers(request_builder, &self.auth_config)?;

        let request = request_builder
            .body(body.to_string())
            .map_err(|e| format!("Failed to build request: {}", e))?;

        let response = klave::https::request(&request)
            .map_err(|e| format!("Failed to call server: {}", e))?;
        
        Ok(response.body().to_string())
    }
}

impl McpClient for HttpMcpClient {
    fn mcp_initialize(&self, cmd: String) -> Result<String, String> {
        self.make_http_request("mcp-initialize", &cmd)
    }

    fn mcp_tool_list(&self, cmd: String) -> Result<String, String> {
        self.make_http_request("mcp-tool-list", &cmd)
    }

    fn mcp_tool_call(&self, cmd: String) -> Result<String, String> {
        self.make_http_request("mcp-tool-call", &cmd)
    }

    fn mcp_resource_list(&self, cmd: String) -> Result<String, String> {
        self.make_http_request("mcp-resource-list", &cmd)
    }

    fn mcp_resource_read(&self, cmd: String) -> Result<String, String> {
        self.make_http_request("mcp-resource-read", &cmd)
    }

    fn mcp_prompt_list(&self, cmd: String) -> Result<String, String> {
        self.make_http_request("mcp-prompt-list", &cmd)
    }

    fn mcp_prompt_get(&self, cmd: String) -> Result<String, String> {
        self.make_http_request("mcp-prompt-get", &cmd)
    }

    fn mcp_completion(&self, cmd: String) -> Result<String, String> {
        self.make_http_request("mcp-completion", &cmd)
    }

    fn mcp_logging_set_level(&self, cmd: String) -> Result<String, String> {
        self.make_http_request("mcp-logging-set-level", &cmd)
    }

    fn mcp_sampling_create(&self, cmd: String) -> Result<String, String> {
        self.make_http_request("mcp-sampling-create", &cmd)
    }
}

/// Factory function to create the appropriate client based on URL scheme
pub fn create_mcp_client(url: &str, auth_config: Option<AuthConfig>) -> Result<Box<dyn McpClient>, String> {
    if url.starts_with("local://") {
        let service_name = url.strip_prefix("local://")
            .ok_or("Invalid local URL format")?;
        Ok(Box::new(LocalMcpClient::new(service_name)))
    } else if url.starts_with("http://") || url.starts_with("https://") {
        let auth = auth_config.unwrap_or(AuthConfig {
            auth_type: AuthType::None,
            token: None,
            username: None,
            password: None,
        });
        Ok(Box::new(HttpMcpClient::new(url, auth)))
    } else {
        Err(format!("Unsupported URL scheme: {}", url))
    }
}

fn add_auth_headers(
    mut builder: http::request::Builder, 
    auth_config: &crate::mcp_types::AuthConfig
) -> Result<http::request::Builder, String> {
    match &auth_config.auth_type {
        crate::mcp_types::AuthType::Bearer => {
            if let Some(token) = &auth_config.token {
                builder = builder.header("Authorization", format!("Bearer {}", token));
            } else {
                return Err("Bearer token required but not provided".to_string());
            }
        },
        crate::mcp_types::AuthType::ApiKey => {
            if let Some(api_key) = &auth_config.token {
                builder = builder.header("X-API-Key", api_key);
            } else {
                return Err("API key required but not provided".to_string());
            }
        },
        crate::mcp_types::AuthType::Basic => {
            if let Some(username) = &auth_config.username {
                let password = auth_config.password.as_deref().unwrap_or("");
                let credentials = format!("{}:{}", username, password);
                let encoded = general_purpose::STANDARD.encode(credentials.as_bytes());
                builder = builder.header("Authorization", format!("Basic {}", encoded));
            } else {
                return Err("Username required for Basic auth".to_string());
            }
        },
        crate::mcp_types::AuthType::None => {
            // If auth_type None but a token is provided, treat it as an API key for convenience
            if let Some(api_key) = &auth_config.token {
                if !api_key.is_empty() {
                    builder = builder.header("X-API-Key", api_key);
                }
            }
        }
    }

    Ok(builder)
}

/// Convenience wrapper that can be used with either local or HTTP clients
pub struct UnifiedMcpClient {
    inner: Box<dyn McpClient>,
    url: String,
}

impl UnifiedMcpClient {
    pub fn new(url: &str, auth_config: Option<AuthConfig>) -> Result<Self, String> {
        let inner = create_mcp_client(url, auth_config)?;
        Ok(Self {
            inner,
            url: url.to_string(),
        })
    }

    pub fn is_local(&self) -> bool {
        self.url.starts_with("local://")
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    // Delegate all methods to the inner client
    pub fn mcp_initialize(&self, cmd: String) -> Result<String, String> {
        self.inner.mcp_initialize(cmd)
    }

    pub fn mcp_tool_list(&self, cmd: String) -> Result<String, String> {
        self.inner.mcp_tool_list(cmd)
    }

    pub fn mcp_tool_call(&self, cmd: String) -> Result<String, String> {
        self.inner.mcp_tool_call(cmd)
    }

    pub fn mcp_resource_list(&self, cmd: String) -> Result<String, String> {
        self.inner.mcp_resource_list(cmd)
    }

    pub fn mcp_resource_read(&self, cmd: String) -> Result<String, String> {
        self.inner.mcp_resource_read(cmd)
    }

    pub fn mcp_prompt_list(&self, cmd: String) -> Result<String, String> {
        self.inner.mcp_prompt_list(cmd)
    }

    pub fn mcp_prompt_get(&self, cmd: String) -> Result<String, String> {
        self.inner.mcp_prompt_get(cmd)
    }

    pub fn mcp_completion(&self, cmd: String) -> Result<String, String> {
        self.inner.mcp_completion(cmd)
    }

    pub fn mcp_logging_set_level(&self, cmd: String) -> Result<String, String> {
        self.inner.mcp_logging_set_level(cmd)
    }

    pub fn mcp_sampling_create(&self, cmd: String) -> Result<String, String> {
        self.inner.mcp_sampling_create(cmd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_local_client() {
        let client = create_mcp_client("local://my-service", None);
        assert!(client.is_ok());
    }

    #[test]
    fn test_create_http_client() {
        let client = create_mcp_client("http://example.com", Some(AuthConfig {
            auth_type: AuthType::None,
            token: None,
            username: None,
            password: None,
        }));
        assert!(client.is_ok());
    }

    #[test]
    fn test_unified_client_local() {
        let client = UnifiedMcpClient::new("local://test-service", None);
        assert!(client.is_ok());
        assert!(client.unwrap().is_local());
    }

    #[test]
    fn test_unified_client_http() {
        let client = UnifiedMcpClient::new("https://example.com", Some(AuthConfig {
            auth_type: AuthType::None,
            token: None,
            username: None,
            password: None,
        }));
        assert!(client.is_ok());
        assert!(!client.unwrap().is_local());
    }

    #[test]
    fn test_invalid_url_scheme() {
        let client = create_mcp_client("ftp://invalid", None);
        assert!(client.is_err());
    }
}