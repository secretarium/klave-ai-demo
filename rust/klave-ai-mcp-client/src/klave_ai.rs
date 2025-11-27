use klave::{self, llm::secret_llama_idl_v1};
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
pub struct GraphInitExecutionContextOutput {
    pub context_id: String,
    pub system_prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelNameInput {
    pub model_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
    pub context_name: String,
    pub user_prompt: Option<String>,
    pub frame_bytes_b64: Option<String>,
    pub nb_pieces: Option<i32>,
    pub role: Option<i32>,
}

//Default InferenceInput to everything empty or None
impl Default for InferenceInput {
    fn default() -> Self {
        InferenceInput {
            jwt_token: String::new(),
            context_name: String::new(),
            user_prompt: None,
            frame_bytes_b64: None,
            nb_pieces: None,
            role: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[repr(u8)]
pub enum ResponsePieceType {
    Content = 0,
    ReasoningContent = 1,
    ToolCalls = 2,
    Completion = 3,
}

impl<'de> Deserialize<'de> for ResponsePieceType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::Error;
        let value = u8::deserialize(deserializer)?;
        match value {
            0 => Ok(ResponsePieceType::Content),
            1 => Ok(ResponsePieceType::ReasoningContent),
            2 => Ok(ResponsePieceType::ToolCalls),
            3 => Ok(ResponsePieceType::Completion),
            _ => Err(D::Error::custom(format!("Invalid ResponsePieceType value: {}", value))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponsePiece {
    #[serde(rename = "type")]
    pub piece_type: ResponsePieceType,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MultiInferenceOutput {
    pub pieces: Vec<ResponsePiece>,
    pub complete: bool,
}

impl<'de> Deserialize<'de> for MultiInferenceOutput {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::Error;
        
        #[derive(Deserialize)]
        struct RawMultiInferenceOutput {
            pieces: Vec<String>,
            complete: bool,
        }
        
        let raw = RawMultiInferenceOutput::deserialize(deserializer)?;
        
        // Parse each piece from JSON string
        let mut pieces = Vec::new();
        for piece_str in raw.pieces {
            let piece: ResponsePiece = serde_json::from_str(&piece_str)
                .map_err(|e| D::Error::custom(format!("Failed to parse piece JSON: {}", e)))?;
            pieces.push(piece);
        }
        
        Ok(MultiInferenceOutput {
            pieces,
            complete: raw.complete,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallInfo {
    pub function_name: String,
    pub arguments: serde_json::Value,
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
        Ok(_) => { 
            let _ = klave::notifier::send_json(&"Success"); 
        },
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return;
        }
    }
}

/// @query
pub fn graph_load_by_name(input: ModelNameInput) {
    match klave::llm::graph::load_by_name(&input.model_name) {
        Ok(_) => { 
            let _ = klave::notifier::send_json(&"Success"); 
        },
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
pub fn graph_init_execution_context(jwt_token: &str, mut input: GraphInitExecutionContextInput) -> Result<GraphInitExecutionContextOutput, Box<dyn std::error::Error>> {
    let sender = if jwt_token.is_empty() {
        "unknown".to_string()
    } else {
        jwt_token.to_string()
    };
    input.context_name = format!("{}-{}", sender, input.context_name);
    let serialized_input = match serde_json::to_string(&input) {
        Ok(json) => json,
        Err(err) => {
            return Err(format!("Failed to serialize input: {}", err).into());
        }
    };
    match klave::llm::graph::init_execution_context(&serialized_input) {
        Ok(_) => (),
        Err(err) => {
            return Err(err);
        }
    }
    Ok(GraphInitExecutionContextOutput {
                context_id: input.context_name.clone(),
                system_prompt: input.system_prompt.clone(),
            })
}

/// @query
pub fn graph_delete_execution_context(input: &InferenceInput) {
    let sender = if input.jwt_token.is_empty() {
        match klave::context::get("sender") {
            Ok(s) => s,
            Err(_) => {
                klave::notifier::send_string("Failed to get sender from context");
                return;
            }
        }
    } else {
        input.jwt_token.clone()
    };
    // Prepend the sender to the context name
    let context_name = format!("{}-{}", sender, input.context_name);

    match klave::llm::graph::delete_execution_context(&context_name) {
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
pub fn inference_add_prompt(mut input: InferenceInput) {
    let sender = if input.jwt_token.is_empty() {
        match klave::context::get("sender") {
            Ok(s) => s,
            Err(_) => {
                klave::notifier::send_string("Failed to get sender from context");
                return;
            }
        }
    } else {
        input.jwt_token.clone()
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    let user_prompt = match &input.user_prompt {
        Some(prompt) => prompt,
        None => {
            klave::notifier::send_string("User prompt is required");
            return;
        }
    };

    match klave::llm::inference::add_prompt(&input.context_name, user_prompt.as_str()) {
        Ok(_) => klave::notifier::send_string(user_prompt.as_str()),
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return;
        }
    }
}

/// @query
pub fn inference_add_frame(mut input: InferenceInput) {
    let sender = if input.jwt_token.is_empty() {
        match klave::context::get("sender") {
            Ok(s) => s,
            Err(_) => {
                klave::notifier::send_string("Failed to get sender from context");
                return;
            }
        }
    } else {
        input.jwt_token.clone()
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    let frame_bytes_b64 = match &input.frame_bytes_b64 {
        Some(frame) => frame,
        None => {
            klave::notifier::send_string("Frame bytes (base64) are required");
            return;
        }
    };

    let user_prompt = match &input.user_prompt {
        Some(prompt) => prompt,
        None => {
            klave::notifier::send_string("User prompt is required");
            return;
        }
    };

    match klave::llm::inference::add_frame(&input.context_name, user_prompt.as_str(), &frame_bytes_b64) {
        Ok(_) => klave::notifier::send_string("Frame added successfully"),
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return;
        }
    }
}

/// @query
pub fn inference_get_piece(mut input: InferenceInput) {
    let sender = if input.jwt_token.is_empty() {
        match klave::context::get("sender") {
            Ok(s) => s,
            Err(_) => {
                klave::notifier::send_string("Failed to get sender from context");
                return;
            }
        }
    } else {
        input.jwt_token.clone()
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
pub fn inference_get_pieces(mut input: InferenceInput) {
    let sender = if input.jwt_token.is_empty() {
        match klave::context::get("sender") {
            Ok(s) => s,
            Err(_) => {
                klave::notifier::send_string("Failed to get sender from context");
                return;
            }
        }
    } else {
        input.jwt_token.clone()
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    let nb_pieces = match input.nb_pieces {
        Some(n) => n,
        None => {
            5 // default value            
        }
    };

    loop {
        match klave::llm::inference::get_pieces(&input.context_name, nb_pieces) {
            Ok(data) => {
                match serde_json::from_str::<MultiInferenceOutput>(&data) {
                    Ok(parsed_output) => {
                        // Send the pieces directly as received
                        let _ = klave::notifier::send_json(&parsed_output);
                        
                        // Break if complete
                        if parsed_output.complete {
                            klave::notifier::send_string(&format!("Inference complete"));
                            break;
                        }
                    }
                    Err(err) => {
                        klave::notifier::send_string(&format!("Failed to parse inference output: {}, {}", err, data));
                        break;
                    }
                }
            }
            Err(err) => {
                klave::notifier::send_string(&format!("Failed to get pieces: {}", err));
                break;
            }
        }
    }
}

pub fn inference_get_messages(mut input: InferenceInput) {
    let sender = if input.jwt_token.is_empty() {
        match klave::context::get("sender") {
            Ok(s) => s,
            Err(_) => {
                klave::notifier::send_string("Failed to get sender from context");
                return;
            }
        }
    } else {
        input.jwt_token.clone()
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    let role = match input.role {
        Some(r) => r,
        None => {
            klave::llm::secret_llama_idl_v1::ConversationRole::All as i32
        }
    };

    match klave::llm::inference::get_messages(&input.context_name, role) {
        Ok(data) => {
            let _ = klave::notifier::send_json(&data);
        },
        Err(err) => {
            let _ = klave::notifier::send_string(&err.to_string());
        },
    }
}

pub fn inference_get_parameters(mut input: InferenceInput) {
    let sender = if input.jwt_token.is_empty() {
        match klave::context::get("sender") {
            Ok(s) => s,
            Err(_) => {
                klave::notifier::send_string("Failed to get sender from context");
                return;
            }
        }
    } else {
        input.jwt_token.clone()
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    match klave::llm::inference::get_parameters(&input.context_name) {
        Ok(data) => {
            let _ = klave::notifier::send_json(&data);
        },
        Err(err) => {
            let _ = klave::notifier::send_string(&err.to_string());
        },
    }
}

pub fn inference_get_cumulative_usage_metrics(mut input: InferenceInput) {
    let sender = if input.jwt_token.is_empty() {
        match klave::context::get("sender") {
            Ok(s) => s,
            Err(_) => {
                klave::notifier::send_string("Failed to get sender from context");
                return;
            }
        }
    } else {
        input.jwt_token.clone()
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    match klave::llm::inference::get_cumulative_usage_metrics(&input.context_name) {
        Ok(data) => {
            let _ = klave::notifier::send_json(&data);
        },
        Err(err) => {
            let _ = klave::notifier::send_string(&err.to_string());
        },
    }
}

pub fn inference_get_usage_metrics_history(mut input: InferenceInput) {
    let sender = if input.jwt_token.is_empty() {
        match klave::context::get("sender") {
            Ok(s) => s,
            Err(_) => {
                klave::notifier::send_string("Failed to get sender from context");
                return;
            }
        }
    } else {
        input.jwt_token.clone()
    };
    // Prepend the sender to the context name
    input.context_name = format!("{}-{}", sender, input.context_name);

    match klave::llm::inference::get_usage_metrics_history(&input.context_name) {
        Ok(data) => {
            let _ = klave::notifier::send_json(&data);
        },
        Err(err) => {
            let _ = klave::notifier::send_string(&err.to_string());
        },
    }
}