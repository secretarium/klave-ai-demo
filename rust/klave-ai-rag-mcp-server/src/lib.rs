#[allow(warnings)]
mod bindings;

use bindings::Guest;

use crate::{klave_ai::{GraphInitExecutionContextInput, GraphInitExecutionContextOverrides}, mcp_types::TextContent, utils::vector_to_string};
use klave::crypto::subtle;

pub mod klave_ai;
pub mod database;
pub mod ocr;
pub mod db_rag;
pub mod db_document;
pub mod db_model;
pub mod db_encrypted_content;
pub mod ledger_keys;
pub mod ledger_rag;
pub mod ledger_users;
pub mod mcp_types;
pub mod mcp_session;
pub mod utils;
pub mod crypto;
pub mod jwt_utils;

struct Component;
impl Guest for Component {

    fn register_routes() {
        klave::router::add_user_transaction(&String::from("pgsql_create"));
        klave::router::add_user_transaction(&String::from("pgsql_delete"));
        klave::router::add_user_query(&String::from("pgsql_list"));

        klave::router::add_user_transaction(&String::from("rag_create"));
        klave::router::add_user_transaction(&String::from("rag_delete"));
        klave::router::add_user_query(&String::from("rag_list"));
        klave::router::add_user_query(&String::from("rag_public_key"));
        
        klave::router::add_user_query(&String::from("rag_add_document"));
        klave::router::add_user_query(&String::from("rag_delete_document"));
        klave::router::add_user_query(&String::from("rag_document_list"));

        klave::router::add_user_transaction(&String::from("mcp_initialize"));
        klave::router::add_user_transaction(&String::from("mcp_initialized"));
        klave::router::add_user_query(&String::from("mcp_tool_list"));
        klave::router::add_user_query(&String::from("mcp_tool_call"));

        klave::router::add_user_transaction(&String::from("graph_save_component"));
        klave::router::add_user_query(&String::from("graph_load_by_name"));
        klave::router::add_user_query(&String::from("graph_unload_by_name"));
        klave::router::add_user_query(&String::from("graph_models"));

        klave::router::add_user_transaction(&String::from("ocr_create"));
        klave::router::add_user_transaction(&String::from("ocr_delete"));
        klave::router::add_user_query(&String::from("ocr_list"));
        klave::router::add_user_query(&String::from("ocr_upload"));

    }

    fn pgsql_create(cmd: String) {
        let input: database::CreateInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut clients = match database::Clients::load() {
            Ok(c) => c,
            Err(_) => {
                database::Clients::new()
            }
        };
        match clients.add(
            &input.host,
            &input.dbname,
            &input.user,
            &input.password
        ) {
            Ok(database_id) => {
                klave::notifier::send_string(&format!("{}", database_id));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to add database client: {}", err));
                return;
            }
        };
    }
    fn pgsql_delete(cmd: String) {
        let input: database::DeleteInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut clients = match database::Clients::load() {
            Ok(c) => c,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load clients: {}", err));
                return;
            }
        };
        if clients.delete(&input.database_id).is_err() {
            klave::notifier::send_string("Failed to add database client.");
            return;
        }
    }
    fn pgsql_list(_: String) {
        match database::Clients::load() {
            Ok(clients) => {
                let list_clients = match clients.list() {
                    Ok(list) => list,
                    Err(err) => {
                        klave::notifier::send_string(&format!("Failed to list clients: {}", err));
                        return;
                    }
                };
                let _ = klave::notifier::send_json(&list_clients);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load clients: {}", err));
            }
        }
    }

    fn rag_create(cmd: String) {
        let input: ledger_rag::CreateInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Ensure user is registered and get user ID
        let mut users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(_) => ledger_users::LedgerUsers::new()
        };

        let user_id = match users.ensure_user_registered(&input.jwt_token) {
            Ok(uid) => uid,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to process JWT token: {}", err));
                return;
            }
        };

        // Check if user can create global RAGs
        let is_global = input.is_global.unwrap_or(false);
        if is_global {
            match users.get_user_info(&input.jwt_token) {
                Ok(user_info) => {
                    if !user_info.can_create_global_rags {
                        klave::notifier::send_string("User not authorized to create global RAGs");
                        return;
                    }
                },
                Err(err) => {
                    klave::notifier::send_string(&format!("Failed to get user info: {}", err));
                    return;
                }
            }
        }

        let mut rags = match ledger_rag::LedgerRags::load() {
            Ok(c) => c,
            Err(_) => {
                ledger_rag::LedgerRags::new()
            }
        };
        
        // Generate a table name from the RAG name (sanitized for database use)
        let table_name = input.rag_name
            .to_lowercase()
            .replace(" ", "_")
            .replace("-", "_");

        // Set owner_id based on whether it's global or user-scoped
        let owner_id = if is_global { None } else { Some(user_id.as_str()) };
            
        match rags.add(
            &input.database_id,
            &table_name,           // Add table_name parameter
            &input.model_name,
            input.chunk_length,
            &input.rag_name,       // Move rag_name to correct position
            &input.tool_name,      // Add tool_name parameter
            input.description.as_deref(),
            owner_id,              // Owner ID (None for global RAGs)
            is_global              // Whether this is a global RAG
        ) {
            Ok(rag_id) => {
                // Add RAG to user's owned RAGs if not global
                if !is_global {
                    let _ = users.add_rag_to_user(&input.jwt_token, &rag_id);
                }
                klave::notifier::send_string(&format!("{}", rag_id));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to add rag: {}", err));
                return;
            }
        };        
    }
    fn rag_delete(cmd: String) {
        let input: ledger_rag::DeleteInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Ensure user is registered and get user ID
        let mut users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(_) => ledger_users::LedgerUsers::new()
        };

        let user_id = match users.ensure_user_registered(&input.jwt_token) {
            Ok(uid) => uid,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to process JWT token: {}", err));
                return;
            }
        };

        let mut rags = match ledger_rag::LedgerRags::load() {
            Ok(r) => r,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load RAGs: {}", err));
                return;
            }
        };

        // Check if user can delete this RAG (must be owner)
        match rags.can_user_delete(&input.rag_id, &user_id) {
            Ok(can_delete) => {
                if !can_delete {
                    klave::notifier::send_string("User not authorized to delete this RAG");
                    return;
                }
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to check RAG permissions: {}", err));
                return;
            }
        }

        // Remove RAG from user's owned RAGs
        let _ = users.remove_rag_from_user(&input.jwt_token, &input.rag_id);

        if rags.delete(&input.rag_id).is_err() {
            klave::notifier::send_string("Failed to delete RAG.");
        } else {
            klave::notifier::send_string("RAG deleted successfully.");
        }
    }
    fn rag_list(cmd: String) {
        let input: ledger_rag::ListInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Validate user readonly (no ledger modification in queries)
        let users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(_) => ledger_users::LedgerUsers::new()
        };

        let user_id = match users.validate_user_readonly(&input.jwt_token) {
            Ok(uid) => uid,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to process JWT token: {}", err));
                return;
            }
        };

        let rags = match ledger_rag::LedgerRags::load() {
            Ok(r) => r,
            Err(_) => {
                //Here record probably does not exist yet, so just return empty list
                let _ = klave::notifier::send_json(&Vec::<String>::new());
                return;
            }
        };

        // List RAGs that the user can access (owned by them or global)
        match rags.list_for_user(&user_id) {
            Ok(list) => {
                let _ = klave::notifier::send_json(&list);
            },
            Err(_) => {
                //Here record probably does not exist yet, so just return empty list
                let _ = klave::notifier::send_json(&Vec::<String>::new());
            }
        }
    }

    fn rag_add_document(cmd: String) {
        let input: db_rag::AddDocumentInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Validate user readonly (no ledger modification in queries)
        let users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(_) => ledger_users::LedgerUsers::new()
        };

        let user_id = match users.validate_user_readonly(&input.jwt_token) {
            Ok(uid) => uid,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to process JWT token: {}", err));
                return;
            }
        };

        // Check if user can access this RAG
        let rags = match ledger_rag::LedgerRags::load() {
            Ok(r) => r,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load RAGs: {}", err));
                return;
            }
        };

        match rags.can_user_access(&input.rag_id, &user_id) {
            Ok(can_access) => {
                if !can_access {
                    klave::notifier::send_string("User not authorized to add documents to this RAG");
                    return;
                }
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to check RAG permissions: {}", err));
                return;
            }
        }

        // Validate OCR requirements if OCR processing is requested
        if input.perform_ocr.unwrap_or(false) {
            if input.ocr_id.is_none() {
                klave::notifier::send_string("OCR ID is required when perform_ocr is true");
                return;
            }            
        }

        // Validate overlap ratio
        if let Some(ratio) = input.overlap_ratio {
            if ratio < 0.0 || ratio > 1.0 {
                klave::notifier::send_string("Overlap ratio must be between 0.0 and 1.0");
                return;
            }
        }

        // Process document content (OCR or direct)
        let document_content = if input.perform_ocr.unwrap_or(false) {            
            match ocr::perform_ocr_processing(&input) {
                Ok(ocr_text) => ocr_text,
                Err(err) => {
                    klave::notifier::send_string(&format!("OCR processing failed: {}", err));
                    return;
                }
            }
        } else {
            input.document.content.clone()
        };

        let ledger_rag = match ledger_rag::LedgerRag::load(&input.rag_id) {
            Ok(r) => r,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to add document to rag: {}", err));
                return;
            }
        };

        let model_n_embd = match klave::llm::graph::model_n_embd(ledger_rag.model_name.as_str()) {
            Ok(m) => match m.parse::<i32>() {
                Ok(val) => val,
                Err(err) => {
                    klave::notifier::send_string(&format!("Failed to parse model_n_embd as i32: {}", err));
                    return;
                }
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to get model: {}", err));
                return;
            }
        };

        let mut docs = match db_document::DBDocuments::load(&ledger_rag.database_id, Some(ledger_rag.table_name.as_str())) {
            Ok(d) => d,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load db documents: {}", err));
                return;
            }
        };

        let mut encrypted_contents = match db_encrypted_content::DBEncryptedContents::load(
            ledger_rag.database_id.as_str(), Some(ledger_rag.table_name.as_str())
        ) {
            Ok(r) => r,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load db encrypted contents: {}", err));
                return;
            }
        };

        let mut rags = match db_rag::DBRags::load(
            ledger_rag.database_id.as_str(),
            Some(ledger_rag.table_name.as_str()),
            model_n_embd,
        ) {
            Ok(r) => r,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load rag database: {}", err));
                return;
            }
        };

        // Update document metadata based on OCR processing
        let content_type = if input.perform_ocr.unwrap_or(false) {
            "text/plain".to_string() // OCR always produces plain text
        } else {
            input.document.content_type.clone()
        };

        let doc_id = match docs.add(
            &input.document.date, 
            &input.document.version, 
            &content_type,
            &input.document.url, 
            document_content.len() as i32
        ) {
            Ok(id) => id,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to add document: {}", err));
                return;
            }
        };

        // let keys = match ledger_keys::LedgerKeys::load() {
        //     Ok(k) => k,
        //     Err(err) => {
        //         klave::notifier::send_string(&format!("Failed to load keys: {}", err));
        //         return;
        //     }
        // };

        let context_name = format!("model-{}-rag-{}-doc-{}", ledger_rag.model_name, &input.rag_id, input.document.url);
        let context_input = GraphInitExecutionContextInput {
            model_name: ledger_rag.model_name.clone(),
            context_name: context_name.clone(),
            system_prompt: String::new(),
            overrides : GraphInitExecutionContextOverrides {
                temperature: Some(0.15),
                top_p: Some(0.9),
                embeddings: Some(true),
                min_p: None,
                max_tokens: None,
                max_completion_tokens: None,
                persistence: None,
            }
        };
        let context_input_json = match serde_json::to_string(&context_input) {
            Ok(json) => json,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to serialize context input: {}", err));
                return;
            }
        };
        match klave::llm::graph::init_execution_context(&context_input_json) {
            Ok(_) => (),
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to initialize execution context: {}", err));
                return;
            }
        };

        // Use semantic chunking based on the strategy
        let chunking_strategy = input.chunking_strategy.unwrap_or_default();
        let max_chars = input.nb_chars_per_chunk.unwrap_or(ledger_rag.chunk_length) as usize;
        
        // Create overlapping string chunks instead of token chunks
        let overlap_ratio = input.overlap_ratio.unwrap_or(0.25); // Default 25% overlap between chunks
        let string_chunks = db_rag::create_overlapping_string_chunks(
            &document_content,
            max_chars,
            &chunking_strategy,
            overlap_ratio
        );

        if string_chunks.is_empty() {
            klave::notifier::send_string(&format!("No chunks created from document content: {}, {:?}, {}", max_chars, serde_json::to_string(&chunking_strategy), document_content));
            return;
        }

        // Get batch size parameter (default to 1 for no batching)
        let batch_size = input.batch_size.unwrap_or(1) as usize;
        
        // Validate batch size
        if batch_size == 0 {
            klave::notifier::send_string("Batch size must be greater than 0");
            return;
        }

        // Process chunks in batches
        let mut chunk_id = 0;
        let chunks: Vec<&String> = string_chunks.iter().collect();
        
        for batch in chunks.chunks(batch_size) {
            // Convert to Vec<&str> for the get_embeddings API
            let batch_str_refs: Vec<&str> = batch.iter().map(|s| s.as_str()).collect();
            
            // Get embeddings for all chunks in the batch at once
            // This significantly improves efficiency when batch_size > 1
            let batch_embeddings = match klave::llm::inference::get_embeddings(
                &context_name,
                batch_str_refs
            ) {
                Ok(embeddings) => embeddings,
                Err(err) => {
                    klave::notifier::send_string(&format!("Failed to get embeddings for batch: {}", err));
                    return;
                }
            };

            // Verify that we got the expected number of embeddings
            if batch_embeddings.len() != batch.len() {
                klave::notifier::send_string(&format!("Mismatch: expected {} embeddings, got {}", batch.len(), batch_embeddings.len()));
                return;
            }

            // Process each chunk in the batch with its corresponding embedding
            for (chunk_text, embeddings) in batch.iter().zip(batch_embeddings.iter()) {
                match encrypted_contents.add(chunk_text.as_bytes(), None, None, &ledger_rag.model_name) {
                    Ok(id) => id,
                    Err(_err) => {
                        // If it fails, continue without encrypted content
                        String::new()
                    }
                };

                match rags.add(
                    &doc_id,
                    &vector_to_string(embeddings),
                    &crypto::compute_sha256_hex_string(chunk_text.as_bytes()),
                    &chunk_id,
                    &ledger_rag.chunk_length,
                    "",
                    ""
                ) {
                    Ok(_) => {
                        // klave::notifier::send_string(&format!("Chunk {} added with rag_id {}", chunk_id, rag_id));
                    },
                    Err(err) => {
                        klave::notifier::send_string(&format!("Failed to add RAG chunk: {}", err));
                        return;
                    }
                };
                chunk_id += 1;
            }
        }        

        match klave::llm::graph::delete_execution_context(&context_name) {
            Ok(_) => {
                klave::notifier::send_string(&format!("RAG document added successfully with {} chunks.", chunk_id));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to delete execution context: {}", err));
                return;
            }
        };
    }    
    fn rag_delete_document(cmd: String) {
        let input: db_rag::DeleteDocumentInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Validate user readonly (no ledger modification in queries)
        let users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(_) => ledger_users::LedgerUsers::new()
        };

        let user_id = match users.validate_user_readonly(&input.jwt_token) {
            Ok(uid) => uid,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to process JWT token: {}", err));
                return;
            }
        };

        // Check if user can access this RAG
        let rags = match ledger_rag::LedgerRags::load() {
            Ok(r) => r,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load RAGs: {}", err));
                return;
            }
        };

        match rags.can_user_access(&input.rag_id, &user_id) {
            Ok(can_access) => {
                if !can_access {
                    klave::notifier::send_string("User not authorized to delete documents from this RAG");
                    return;
                }
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to check RAG permissions: {}", err));
                return;
            }
        }

        // Load the RAG to get database information
        let ledger_rag = match ledger_rag::LedgerRag::load(&input.rag_id) {
            Ok(r) => r,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load RAG: {}", err));
                return;
            }
        };

        // TODO: Implement actual document deletion from database
        // This should delete the document from the RAG's database table
        // For now, just acknowledge the request
        klave::notifier::send_string(&format!("Document deletion requested for RAG {} document {}", input.rag_id, input.document_id));
    }
    fn rag_document_list(cmd: String) {
        let input: db_rag::DocumentListInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        // Validate user readonly (no ledger modification in queries)
        let users = match ledger_users::LedgerUsers::load() {
            Ok(u) => u,
            Err(_) => ledger_users::LedgerUsers::new()
        };

        let user_id = match users.validate_user_readonly(&input.jwt_token) {
            Ok(uid) => uid,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to process JWT token: {}", err));
                return;
            }
        };

        // Check if user can access this RAG
        let rags = match ledger_rag::LedgerRags::load() {
            Ok(r) => r,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load RAGs: {}", err));
                return;
            }
        };

        match rags.can_user_access(&input.rag_id, &user_id) {
            Ok(can_access) => {
                if !can_access {
                    klave::notifier::send_string("User not authorized to list documents from this RAG");
                    return;
                }
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to check RAG permissions: {}", err));
                return;
            }
        }

        let ledger_rag = match ledger_rag::LedgerRag::load(&input.rag_id) {
            Ok(r) => r,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to list rag document: {}", err));
                return;
            }
        };

        let docs = match db_document::DBDocuments::load(&ledger_rag.database_id, Some(ledger_rag.table_name.as_str())) {
            Ok(d) => d,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load db documents: {}", err));
                return;
            }
        };

        match docs.list() {
            Ok(list) => {
                let _ = klave::notifier::send_json(&list);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to list documents: {}", err));
            }
        }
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

    fn mcp_initialize(cmd: String) {
        // Parse JSON-RPC request
        let rpc_req: crate::mcp_types::MCPClientInitializeInput = match serde_json::from_str(&cmd) {
            Ok(req) => req,
            Err(err) => {
                let error = crate::mcp_types::JsonRpcError::<crate::mcp_types::MCPError> {
                    jsonrpc: "2.0".to_string(),
                    id: None,
                    error: crate::mcp_types::MCPError {
                        code: crate::mcp_types::PARSE_ERROR,
                        message: format!("Parse error: {}", err),
                        data: None,
                    },
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        // Determine session_id: prefer context sender, fallback to server_id
        let session_id = match klave::context::get("sender") {
            Ok(sid) => sid,
            Err(_) => rpc_req.client_info.name.clone(), // Fallback to client name if no sender in context
        };

        // Create MCP session using client info (if available)
        let client_info = Some(crate::mcp_types::ClientInfo {
            name: rpc_req.client_info.name.clone(),
            version: rpc_req.client_info.version.clone(),
        });
        let session = crate::mcp_session::McpSession {
            session_id: session_id.clone(),
            client_info,
            created_at: 0, // TODO: Replace with real timestamp if needed
            initialized: false,
        };
        if let Err(err) = crate::mcp_session::create_session(&session) {
            klave::notifier::send_string(&format!("Failed to create MCP session: {}", err));
            // Continue to respond with capabilities anyway
        }

        // Compose MCP capabilities (tools only for RAG)
        let capabilities = crate::mcp_types::MCPServerCapabilities {
            tools: Some(crate::mcp_types::ToolCapabilities { list_changed: Some(true) }),
            resources: None,
            prompts: None,
            logging: None,
            sampling: None,
        };

        let result = crate::mcp_types::MCPInitializeResult {
            session_id,
            capabilities,
        };

        let _ = klave::notifier::send_json(&result);
    }
    fn mcp_initialized(_: String) {
        // Get session id from context sender or fallback to error
        let session_id = match klave::context::get("sender") {
            Ok(sid) => sid,
            Err(_) => {
                klave::notifier::send_string("Failed to get session id from context");
                return;
            }
        };

        // Load session from ledger
        let mut session = match crate::mcp_session::get_session(&session_id) {
            Ok(Some(s)) => s,
            Ok(None) => {
                klave::notifier::send_string(&format!("Session {} not found", session_id));
                return;
            }
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load session: {}", err));
                return;
            }
        };

        // Flag session as initialized and persist
        session.initialized = true;
        if let Err(err) = crate::mcp_session::create_session(&session.clone()) {
            klave::notifier::send_string(&format!("Failed to update session: {}", err));
            return;
        }
        klave::notifier::send_string(&format!("MCP session {} initialized. Ready for tool calls.", session_id));
    }
    fn mcp_tool_list(cmd: String) {
        let _input: crate::mcp_types::MCPToolListInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::PARSE_ERROR,
                    message: format!("Invalid input: {}", err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        let mut tools = Vec::new();

        // Load all RAGs and create a tool for each one (no user filtering for MCP)
        let rags = match ledger_rag::LedgerRags::load() {
            Ok(r) => r,
            Err(_) => {
                // If no RAGs exist, return empty tool list
                let result = crate::mcp_types::MCPToolListResult { tools };
                let _ = klave::notifier::send_json(&result);
                return;
            }
        };

        match rags.list() {
            Ok(rag_list) => {
                for rag in rag_list {
                    // Use the user-specified tool_name with "search-" prefix
                    let tool_name = format!("search-{}", rag.tool_name);
                    
                    // Use description if provided, otherwise create a default one
                    let description = rag.description.unwrap_or_else(|| {
                        format!("Search in the '{}' knowledge base using the {} model", rag.rag_name, rag.model_name)
                    });

                    tools.push(crate::mcp_types::MCPToolDescription {
                        name: tool_name,
                        description: Some(description),
                        input_schema: vec![
                            crate::mcp_types::MCPToolArg {
                                name: "query".to_string(),
                                arg_type: "string".to_string(),
                                description: "Search query or question to find relevant information".to_string(),
                            },
                            crate::mcp_types::MCPToolArg {
                                name: "nChunks".to_string(),
                                arg_type: "integer".to_string(),
                                description: "Number of relevant chunks to return (1-20, default: 5)".to_string(),
                            }
                        ],
                    });
                }
            },
            Err(_) => {
                // If listing fails, return empty tool list
            }
        }

        let result = crate::mcp_types::MCPToolListResult { tools };
        let _ = klave::notifier::send_json(&result);
    }
    fn mcp_tool_call(cmd: String) {
        let input: crate::mcp_types::MCPToolCall = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::PARSE_ERROR,
                    message: format!("Invalid input: {}", err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        // Extract tool name by removing "search-" prefix
        let target_tool_name = if input.name.starts_with("search-") {
            input.name.strip_prefix("search-").unwrap()
        } else {
            let error = crate::mcp_types::MCPError {
                code: crate::mcp_types::METHOD_NOT_FOUND,
                message: format!("Unknown tool: {}", input.name),
                data: None,
            };
            let _ = klave::notifier::send_json(&error);
            return;
        };

        // Load RAGs and find the one whose tool_name matches (no user filtering for MCP)
        let rags = match ledger_rag::LedgerRags::load() {
            Ok(r) => r,
            Err(_) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::RESOURCE_NOT_FOUND,
                    message: "No RAG databases are configured".to_string(),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        let ledger_rag = match rags.list() {
            Ok(list) => {
                match list.into_iter().find(|rag| rag.tool_name == target_tool_name) {
                    Some(rag) => rag,
                    None => {
                        let error = crate::mcp_types::MCPError {
                            code: crate::mcp_types::RESOURCE_NOT_FOUND,
                            message: format!("Tool '{}' not found", input.name),
                            data: None,
                        };
                        let _ = klave::notifier::send_json(&error);
                        return;
                    }
                }
            },
            Err(_) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::RESOURCE_NOT_FOUND,
                    message: "Failed to load RAG list".to_string(),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        // Validate input parameters
        let query = match input.arguments.get("query") {
            Some(serde_json::Value::String(q)) => q.clone(),
            _ => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::INVALID_PARAMS,
                    message: "Invalid params: query is required and must be a string".to_string(),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        let n_chunks = match input.arguments.get("nChunks") {
            Some(serde_json::Value::Number(n)) => {
                n.as_i64().unwrap_or(5) as i32
            },
            _ => 2, // Default value
        };

        if n_chunks <= 0 || n_chunks > 20 {
            let error = crate::mcp_types::MCPError {
                code: crate::mcp_types::INVALID_PARAMS,
                message: "Invalid params: nChunks must be between 1 and 20".to_string(),
                data: None,
            };
            let _ = klave::notifier::send_json(&error);
            return;
        }

        let mut response = crate::mcp_types::MCPToolCallOutput {
            content: Vec::<TextContent>::new(),
            is_error: None,
        };

        // Process the specific RAG
        let context_name = format!("model-{}-rag-{}-prompt-{}", ledger_rag.model_name, &ledger_rag.rag_id, crypto::compute_sha256_hex_string(&query.as_bytes()));
        let context_input = GraphInitExecutionContextInput {
            model_name: ledger_rag.model_name.clone(),
            context_name: context_name.clone(),
            system_prompt: String::new(),
            overrides: GraphInitExecutionContextOverrides {
                temperature: Some(0.8),
                top_p: Some(0.9),
                embeddings: Some(true),
                min_p: None,
                max_tokens: None,
                max_completion_tokens: None,
                persistence: None,
            }
        };
        let context_input_json = match serde_json::to_string(&context_input) {
            Ok(json) => json,
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::INTERNAL_ERROR,
                    message: format!("Failed to serialize context input: {}", err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };
        match klave::llm::graph::init_execution_context(&context_input_json) {
            Ok(_) => (),
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::MODEL_ERROR,
                    message: format!("Failed to initialize execution context: {}", err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        let n_embd = match klave::llm::inference::model_n_embd(&context_name) {
            Ok(n) => i32::from_str_radix(&n, 10).unwrap(),
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::MODEL_ERROR,
                    message: format!("Failed to get model n_embd: {}", err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        // Get embeddings for the query using the same approach as in rag_add_document
        let embeddings = match klave::llm::inference::get_embeddings(
            &context_name,
            vec![query.as_str()]
        ) {
            Ok(embeddings_vec) => {
                if embeddings_vec.is_empty() {
                    let error = crate::mcp_types::MCPError {
                        code: crate::mcp_types::MODEL_ERROR,
                        message: "No embeddings returned for query".to_string(),
                        data: None,
                    };
                    let _ = klave::notifier::send_json(&error);
                    return;
                } else {
                    embeddings_vec[0].clone()
                }
            },
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::MODEL_ERROR,
                    message: format!("Failed to get embeddings for query: {}", err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        match klave::llm::graph::delete_execution_context(&context_name) {
            Ok(_) => (),
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::MODEL_ERROR,
                    message: format!("Failed to delete execution context: {}", err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        // Check if all required tables exist before attempting to load them
        let rag_table_name = &ledger_rag.table_name;
        let documents_table_name = format!("{}_documents", rag_table_name);
        let encrypted_contents_table_name = format!("{}_encrypted_contents", rag_table_name);

        let rag_table_exists = match database::check_table_exists(&ledger_rag.database_id, rag_table_name) {
            Ok(exists) => exists,
            Err(_) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::DATABASE_ERROR,
                    message: format!("Failed to check if RAG table exists for '{}'", ledger_rag.rag_name),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        let documents_table_exists = match database::check_table_exists(&ledger_rag.database_id, &documents_table_name) {
            Ok(exists) => exists,
            Err(_) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::DATABASE_ERROR,
                    message: format!("Failed to check if documents table exists for '{}'", ledger_rag.rag_name),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        let encrypted_contents_table_exists = match database::check_table_exists(&ledger_rag.database_id, &encrypted_contents_table_name) {
            Ok(exists) => exists,
            Err(_) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::DATABASE_ERROR,
                    message: format!("Failed to check if encrypted contents table exists for '{}'", ledger_rag.rag_name),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        // Skip this RAG if any required tables don't exist (meaning no documents have been added)
        if !rag_table_exists || !documents_table_exists || !encrypted_contents_table_exists {
            response.content.push(TextContent {
                content_type: "text".to_string(),
                text: format!("No documents found in the '{}' RAG database. Please add documents first using rag_add_document.", ledger_rag.rag_name),
            });
            let _ = klave::notifier::send_json(&response);
            return;
        }

        let mut db_rags = match db_rag::DBRags::load(
            ledger_rag.database_id.as_str(),
            Some(ledger_rag.table_name.as_str()),
            n_embd,
        ) {
            Ok(r) => r,
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::DATABASE_ERROR,
                    message: format!("Failed to load RAG database '{}': {}", ledger_rag.rag_name, err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        // Check if there are any documents in the RAG before searching
        let document_list = match db_rags.list() {
            Ok(list) => list,
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::DATABASE_ERROR,
                    message: format!("Failed to list documents in RAG '{}': {}", ledger_rag.rag_name, err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        if document_list.is_empty() {
            response.content.push(TextContent {
                content_type: "text".to_string(),
                text: format!("No documents found in the '{}' RAG database. Please add documents first using rag_add_document.", ledger_rag.rag_name),
            });
            let _ = klave::notifier::send_json(&response);
            return;
        }

        let results = match db_rags.search_nearest_with_context(&embeddings, n_chunks, db_rag::DistanceMetric::COSINE) {
            Ok(res) => res,
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::RESOURCE_NOT_FOUND,
                    message: format!("Failed to search nearest in RAG '{}': {}", ledger_rag.rag_name, err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        let encrypted_contents = match db_encrypted_content::DBEncryptedContents::load(
            ledger_rag.database_id.as_str(),
            Some(ledger_rag.table_name.as_str())
        ) {
            Ok(r) => r,
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::RESOURCE_NOT_FOUND,
                    message: format!("Failed to load encrypted content for RAG '{}': {}", ledger_rag.rag_name, err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        let docs = match db_document::DBDocuments::load(
            &ledger_rag.database_id, 
            Some(ledger_rag.table_name.as_str())
        ) {
            Ok(d) => d,
            Err(err) => {
                let error = crate::mcp_types::MCPError {
                    code: crate::mcp_types::DATABASE_ERROR,
                    message: format!("Failed to load db documents for RAG '{}': {}", ledger_rag.rag_name, err),
                    data: None,
                };
                let _ = klave::notifier::send_json(&error);
                return;
            }
        };

        // Add content from RAG results if available
        if !results.is_empty() {
            for result in &results {
                let main_content = match encrypted_contents.get(
                    &result.chunk.hash.to_string(),
                    &ledger_rag.model_name,
                    &result.chunk.encryption_public_key,
                ) {
                    Ok(ec) => ec.encrypted_content.clone(),
                    Err(err) => {
                        let error = crate::mcp_types::MCPError {
                            code: crate::mcp_types::DATABASE_ERROR,
                            message: format!("Failed to get encrypted content from RAG '{}': {}", ledger_rag.rag_name, err),
                            data: None,
                        };
                        let _ = klave::notifier::send_json(&error);
                        return;
                    }
                };

                // // Get previous chunk content if available
                // let previous_content = if let Some(ref prev_chunk) = result.previous_chunk {
                //     match encrypted_contents.get(
                //         &prev_chunk.hash.to_string(),
                //         &ledger_rag.model_name,
                //         &prev_chunk.encryption_public_key,
                //     ) {
                //         Ok(ec) => Some(ec.encrypted_content.clone()),
                //         Err(_) => None,
                //     }
                // } else {
                //     None
                // };

                // // Get next chunk content if available
                // let next_content = if let Some(ref next_chunk) = result.next_chunk {
                //     match encrypted_contents.get(
                //         &next_chunk.hash.to_string(),
                //         &ledger_rag.model_name,
                //         &next_chunk.encryption_public_key,
                //     ) {
                //         Ok(ec) => Some(ec.encrypted_content.clone()),
                //         Err(_) => None,
                //     }
                // } else {
                //     None
                // };

                let document = match docs.get(&result.chunk.document_id) {
                    Ok(doc) => doc,
                    Err(err) => {
                        let error = crate::mcp_types::MCPError {
                            code: crate::mcp_types::DATABASE_ERROR,
                            message: format!("Failed to get document from RAG '{}': {}", ledger_rag.rag_name, err),
                            data: None,
                        };
                        let _ = klave::notifier::send_json(&error);
                        return;
                    }
                };

                let chunk = crate::mcp_types::RagChunkDetail {
                    content: main_content,
                    filename: document.url.clone(),
                };

                response.content.push(TextContent {
                    content_type: "application/json".to_string(),
                    text: serde_json::to_string(&chunk).unwrap(),
                });
            }
        } else {
            response.content.push(TextContent {
                content_type: "text".to_string(),
                text: format!("No relevant documents found in the '{}' RAG database for your query.", ledger_rag.rag_name),
            });
        }

        let _ = klave::notifier::send_json(&response);
    }

    fn ocr_create(cmd: String) {
        let input: ocr::CreateInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut clients = match ocr::Clients::load() {
            Ok(c) => c,
            Err(_) => {
                ocr::Clients::new()
            }
        };
        match clients.add(
            &input.host,
            input.user.as_deref(),
            input.password.as_deref()
        ) {
            Ok(ocr_id) => {
                klave::notifier::send_string(&format!("{}", ocr_id));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to add ocr client: {}", err));
                return;
            }
        };
    }
    fn ocr_delete(cmd: String) {
        let input: ocr::DeleteInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let mut clients = match ocr::Clients::load() {
            Ok(c) => c,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load clients: {}", err));
                return;
            }
        };
        if clients.delete(&input.ocr_id).is_err() {
            klave::notifier::send_string("Failed to add ocr client.");
            return;
        }
    }
    fn ocr_list(_: String) {
        match ocr::Clients::load() {
            Ok(clients) => {
                let list_clients = match clients.list() {
                    Ok(list) => list,
                    Err(err) => {
                        klave::notifier::send_string(&format!("Failed to list clients: {}", err));
                        return;
                    }
                };
                let _ = klave::notifier::send_json(&list_clients);
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load clients: {}", err));
            }
        }
    }
    fn ocr_upload(cmd: String) {
        let input: ocr::UploadInput = match serde_json::from_str(&cmd) {
            Ok(input) => input,
            Err(err) => {
                klave::notifier::send_string(&format!("Invalid input: {}", err));
                return;
            }
        };

        let client = match ocr::Client::load(input.ocr_id.clone()) {
            Ok(c) => c,
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to load clients: {}", err));
                return;
            }
        };
        match client.upload(&input) {
            Ok(response) => {
                klave::notifier::send_string(&format!("Upload successful: {}", serde_json::to_string(&response).unwrap()));
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to upload: {}", err));
            }
        };
    }

}

bindings::export!(Component with_types_in bindings);
