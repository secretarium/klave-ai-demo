use serde::{Deserialize, Serialize};

pub(crate) const RAG_TABLE: &str = "JL_RagTable";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateInput {
    #[serde(alias = "token_id")] // Accept both jwt_token and token_id for backward compatibility
    pub jwt_token: String,
    pub database_id: String,
    pub model_name: String,
    pub rag_name: String,
    pub tool_name: String,    
    pub chunk_length: i32,
    pub description: Option<String>,
    pub is_global: Option<bool>, // Flag to create global RAG (accessible by all users)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
    pub rag_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerRags {
    rags: Vec<String>,
}

impl LedgerRags {
    pub fn new() -> Self {
        Self {
            rags: Vec::new(),
        }
    }

    pub fn load() -> Result<LedgerRags, Box<dyn std::error::Error>> {
        match klave::ledger::get_table(RAG_TABLE).get("ALL") {
            Ok(v) => {
                let wallet: LedgerRags = match serde_json::from_slice(&v) {
                    Ok(w) => w,
                    Err(e) => {
                        klave::notifier::send_string(&format!("ERROR: failed to parse rag list: {}", e));
                        return Err(e.into());
                    }
                };
                Ok(wallet)
            },
            Err(e) => {
                Err(e.into())
            }
        }
    }

    fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let serialized_clients = match serde_json::to_string(&self) {
            Ok(s) => s,
            Err(e) => {
                klave::notifier::send_string(&format!("ERROR: failed to serialize Rags: {}", e));
                return Err(e.into());
            }
        };
        klave::ledger::get_table(RAG_TABLE).set(&"ALL", &serialized_clients.as_bytes())
    }

    pub fn add(&mut self, database_id: &str, table_name: &str, model_name: &str, chunk_length: i32, rag_name: &str, tool_name: &str, description: Option<&str>, owner_id: Option<&str>, is_global: bool) -> Result<String, Box<dyn std::error::Error>> {
        // Check if RAG already exists using tool_name for uniqueness
        let rag_id = self.exists_by_tool_name(tool_name).to_string();
        if rag_id.is_empty() {
            let rag = LedgerRag::new(
                database_id,
                table_name,
                model_name,
                chunk_length,
                rag_name,
                tool_name,
                description,
                owner_id,
                is_global
            );
            rag.save()?;
            self.rags.push(rag.rag_id.clone());
            self.save()?;
            Ok(rag.rag_id)
        } else {
            Ok(rag_id)
        }
    }

    pub fn exists(&self, database_id: &str, table_name: &str, model_name: &str) -> String {
        for rag_id in self.rags.iter() {
            if let Ok(rag) = LedgerRag::load(rag_id) {
                if rag.database_id == database_id && rag.table_name == table_name && rag.model_name == model_name {
                    return rag_id.to_string();
                }
            }
        }
        String::new()
    }

    pub fn exists_by_name(&self, rag_name: &str) -> String {
        for rag_id in self.rags.iter() {
            if let Ok(rag) = LedgerRag::load(rag_id) {
                if rag.rag_name == rag_name {
                    return rag_id.to_string();
                }
            }
        }
        String::new()
    }

    pub fn exists_by_tool_name(&self, tool_name: &str) -> String {
        for rag_id in self.rags.iter() {
            if let Ok(rag) = LedgerRag::load(rag_id) {
                if rag.tool_name == tool_name {
                    return rag_id.to_string();
                }
            }
        }
        String::new()
    }

    pub fn delete(&mut self, rag_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(pos) = self.rags.iter().position(|x| x == rag_id) {
            self.rags.remove(pos);
            klave::ledger::get_table(RAG_TABLE).remove(rag_id)?;
            self.save()?;
            Ok(())
        } else {
            Err("Rag ID not found".into())
        }
    }

    pub fn list(&self) -> Result<Vec<LedgerRag>, Box<dyn std::error::Error>> {
        let mut rags = Vec::new();
        for rag_id in &self.rags {
            match LedgerRag::load(rag_id) {
                Ok(rag) => rags.push(rag),
                Err(e) => {
                    klave::notifier::send_string(&format!("Failed to load Rag {}: {}", rag_id, e));
                }
            }
        }
        Ok(rags)
    }

    pub fn list_for_user(&self, user_id: &str) -> Result<Vec<LedgerRag>, Box<dyn std::error::Error>> {
        let mut rags = Vec::new();
        for rag_id in &self.rags {
            match LedgerRag::load(rag_id) {
                Ok(rag) => {
                    // Include RAG if it's global or owned by the user
                    if rag.is_global || rag.owner_id.as_ref() == Some(&user_id.to_string()) {
                        rags.push(rag);
                    }
                },
                Err(e) => {
                    klave::notifier::send_string(&format!("Failed to load Rag {}: {}", rag_id, e));
                }
            }
        }
        Ok(rags)
    }

    pub fn can_user_access(&self, rag_id: &str, user_id: &str) -> Result<bool, Box<dyn std::error::Error>> {
        match LedgerRag::load(rag_id) {
            Ok(rag) => {
                // User can access if RAG is global or they own it
                Ok(rag.is_global || rag.owner_id.as_ref() == Some(&user_id.to_string()))
            },
            Err(e) => Err(e)
        }
    }

    pub fn can_user_delete(&self, rag_id: &str, user_id: &str) -> Result<bool, Box<dyn std::error::Error>> {
        match LedgerRag::load(rag_id) {
            Ok(rag) => {
                // User can delete only if they own it (not just access)
                Ok(rag.owner_id.as_ref() == Some(&user_id.to_string()))
            },
            Err(e) => Err(e)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerRag {
    pub rag_id: String,
    pub database_id: String,
    pub table_name: String,
    pub model_name: String,
    pub chunk_length: i32,
    pub rag_name: String,
    pub tool_name: String,
    pub description: Option<String>,
    pub owner_id: Option<String>, // User ID who owns this RAG (None for global RAGs)
    pub is_global: bool, // Whether this RAG is accessible by all users
}

impl LedgerRag {
    pub fn new(
        database_id: &str,
        table_name: &str,
        model_name: &str,
        chunk_length: i32,
        rag_name: &str,
        tool_name: &str,
        description: Option<&str>,
        owner_id: Option<&str>,
        is_global: bool,
    ) -> Self {
        let rag_id = match klave::crypto::random::get_random_bytes(64).map(|x| hex::encode(x)) {
            Ok(id) => id,
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to generate RAG ID: {}", e));
                String::new()
            }
        };
        Self {
            rag_id: rag_id,
            database_id: database_id.to_string(),
            table_name: table_name.to_string(),
            model_name: model_name.to_string(),
            chunk_length: chunk_length,
            rag_name: rag_name.to_string(),
            tool_name: tool_name.to_string(),
            description: description.map(|s| s.to_string()),
            owner_id: owner_id.map(|s| s.to_string()),
            is_global: is_global,
        }
    }

    pub fn load(rag_id: &str) -> Result<Self, Box<dyn std::error::Error>> {
        match klave::ledger::get_table(RAG_TABLE).get(&rag_id) {
            Ok(v) => {
                let rag: LedgerRag = match serde_json::from_slice(&v) {
                    Ok(r) => r,
                    Err(e) => {
                        klave::notifier::send_string(&format!("ERROR: failed to deserialize Ledger Rag: {}", e));
                        return Err(e.into());
                    }
                };
                Ok(rag)
            },
            Err(e) => Err(e.into())
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Serialize the Client instance to JSON
        let serialized = serde_json::to_string(self)?;

        // Store the serialized data in the ledger
        klave::ledger::get_table(RAG_TABLE).set(&self.rag_id, serialized.as_bytes())?;

        Ok(())
    }
}
