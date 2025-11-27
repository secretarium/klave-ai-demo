use serde::{Deserialize, Serialize};
use crate::{crypto, database};

pub(crate) const DOCUMENT_TABLE: &str = "pgvec_doc";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteInput {
    pub database_id: String,
    pub document_id: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListInput {
    pub database_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DBDocument {
    pub document_id: String,
    pub date: String,
    pub version: String,
    pub content_type: String,
    pub url: String,
    pub length: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DBDocumentId {
    pub document_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DBDocuments {
    db_client: database::Client,
    table_name: String,
}

impl DBDocuments {
    pub fn load(database_id: &str, rag_table_name: Option<&str>) -> Result<Self, Box<dyn std::error::Error>> {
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

        let table_name = match rag_table_name {
            Some(name) => name.to_string() + "_documents",
            None => DOCUMENT_TABLE.to_string(),
        };

        let create_table_query = format!(
            "CREATE TABLE IF NOT EXISTS {} (
                document_id CHAR(64) PRIMARY KEY,
                date DATE,
                version VARCHAR(255),
                content_type VARCHAR(255),
                url TEXT,
                length INTEGER
            );",
            table_name
        );
        db_client.execute(&create_table_query)?;

        Ok(Self {
            db_client: db_client,
            table_name: table_name,
        })
    }

    pub fn list(&self) -> Result<Vec<DBDocument>, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT document_id, date, version, content_type, url, length
             FROM {}",
            self.table_name
        );
        let result = match self.db_client.query::<Vec<DBDocument>>(&select_query) {
            Ok(docs) => docs.resultset,
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to execute select query: {}", e));
                return Err(e.into());
            }
        };
        Ok(result)
    }

    pub fn add(&mut self, date: &str, version: &str, content_type: &str, url: &str, length: i32) -> Result<String, Box<dyn std::error::Error>> {
        let document_id = match self.exists(&date, &version, &content_type, &url, length) {
            Ok(id) => id,
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to check if document exists: {}", e));
                return Err(e.into());
            }
        };
        if document_id.is_empty() {
            return self.insert(date, version, content_type, url, length);
        } else {
            Ok(document_id)
        }
    }

    pub fn exists(&self, date: &str, version: &str, content_type: &str, url: &str, length: i32) -> Result<String, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT document_id FROM {} WHERE date = TO_DATE('{}', 'YYYY-MM-DD') AND version = '{}' AND content_type = '{}' AND url = '{}' AND length = {};",
            self.table_name, date, version, content_type, url, length
        );
        let result = match self.db_client.query::<Vec<DBDocumentId>>(&select_query) {
            Ok(docs) => if docs.resultset.is_empty() {
                String::new()
            } else {
                docs.resultset[0].document_id.clone()
            },
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to execute select query: {}", e));
                return Err(e.into());
            }
        };        
        Ok(result)
    }

    pub fn delete(&mut self, document_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        let delete_query = format!("DELETE FROM {} WHERE document_id = '{}'", DOCUMENT_TABLE, document_id);
        self.db_client.execute(&delete_query)?;
        Ok(())
    }

    pub fn insert(
        &mut self,
        date: &str,
        version: &str,
        content_type: &str,
        url: &str,
        length: i32,
    ) -> Result<String, Box<dyn std::error::Error>> {

        let unique_string_for_hash = format!("{}{}{}{}{}", url, date, version, content_type, length);
        let hash_input = unique_string_for_hash.as_bytes();
        let document_id_hash_hex = crypto::compute_sha256_hex_string(hash_input);

        let insert_query = format!(
            "INSERT INTO {} (document_id, date, version, content_type, url, length)
             VALUES ('{}', '{}', '{}', '{}', '{}', {})",
            self.table_name, document_id_hash_hex, date, version, content_type, url, length
        );
        let _result = self.db_client.execute(&insert_query);
        Ok(document_id_hash_hex)
    }

    pub fn get(&self, document_id: &str) -> Result<DBDocument, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT document_id, date, version, content_type, url, length
             FROM {} WHERE document_id = '{}'",
            self.table_name, document_id
        );
        let result = self.db_client.query::<Vec<DBDocument>>(&select_query)?;

        if result.resultset.is_empty() {
            return Err("Document not found".into());
        }
        if result.resultset.len() > 1 {
            return Err("More than 1 doc".into());
        }

        Ok(result.resultset[0].clone())
    }

}