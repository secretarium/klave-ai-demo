use klave::{self, llm::{secret_llama_idl_v1}};
use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferencePersistenceDetails {
    pub db_host: String,
    pub db_name: String,
    pub db_user: String,
    pub db_password: String,
    pub enable_persistence: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphInitExecutionContextOverrides {
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub min_p: Option<f64>,
    pub max_tokens: Option<i32>,
    pub max_completion_tokens: Option<i32>,
    pub embeddings: Option<bool>,
    pub persistence: Option<InferencePersistenceDetails>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphInitExecutionContextInput {
    pub model_name: String,
    pub context_name: String,
    pub system_prompt: String,
    pub overrides: GraphInitExecutionContextOverrides
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceAddPromptInput {
    pub context_name: String,
    pub user_prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceAddFrameInput {
    pub context_name: String,
    pub user_prompt: String,
    pub frame_bytes_b64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextNameInput {
    pub context_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelNameInput {
    pub model_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceGetPiecesInput {
    pub context_name: String,
    pub nb_pieces: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceOutput {
    pub piece: Vec<u8>,
    pub complete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceComputeInput {
    pub context_name: String,
    pub input_tensor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptReference{
    pub filename: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceRagAddPromptOutput {
    pub user_prompt: String,
    pub references: Vec<PromptReference>,
}

/// @transaction
pub fn graph_save_component(input: secret_llama_idl_v1::MLComponent) {
    let builder_json = match serde_json::to_string(&input) {
        Ok(json) => json,
        Err(err) => {
            klave::notifier::send_string(&format!("Failed to serialize MLComponent: {}", err));
            return;
        }
    };
    match klave::llm::graph::save_component(
        &builder_json
    ) {
        Ok(_) => { let _ = klave::notifier::send_json(&"Success"); },
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return;
        }
    }
}

/// @query
pub fn graph_load_by_name(input: ModelNameInput) {
    match klave::llm::graph::load_by_name(&input.model_name) {
        Ok(_) => { let _ = klave::notifier::send_json(&"Success"); },
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return;
        }
    }
}

/// @query
pub fn graph_unload_by_name(input: ModelNameInput) {
    match klave::llm::graph::unload_by_name(&input.model_name) {
        Ok(_) => { let _ = klave::notifier::send_json(&"Success"); },
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return;
        }
    }
}

/// @query
pub fn graph_models() {
    match klave::llm::graph::models() {
        Ok(data) => { let _ = klave::notifier::send_json(&data); },
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return;
        }
    }
}

/// @query
pub fn graph_tokenizers() {
    match klave::llm::graph::tokenizers() {
        Ok(data) => { let _ = klave::notifier::send_json(&data); },
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return;
        }
    }
}

/// @query
pub fn graph_init_execution_context(mut input: GraphInitExecutionContextInput) {
    let sender = match klave::context::get("sender") {
        Ok(s) => s,
        Err(_) => {
            klave::notifier::send_string("Failed to get sender from context");
            return;
        }
    };
    input.context_name = format!("{}-{}", sender, input.context_name);
    let serialized_input = match serde_json::to_string(&input) {
        Ok(json) => json,
        Err(err) => {
            klave::notifier::send_string(&format!("Failed to serialize input: {}", err));
            return;
        }
    };
    match klave::llm::graph::init_execution_context(&serialized_input) {
        Ok(_) => klave::notifier::send_string(&input.context_name),
        Err(err) => klave::notifier::send_string(&err.to_string()),
    }
}

/// @query
pub fn graph_delete_execution_context(mut input: ContextNameInput) {
    let sender = match klave::context::get("sender") {
        Ok(s) => s,
        Err(_) => {
            klave::notifier::send_string("Failed to get sender from context");
            return;
        }
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    match klave::llm::graph::delete_execution_context(&input.context_name) {
        Ok(_) => klave::notifier::send_string("Deleted all execution contexts"),
        Err(err) => klave::notifier::send_string(&err.to_string()),
    }
}

/// @query
pub fn graph_delete_all_execution_contexts(_input: String) {
    match klave::llm::graph::delete_all_execution_contexts() {
        Ok(_) => klave::notifier::send_string(&format!("Deleted all execution contexts")),
        Err(err) => klave::notifier::send_string(&err.to_string()),
    }
}

/// @query
pub fn inference_add_prompt(mut input: InferenceAddPromptInput) {
    let sender = match klave::context::get("sender") {
        Ok(s) => s,
        Err(_) => {
            klave::notifier::send_string("Failed to get sender from context");
            return;
        },
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    match klave::llm::inference::add_prompt(&input.context_name, input.user_prompt.as_str()) {
        Ok(_) => klave::notifier::send_string(input.user_prompt.as_str()),
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return;
        }
    }
}

/// @query
pub fn inference_add_frame(mut input: InferenceAddFrameInput) {
    let sender = match klave::context::get("sender") {
        Ok(s) => s,
        Err(_) => {
            klave::notifier::send_string("Failed to get sender from context");
            return;
        },
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    match klave::llm::inference::add_frame(&input.context_name, input.user_prompt.as_str(), &input.frame_bytes_b64) {
        Ok(_) => klave::notifier::send_string("Frame added successfully"),
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return;
        }
    }
}

/// @query
pub fn inference_get_piece(mut input: ContextNameInput) {
    let sender = match klave::context::get("sender") {
        Ok(s) => s,
        Err(_) => {
            klave::notifier::send_string("Failed to get sender from context");
            return;
        }
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    match klave::llm::inference::get_piece(&input.context_name) {
        Ok(data) => {
            let _ = klave::notifier::send_json(&data);
        },
        Err(err) => {
            let _ = klave::notifier::send_string(&err.to_string());
        },
    }
}

/// @query
pub fn inference_get_pieces(mut input: InferenceGetPiecesInput) {
    let sender = match klave::context::get("sender") {
        Ok(s) => s,
        Err(_) => {
            klave::notifier::send_string("Failed to get sender from context");
            return;
        }
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    let mut output;

    loop {
        match klave::llm::inference::get_pieces(&input.context_name, input.nb_pieces) {
            Ok(data) => {
                // Convert Vec<u8> to &str for JSON deserialization
                // Deserialize the data into InferenceOutput
                match serde_json::from_str::<InferenceOutput>(&data) {
                    Ok(parsed_output) => {
                        output = parsed_output;
                        if !output.piece.is_empty() || output.complete {
                            let _ = klave::notifier::send_json(&output);
                        }
                        if output.complete {
                            break;
                        }
                    }
                    Err(_) => {
                        klave::notifier::send_string("Failed to parse inference output");
                        break;
                    }
                }
            }
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to get piece: {}", err));
                break;
            }
        }
    }
}

//I want to create a test that is deserializing a JSON string into a secret_llama_idl_v1::Model struct
#[cfg(test)]
mod tests {
    use super::*;           
    use klave::llm::{secret_llama_idl_v1::{MLComponent}};

    #[test]
    fn test_deserialize_component() {
        let json_data = r#"{
        "name": "mistral-7b-instruct-v0.1.Q4_K_M.gguf",
        "metadata": {
            "type": "Model",
            "local_path": "/path/to/model",
            "url": "https://example.com/mistral-7b-instruct-v0.1.Q4_K_M.gguf",
            "description": {
                "brief": "Powerful, efficient 7 billion parameter open-source language model for text generation and chat.",
                "task": "text-generation"
            },
            "format": "Gguf",
            "engine_type": "SgxLlamaCpp",
            "engine_config": {},
            "tensor_type": "Fp32",
            "dependencies": [],
            "parent_component": ""
        },
        "encryption_type": "None",
        "encryption_key": [],
        "hash_type": "None",
        "hash": [],
        "is_loaded": false,
        "access": "Public",
        "inactivity_timeout": 30000
    }"#;
        let model: MLComponent = match serde_json::from_str(json_data) {
            Ok(m) => m,
            Err(e) => panic!("Failed to deserialize model: {}", e),
        };
        assert_eq!(model.name, "mistral-7b-instruct-v0.1.Q4_K_M.gguf");
        assert_eq!(model.metadata.description.brief, "Powerful, efficient 7 billion parameter open-source language model for text generation and chat.");
        assert_eq!(model.metadata.description.task, "text-generation");
        assert_eq!(model.inactivity_timeout, 30000);
    }   

}