#[allow(warnings)]
mod bindings;

use bindings::Guest;

pub mod mcp_types;
pub mod mcp_server;
pub mod mcp_session;
pub mod mcp_tools;
pub mod mcp_resources;
pub mod mcp_prompts;
pub mod mcp_client_wrapper;
pub mod ledger_servers;
pub mod ledger_sessions;
pub mod ledger_users;
pub mod llm_integration;
pub mod klave_ai;
pub mod utils;
pub mod crypto;
pub mod attestation;
pub mod jwt_utils;

struct Component;

impl Guest for Component {
    fn register_routes() {
        // MCP Server Management
        klave::router::add_user_transaction(&String::from("mcp_server_create"));
        klave::router::add_user_transaction(&String::from("mcp_server_delete"));
        klave::router::add_user_query(&String::from("mcp_server_list"));
        
        // User-Scoped MCP Server Management
        klave::router::add_user_transaction(&String::from("mcp_server_create_for_user"));
        klave::router::add_user_query(&String::from("mcp_server_list_for_user"));
        
        // User Management & Association
        klave::router::add_user_transaction(&String::from("user_register_token"));
        klave::router::add_user_transaction(&String::from("user_associate_context"));
        klave::router::add_user_query(&String::from("user_get_contexts"));
        klave::router::add_user_query(&String::from("user_get_sessions"));
        klave::router::add_user_transaction(&String::from("user_cleanup_inactive"));
        klave::router::add_user_query(&String::from("user_check_token_limit"));
        klave::router::add_user_transaction(&String::from("user_set_token_limit"));
        klave::router::add_user_transaction(&String::from("user_update_usage"));
        klave::router::add_user_transaction(&String::from("user_update_context_usage"));
        // MCP Capabilities (what server supports)
        klave::router::add_user_query(&String::from("mcp_capabilities_list"));
        
        // MCP Tool Operations (read / external calls only)
        klave::router::add_user_query(&String::from("mcp_tool_list"));
        klave::router::add_user_transaction(&String::from("mcp_update_tools"));
        klave::router::add_user_query(&String::from("mcp_tool_call"));
        
        // MCP Resource Operations (read-only)
        klave::router::add_user_query(&String::from("mcp_resource_list"));
        klave::router::add_user_query(&String::from("mcp_resource_read"));
        
        // MCP Prompt Operations (read-only)
        klave::router::add_user_query(&String::from("mcp_prompt_list"));
        klave::router::add_user_query(&String::from("mcp_prompt_get"));
        
        // MCP Session Management (writes sessions ledger)
        klave::router::add_user_transaction(&String::from("mcp_session_initialize"));
        klave::router::add_user_transaction(&String::from("mcp_session_update"));
        klave::router::add_user_query(&String::from("mcp_session_status"));
        klave::router::add_user_transaction(&String::from("mcp_session_close"));
        
        // LLM Context Management (creating context might be considered a write; promote to transaction if it persists)
        klave::router::add_user_query(&String::from("llm_context_create"));
        klave::router::add_user_query(&String::from("llm_context_delete"));
        klave::router::add_user_query(&String::from("llm_context_add_tools"));
        klave::router::add_user_query(&String::from("llm_context_send_prompt"));
        klave::router::add_user_query(&String::from("llm_context_get_response"));
        klave::router::add_user_query(&String::from("llm_context_get_messages"));
        klave::router::add_user_query(&String::from("llm_context_get_parameters"));
        klave::router::add_user_query(&String::from("llm_context_get_cumulative_usage_metrics"));
        klave::router::add_user_query(&String::from("llm_context_get_usage_metrics_history"));
        
        // Graph/Model Management
        klave::router::add_user_transaction(&String::from("graph_save_component"));
        klave::router::add_user_query(&String::from("graph_load_by_name"));
        klave::router::add_user_query(&String::from("graph_unload_by_name"));
        klave::router::add_user_query(&String::from("graph_models"));
    }

    fn reset_identities() {
        let mut servers = match ledger_servers::LedgerServers::load() {
            Ok(s) => s,
            Err(_) => ledger_servers::LedgerServers::new(),
        };
        
        match servers.generate_client_keys() {
            Ok(_) => klave::notifier::send_string("MCP client keys generated successfully."),
            Err(err) => klave::notifier::send_string(&format!("Failed to generate MCP client keys: {}", err)),
        }
    }

    fn get_identity() {
        let servers = match ledger_servers::LedgerServers::load() {
            Ok(s) => s,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load servers: {}", err));
                return;
            }
        };
        
        match servers.get_client_public_key() {
            Some(public_key) => {
                let _ = klave::notifier::send_json(&serde_json::json!({
                    "mcp_client_public_key": public_key,
                }));
            },
            None => {
                klave::notifier::send_string("MCP client public key not found.");
            }
        }
    }

    fn mcp_server_create(cmd: String) {
        let input: mcp_server::CreateServerInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut servers = match ledger_servers::LedgerServers::load() {
            Ok(s) => s,
            Err(_) => ledger_servers::LedgerServers::new(),
        };
        
        match servers.add_server(&input.name, &input.url, &input.auth_type, &input.auth_config, &input.init_config, &input.description) {
            Ok(server_id) => {
                klave::notifier::send_string(&format!("{}", server_id));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to create server: {}", err));
            }
        }
    }

    fn mcp_server_delete(cmd: String) {
        let input: mcp_server::DeleteServerInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut servers = match ledger_servers::LedgerServers::load() {
            Ok(s) => s,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load servers: {}", err));
                return;
            }
        };
        
        match servers.delete_server(&input.server_id) {
            Ok(_) => {
                klave::notifier::send_string("Server deleted successfully.");
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to delete server: {}", err));
            }
        }
    }

    fn mcp_server_list(_cmd: String) {
        let servers = match ledger_servers::LedgerServers::load() {
            Ok(s) => s,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load servers: {}", err));
                return;
            }
        };
        
        match servers.list_servers() {
            Ok(list) => {
                let _ = klave::notifier::send_json(&list);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to list servers: {}", err));
            }
        }
    }

    fn user_register_token(cmd: String) {
        let input: ledger_users::RegisterTokenInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(_) => ledger_users::LedgerUsers::new(),
        };
        
        match users.register_token(&input.jwt_token, input.user_identifier.as_deref()) {
            Ok(user_id) => {
                let _ = klave::notifier::send_json(&serde_json::json!({
                    "success": true,
                    "user_id": user_id,
                    "jwt_token": input.jwt_token
                }));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to register token: {}", err));
            }
        }
    }

    fn user_associate_context(cmd: String) {
        let input: ledger_users::AssociateContextInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(_) => ledger_users::LedgerUsers::new(),
        };
        
        match users.associate_context(&input.jwt_token, &input.context_id, &input.context_name, input.session_ids.as_deref()) {
            Ok(_) => {
                let _ = klave::notifier::send_json(&serde_json::json!({
                    "success": true,
                    "message": "Context associated with user successfully"
                }));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to associate context: {}", err));
            }
        }
    }

    fn user_get_contexts(cmd: String) {
        let input: ledger_users::GetContextsInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load users: {}", err));
                return;
            }
        };
        
        match users.get_user_contexts(&input.jwt_token) {
            Ok(contexts) => {
                let _ = klave::notifier::send_json(&contexts);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to get contexts: {}", err));
            }
        }
    }

    fn user_get_sessions(cmd: String) {
        let input: ledger_users::GetSessionsInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load users: {}", err));
                return;
            }
        };
        
        match users.get_user_sessions(&input.jwt_token) {
            Ok(sessions) => {
                let _ = klave::notifier::send_json(&sessions);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to get sessions: {}", err));
            }
        }
    }

    fn user_cleanup_inactive(cmd: String) {
        let input: ledger_users::CleanupInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load users: {}", err));
                return;
            }
        };
        
        match users.cleanup_inactive_users(input.inactivity_threshold_seconds) {
            Ok(cleaned_count) => {
                let _ = klave::notifier::send_json(&serde_json::json!({
                    "success": true,
                    "cleaned_users": cleaned_count
                }));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to cleanup users: {}", err));
            }
        }
    }

    fn user_check_token_limit(cmd: String) {
        let input: ledger_users::CheckTokenLimitInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load users: {}", err));
                return;
            }
        };
        
        match users.check_token_limit(&input.jwt_token) {
            Ok(limit_info) => {
                let _ = klave::notifier::send_json(&limit_info);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to check token limit: {}", err));
            }
        }
    }

    fn user_set_token_limit(cmd: String) {
        let input: ledger_users::SetTokenLimitInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load users: {}", err));
                return;
            }
        };
        
        match users.set_token_limit(&input.jwt_token, input.token_limit, input.period_seconds) {
            Ok(_) => {
                let _ = klave::notifier::send_json(&serde_json::json!({
                    "success": true,
                    "message": "Token limit set successfully",
                    "token_limit": input.token_limit,
                    "period_seconds": input.period_seconds
                }));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to set token limit: {}", err));
            }
        }
    }

    fn user_update_usage(cmd: String) {
        let input: ledger_users::UpdateUsageInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load users: {}", err));
                return;
            }
        };
        
        match users.update_usage(&input.jwt_token) {
            Ok(total_tokens) => {
                let _ = klave::notifier::send_json(&serde_json::json!({
                    "success": true,
                    "message": "Usage updated successfully",
                    "total_tokens": total_tokens
                }));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to update usage: {}", err));
            }
        }
    }

    fn user_update_context_usage(cmd: String) {
        let input: ledger_users::UpdateContextUsageInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load users: {}", err));
                return;
            }
        };
        
        match users.update_context_usage(&input.jwt_token, &input.context_id, input.tokens_used) {
            Ok(_) => {
                let _ = klave::notifier::send_json(&serde_json::json!({
                    "success": true,
                    "message": "Context usage updated successfully",
                    "context_id": input.context_id,
                    "tokens_used": input.tokens_used
                }));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to update context usage: {}", err));
            }
        }
    }

    fn mcp_server_create_for_user(cmd: String) {
        let input: mcp_server::CreateServerForUserInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut servers = match ledger_servers::LedgerServers::load() {
            Ok(s) => s,
            Err(_) => ledger_servers::LedgerServers::new(),
        };
        
        match input.user_id {
            Some(user_id) => {
                // Create for specific user
                match servers.add_server_for_user(&user_id, &input.name, &input.url, &input.auth_type, &input.auth_config, &input.init_config, &input.description) {
                    Ok(server_id) => {
                        let _ = klave::notifier::send_json(&serde_json::json!({
                            "success": true,
                            "server_id": server_id,
                            "user_id": user_id,
                            "message": format!("Server '{}' created for user: {}", input.name, user_id)
                        }));
                    },
                    Err(err) => {
                        klave::notifier::send_string(&format!("Failed to create server for user: {}", err));
                    }
                }
            },
            None => {
                // Create global server (for all users)
                match servers.add_server(&input.name, &input.url, &input.auth_type, &input.auth_config, &input.init_config, &input.description) {
                    Ok(server_id) => {
                        let _ = klave::notifier::send_json(&serde_json::json!({
                            "success": true,
                            "server_id": server_id,
                            "message": format!("Global server '{}' created", input.name)
                        }));
                    },
                    Err(err) => {
                        klave::notifier::send_string(&format!("Failed to create global server: {}", err));
                    }
                }
            }
        }
    }

    fn mcp_server_list_for_user(cmd: String) {
        let input: mcp_server::ListServersForUserInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let servers = match ledger_servers::LedgerServers::load() {
            Ok(s) => s,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load servers: {}", err));
                return;
            }
        };
        
        match servers.list_servers_for_user(&input.user_id) {
            Ok(user_servers) => {
                let _ = klave::notifier::send_json(&user_servers);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to list servers for user: {}", err));
            }
        }
    }

    fn mcp_tool_list(cmd: String) {
        let input: mcp_tools::ListToolsInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        match mcp_tools::list_tools(&input.session_id) {
            Ok(tools) => {
                let _ = klave::notifier::send_json(&tools);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to list tools: {}", err));
            }
        }
    }

    fn mcp_tool_call(cmd: String) {
        let input: mcp_tools::CallToolInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Try to resolve alias to original tool name using the single session
        let session_ids = vec![input.session_id.clone()];
        let resolved_tool_name = match llm_integration::resolve_tool_alias(&input.tool_name, &session_ids) {
            Ok(name) => name,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to resolve tool alias: {}", err));
                return;
            }
        };

        match mcp_tools::call_tool(&input.session_id, &resolved_tool_name, &input.arguments) {
            Ok(result) => {
                let _ = klave::notifier::send_json(&result);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to call tool: {}", err));
            }
        }
    }

    fn mcp_resource_list(cmd: String) {
        let input: mcp_resources::ListResourcesInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        match mcp_resources::list_resources(&input.session_id) {
            Ok(resources) => {
                let _ = klave::notifier::send_json(&resources);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to list resources: {}", err));
            }
        }
    }

    fn mcp_resource_read(cmd: String) {
        let input: mcp_resources::ReadResourceInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        match mcp_resources::read_resource(&input.session_id, &input.resource_uri) {
            Ok(content) => {
                let _ = klave::notifier::send_json(&content);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to read resource: {}", err));
            }
        }
    }

    fn mcp_prompt_list(cmd: String) {
        let input: mcp_prompts::ListPromptsInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        match mcp_prompts::list_prompts(&input.session_id) {
            Ok(prompts) => {
                let _ = klave::notifier::send_json(&prompts);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to list prompts: {}", err));
            }
        }
    }

    fn mcp_prompt_get(cmd: String) {
        let input: mcp_prompts::GetPromptInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        match mcp_prompts::get_prompt(&input.session_id, &input.prompt_name, &input.arguments) {
            Ok(prompt) => {
                let _ = klave::notifier::send_json(&prompt);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to get prompt: {}", err));
            }
        }
    }

    fn mcp_session_initialize(cmd: String) {
        let input: mcp_session::InitializeInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        match mcp_session::initialize_session(&input.server_id, &input.capabilities) {
            Ok(session_info) => { let _ = klave::notifier::send_json(&session_info); },
            Err(err) => klave::notifier::send_string(&format!("Failed to initialize session: {}", err)),
        }
    }

    fn mcp_session_status(cmd: String) {
        let input: mcp_session::StatusInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        match mcp_session::get_session_status(&input.session_id) {
            Ok(status) => {
                let _ = klave::notifier::send_json(&status);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to get session status: {}", err));
            }
        }
    }

    fn mcp_session_update(cmd: String) {
        let input: mcp_session::UpdateInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        match mcp_session::update_session(&input.session_id, &input.tool_name, input.enabled) {
            Ok(()) => {
                klave::notifier::send_string("Tool availability updated successfully.");
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to update tool availability: {}", err));
            }
        }
    }

    fn mcp_session_close(cmd: String) {
        let input: mcp_session::CloseInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        match mcp_session::close_session(&input.session_id) {
            Ok(_) => {
                klave::notifier::send_string("Session closed successfully.");
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to close session: {}", err));
            }
        }
    }

    fn llm_context_create(cmd: String) {
        let input: llm_integration::LlmContextCreateInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Initialize the execution context using klave_ai with the original system prompt
        // No need to modify the system prompt anymore
        let context_output = match klave_ai::graph_init_execution_context(&input.jwt_token, input.context.clone()) {
            Ok(output) => output,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to create LLM context: {}", err));
                return;
            }
        };

        // Note: User association should be done via separate user_associate_context transaction

        // After context creation, add MCP tools if there are any sessions
        if !input.session_ids.is_empty() {
            match llm_integration::add_tools_to_llm_context(&context_output.context_id, &input.session_ids) {
                Ok(_) => {
                    let _ = klave::notifier::send_json(&context_output);
                },
                Err(err) => {
                    klave::notifier::send_string(&format!(
                        "LLM context '{}' created but failed to add MCP tools: {}",
                        input.context.context_name,
                        err
                    ));
                }
            }
        } else {
            let _ = klave::notifier::send_json(&context_output);
        }
    }

    fn llm_context_add_tools(cmd: String) {
        let input: llm_integration::LlmContextInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let session_ids = match input.session_ids {
            Some(ids) => ids,
            None => {
                klave::notifier::send_string("No MCP session IDs provided to add tools from.");
                return;
            }
        };

        // Use the new tool management approach
        match llm_integration::add_tools_to_llm_context(&input.context_name, &session_ids) {
            Ok(_) => {
                klave::notifier::send_string(&format!(
                    "Tools from {} MCP sessions added to context '{}' successfully",
                    session_ids.len(),
                    input.context_name
                ));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to add tools to context: {}", err));
            }
        }
    }

    fn llm_context_send_prompt(cmd: String) {
        let input: llm_integration::LlmContextInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Use klave_ai to add the prompt directly
        let mut prompt_input = klave_ai::InferenceInput::default();
        prompt_input.jwt_token = input.jwt_token.clone();
        prompt_input.context_name = input.context_name;
        prompt_input.user_prompt = input.user_prompt;

        klave_ai::inference_add_prompt(prompt_input);
        klave::notifier::send_string("Prompt sent to LLM context successfully.");
    }

    fn llm_context_get_response(cmd: String) {
        let input: llm_integration::LlmContextInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Use klave_ai to get the response directly
        let mut pieces_input = klave_ai::InferenceInput::default();
        pieces_input.jwt_token = input.jwt_token.clone();
        pieces_input.context_name = input.context_name;
        pieces_input.nb_pieces = input.nb_pieces;
        
        klave_ai::inference_get_pieces(pieces_input);
        // Note: klave_ai::inference_get_pieces handles the response output directly
    }

    fn llm_context_get_messages(cmd: String) {
        let input: llm_integration::LlmContextInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Use klave_ai to get the messages directly
        let mut messages_input = klave_ai::InferenceInput::default();
        messages_input.jwt_token = input.jwt_token.clone();
        messages_input.context_name = input.context_name;
        messages_input.role = input.role;

        klave_ai::inference_get_messages(messages_input);
    }

    fn llm_context_get_parameters(cmd: String) {
        let input: llm_integration::LlmContextInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Use klave_ai to get the parameters directly
        let mut parameters_input = klave_ai::InferenceInput::default();
        parameters_input.jwt_token = input.jwt_token.clone();
        parameters_input.context_name = input.context_name;

        klave_ai::inference_get_parameters(parameters_input);
    }

    fn llm_context_get_cumulative_usage_metrics(cmd: String) {
        let input: llm_integration::LlmContextInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Use klave_ai to get the cumulative usage metrics directly
        let mut usage_metrics_input = klave_ai::InferenceInput::default();
        usage_metrics_input.jwt_token = input.jwt_token.clone();
        usage_metrics_input.context_name = input.context_name;

        klave_ai::inference_get_cumulative_usage_metrics(usage_metrics_input);
    }

    fn llm_context_get_usage_metrics_history(cmd: String) {
        let input: llm_integration::LlmContextInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Use klave_ai to get the usage metrics history directly
        let mut usage_metrics_history_input = klave_ai::InferenceInput::default();
        usage_metrics_history_input.jwt_token = input.jwt_token.clone();
        usage_metrics_history_input.context_name = input.context_name;

        klave_ai::inference_get_usage_metrics_history(usage_metrics_history_input);
    }

    fn llm_context_delete(cmd: String) {
        let input: llm_integration::LlmContextInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Use klave_ai to delete the execution context
        let mut context_input = klave_ai::InferenceInput::default();
        context_input.jwt_token = input.jwt_token.clone();
        context_input.context_name = input.context_name.clone();

        klave_ai::graph_delete_execution_context(&context_input);
        klave::notifier::send_string(&format!("LLM context '{}' deleted successfully.", input.context_name));
    }

    fn graph_save_component(cmd: String) {
        let input = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };
        klave_ai::graph_save_component(input);
    }
    fn graph_load_by_name(cmd: String) {
        let input = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };
        klave_ai::graph_load_by_name(input);
    }
    fn graph_unload_by_name(cmd: String) {
        let input = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };
        klave_ai::graph_unload_by_name(input);
    }
    fn graph_models(_: String) {
        klave_ai::graph_models();
    }

    fn mcp_capabilities_list(cmd: String) {
        match serde_json::from_str::<serde_json::Value>(&cmd) {
            Ok(input) => {
                if let Some(server_id) = input.get("server_id").and_then(|v| v.as_str()) {
                    let servers = match ledger_servers::LedgerServers::load() { 
                        Ok(s) => s, 
                        Err(_) => ledger_servers::LedgerServers::new() 
                    };
                    let server = match servers.get_server(server_id) {
                        Some(s) => s,
                        None => {
                            klave::notifier::send_string(&format!("Server with ID {} not found", server_id));
                            return;
                        }
                    };
                    if server.init_config.is_none() {
                        klave::notifier::send_string("Server does not support capabilities initialization.");
                        return;
                    }
                    let init_config = match server.init_config.clone() {
                        Some(config) => config,
                        None => {
                            klave::notifier::send_string(&format!("Server {} has no init_config", server.name));
                            return;
                        }
                    };
                    
                    match mcp_session::mcp_server_initialize(server.url.as_str(), &init_config, &server.auth_config) {
                        Ok(capabilities) => {
                            let _ = klave::notifier::send_json(&serde_json::json!({
                                "success": true,
                                "capabilities": capabilities,
                                "note": "These are the server's declared capabilities (what it supports)"
                            }));
                        },
                        Err(err) => {
                            klave::notifier::send_string(&format!("Failed to get capabilities: {}", err));
                        }
                    }
                } else {
                    klave::notifier::send_string("Missing server_id in capabilities list request");
                }
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input for capabilities list: {}", err));
            }
        }
    }

    fn mcp_update_tools(cmd: String) {
        match serde_json::from_str::<mcp_tools::UpdateToolsInput>(&cmd) {
            Ok(update) => {
                let mut servers = match ledger_servers::LedgerServers::load() { 
                    Ok(s) => s, 
                    Err(_) => ledger_servers::LedgerServers::new() 
                };
                match servers.set_server_tools(&update.server_id, update.tools) {
                    Ok(_) => { 
                        klave::notifier::send_string("Server tools updated successfully."); 
                    },
                    Err(err) => { 
                        klave::notifier::send_string(&format!("Failed to update server tools: {}", err)); 
                    }
                }
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input for update tools: {}", err));
            }
        }
    }
}

bindings::export!(Component with_types_in bindings);
