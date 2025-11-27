use klave::{self, crypto::subtle::CryptoKey};
use serde::{Deserialize, Serialize};

use crate::crypto;

const KEYS_TABLE: &str = "JL_KeysTable";

/// An Keys is associated with a list of keys and holds keys.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerKeys {
    pub klave_server_private_key: Option<CryptoKey>,
    pub storage_server_private_key: Option<CryptoKey>,
}

impl LedgerKeys {
    pub fn new() -> Self {
        Self {
            klave_server_private_key: None,
            storage_server_private_key: None,
        }
    }

    /// Load the keys from the ledger.
    /// Returns the keys if loaded successfully, creates new keys otherwise.
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let keys_table = klave::ledger::get_table(KEYS_TABLE).get("ALL")?;

        if keys_table.is_empty() {
            // success("New Keys Table created successfully");
            return Ok(Self::new());
        }

        match serde_json::from_slice::<LedgerKeys>(&keys_table) {
            Ok(keys) => {
                klave::notifier::send_string(&format!("Keys loaded successfully: {}", String::from_utf8(keys_table)?));
                Ok(keys)
            }
            Err(_) => {
                klave::notifier::send_string("Failed to parse keys from ledger");
                Ok(Self::new())
            }
        }
    }

    /// Save the keys to the ledger.
    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let serialized = serde_json::to_string(self)?;

        klave::ledger::get_table(KEYS_TABLE).set("ALL", serialized.as_bytes())?;
        Ok(())
    }

    /// Generate a private key for the Klave server.
    pub fn generate_klave_server_private_key(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.klave_server_private_key = match crypto::generate_crypto_key() {
            Ok(key) => Some(key),
            Err(e) => {
                klave::notifier::send_string("KlaveServer private key could not be created.");
                return Err(e.into());
            }
        };
        self.save()?;
        Ok(())
    }

    /// Generate a private key for the storage server.
    pub fn generate_storage_server_private_key(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.storage_server_private_key = match crypto::generate_crypto_key() {
            Ok(key) => Some(key),
            Err(e) => {
                klave::notifier::send_string("KlaveServer private key could not be created.");
                return Err(e.into());
            }
        };
        self.save()?;
        Ok(())
    }

    /// Remove both keys from the instance.
    pub fn clear_keys(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.klave_server_private_key = None;
        self.storage_server_private_key = None;
        // Note: It is not possible to override the previously imported key
        klave::notifier::send_string("Both klaveServer and storageServer keys now removed successfully");
        Ok(())
    }
}