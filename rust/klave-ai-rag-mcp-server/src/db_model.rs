use serde::{Deserialize, Serialize};
use crate::{crypto, database};

pub(crate) const MODEL_TABLE: &str = "JL_ModelTable";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateInput {
    pub database_id: String,
    pub table_name: String,
    pub model_name: String,
    pub model_type: String,
    pub embedding_size: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteInput {
    pub database_id: String,
    pub table_name: String,
    pub model_id: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListInput {
    pub database_id: String,
    pub table_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DBModel {
    pub model_id: String,
    pub model_name: String,
    pub model_type: String,
    pub embedding_size: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DBModelId {
    pub model_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DBModels {
    db_client: database::Client,
}

impl DBModels {
    pub fn load(database_id: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut db_client = match database::Client::load(database_id.to_string()) {
            Ok(client) => client,
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to load database client: {}", e));
                return Err(e.into());
            }
        };
        if db_client.get_handle().is_empty() {
            match db_client.connect() {
                Ok(_) => (),
                Err(e) => {
                    klave::notifier::send_string(&format!("Failed to connect to the database: {}", e));
                    return Err(e.into());
                }
            };
        }

        let create_table_query = format!(
            "CREATE TABLE IF NOT EXISTS {} (
                model_id CHAR(64) PRIMARY KEY,
                model_name VARCHAR(255),
                model_type VARCHAR(255),
                embedding_size INTEGER
            );",
            MODEL_TABLE
        );
        db_client.execute(&create_table_query)?;

        Ok(Self {
            db_client: db_client,
        })
    }

    pub fn list(&self) -> Result<Vec<DBModel>, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT model_id, model_name, model_type, embedding_size
             FROM {}",
            MODEL_TABLE
        );
        let result = match self.db_client.query::<Vec<DBModel>>(&select_query) {
            Ok(models) => models.resultset,
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to list models: {}", e));
                return Err(e.into());
            }
        };
        Ok(result)
    }

    pub fn get_embedding_size(&self) -> Result<Vec<DBModel>, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT model_id, model_name, model_type, embedding_size
             FROM {}",
            MODEL_TABLE
        );
        let result = match self.db_client.query::<Vec<DBModel>>(&select_query)
        {
            Ok(models) => models.resultset,
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to get embedding size: {}", e));
                return Err(e.into());
            }
        };
        Ok(result)
    }

    pub fn add(&mut self, model_name: &str, model_type: &str, embbeding_size: i32) -> Result<String, Box<dyn std::error::Error>> {
        let document_id = match self.exists(&model_name, &model_type, embbeding_size) {
            Ok(id) => id,
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to check if document exists: {}", e));
                return Err(e.into());
            }
        };
        if document_id.is_empty() {
            return self.insert(model_name, model_type, embbeding_size);
        } else {
            Ok(document_id)
        }
    }

    pub fn exists(&self, model_name: &str, model_type: &str, embbeding_size: i32) -> Result<String, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT model_id FROM {} WHERE model_name = {} AND model_type = {} AND embbeding_size = {}",
            MODEL_TABLE, model_name, model_type, embbeding_size
        );
        let result = match self.db_client.query::<Vec<DBModelId>>(&select_query) {
            Ok(ids) => {
                if ids.resultset.is_empty() {
                    "".to_string()
                } else {
                    ids.resultset[0].model_id.clone()
                }
            },
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to execute select query: {}", e));
                return Err(e.into());
            }
        };
        Ok(result)
    }

    pub fn delete(&mut self, model_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        let delete_query = format!("DELETE FROM {} WHERE model_id = {}", MODEL_TABLE, model_id);
        self.db_client.execute(&delete_query)?;
        Ok(())
    }

    pub fn insert(&mut self, model_name: &str, model_type: &str, embedding_size: i32) -> Result<String, Box<dyn std::error::Error>> {

        let unique_string_for_hash = format!("{}{}{}", model_name, model_type, embedding_size);
        let hash_input = unique_string_for_hash.as_bytes();
        let model_id_hash_hex = crypto::compute_sha256_hex_string(hash_input);

        let insert_query = format!(
            "INSERT INTO {} (model_id, model_name, model_type, embedding_size)
             VALUES ({}, {}, {}, {})",
            MODEL_TABLE, model_id_hash_hex, model_name, model_type, embedding_size
        );
        let _result = self.db_client.execute(&insert_query);
        Ok(model_id_hash_hex)
    }

    pub fn get_model(&self, model_id: &str) -> Result<DBModel, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT model_id, model_name, model_type, embedding_size
             FROM {} WHERE model_id = {}",
            MODEL_TABLE, model_id
        );
        let result = self.db_client.query::<Vec<DBModel>>(&select_query)?;

        if result.resultset.is_empty() {
            return Err("Model not found".into());
        }
        Ok(result.resultset[0].clone())
    }
}