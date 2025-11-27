use klave::crypto::subtle::CryptoKey;
use serde::{Deserialize, Serialize};
use crate::crypto::EncryptionResult;
use crate::database;
use crate::crypto;

pub(crate) const ENCRYPTED_CONTENT_TABLE: &str = "pgvec_encrypted_contents";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateInput {
    pub database_id: String,
    pub table_name: String,
    pub document_id: String,
    pub model_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteInput {
    pub database_id: String,
    pub table_name: String,
    pub document_id: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListInput {
    pub database_id: String,
    pub table_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedContentEntry {
    pub hash: String,
    pub encrypted_content: String,
    pub iv: String,
    pub ephemeral_public_key: String,
    pub model_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DBContentHash {
    pub hash: String,
}



#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DBEncryptedContents {
    db_client: database::Client,
    table_name: String,
}

impl DBEncryptedContents {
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
            Some(name) => name.to_string() + "_encrypted_contents",
            None => ENCRYPTED_CONTENT_TABLE.to_string(),
        };

        let create_table_query = format!(
            "CREATE TABLE IF NOT EXISTS {} (
                hash CHAR({}) PRIMARY KEY,
                model_name CHAR(64),
                encrypted_content TEXT,
                nonce CHAR({}),
                ephemeral_public_key CHAR({})
            );",
            table_name,
            crypto::SHA256_HEX_SIZE,
            crypto::AES_GCM_NONCE_HEX_SIZE, crypto::ECC256_PUBLIC_KEY_HEX_SIZE
        );
        db_client.execute(&create_table_query)?;

        Ok(Self {
            db_client: db_client,
            table_name: table_name.to_string(),
        })
    }

    pub fn add(&mut self,
        contents: &[u8],
        controller_public_key: Option<&CryptoKey>,
        recipient_private_key: Option<&CryptoKey>,
        model_name: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let entry = self.prepare(&contents, controller_public_key, recipient_private_key)?;

        let content_hash = match self.exists(&entry.hash, &model_name, &entry.ephemeral_public_key) {
            Ok(id) => id,
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to check if document exists: {}", e));
                return Err(e.into());
            }
        };
        if content_hash.is_empty() {
            return self.insert(&entry, model_name);            
        }
        Ok(content_hash)
    }

    pub fn exists(&self, content_hash: &str, model_name: &str, ephemeral_public_key: &str
    ) -> Result<String, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT hash
             FROM {} WHERE hash = '{}' AND model_name = '{}' AND ephemeral_public_key = '{}'",
            self.table_name, content_hash, model_name, ephemeral_public_key
        );
        let result = match self.db_client.query::<Vec<DBContentHash>>(&select_query) {
            Ok(docs) => if docs.resultset.is_empty() {
                String::new()
            } else {
                docs.resultset[0].hash.clone()
            },
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to execute select query: {}", e));
                return Err(e.into());
            }
        };        
        Ok(result)
    }

    pub fn delete(&mut self, content_hash: &str, model_name: &str, ephemeral_public_key: &str) -> Result<(), Box<dyn std::error::Error>> {
        let delete_query = format!(
            "DELETE
            FROM {} WHERE hash = '{}' AND model_name = '{}' AND ephemeral_public_key = '{}'",
            self.table_name, content_hash, model_name, ephemeral_public_key
        );
        self.db_client.execute(&delete_query)?;
        Ok(())
    }

    pub fn prepare(&self,
        contents: &[u8],
        controller_public_key: Option<&CryptoKey>,
        recipient_private_key: Option<&CryptoKey>,
    ) -> Result<EncryptedContentEntry, Box<dyn std::error::Error>> {
        let content_hash_hex = crypto::compute_sha256_hex_string(&contents);

        let mut encryption_result = EncryptionResult {
            ciphertext: contents.to_vec(),
            iv: Vec::new(),
            ephemeral_public_key: None,
        };
        if controller_public_key.is_some() && recipient_private_key.is_some() {
            let encryption_key = crypto::create_shared_encryption_key( recipient_private_key.unwrap(), controller_public_key.unwrap())?;
            encryption_result = crypto::encrypt_with_defaults(
                &encryption_key,
                &contents,
            )?;
        }
        else {

        }

        Ok(EncryptedContentEntry {
            hash: content_hash_hex,
            encrypted_content: String::from_utf8(encryption_result.ciphertext).unwrap(),
            iv: String::from_utf8(encryption_result.iv).unwrap(),
            ephemeral_public_key: match encryption_result.ephemeral_public_key {
                Some(key) => String::from_utf8(klave::crypto::subtle::export_key("spki", &key).unwrap()).unwrap(),
                None => String::new(),
            },
            model_name: String::new(), // Model name will be set during insertion
        })
    }

    pub fn insert(
        &mut self,
        entry: &EncryptedContentEntry,
        model_name: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {

        // Insert into encrypted_content_table
        let insert_query = format!(
            "INSERT INTO {} (hash, encrypted_content, nonce, ephemeral_public_key, model_name)
             VALUES ('{}', '{}', '{}', '{}', '{}') ON CONFLICT (hash) DO NOTHING",
            self.table_name, entry.hash, entry.encrypted_content, entry.iv, entry.ephemeral_public_key, model_name
        );
        let result = match self.db_client.execute(&insert_query) {
            Ok(_) => entry.hash.clone(),
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to execute insert query: {}", e));
                return Err(e.into());
            }
        };
        Ok(result)
    }

    pub fn get(&self, content_hash: &str, model_name: &str, ephemeral_public_key: &str) -> Result<EncryptedContentEntry, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT hash, encrypted_content, nonce, ephemeral_public_key, model_name
             FROM {} WHERE hash = '{}' AND model_name = '{}' AND ephemeral_public_key = '{}'",
            self.table_name, content_hash, model_name, ephemeral_public_key
        );
        let result = self.db_client.query::<Vec<EncryptedContentEntry>>(&select_query)?;

        if result.resultset.is_empty() {
            return Err("Encrypted content not found".into());
        }

        let entry = result.resultset[0].clone();
        Ok(entry)
    }

}