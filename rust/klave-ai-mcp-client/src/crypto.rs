use serde::{Deserialize, Serialize};

pub fn compute_sha256_hex_string(data: &[u8]) -> String {
    match klave::crypto::sha::digest("SHA-256", data) {
        Ok(hash) => {
            hash.iter()
                .map(|b| format!("{:02x}", b))
                .collect::<String>()
        }
        Err(_) => String::new(),
    }
}

pub fn compute_sha256_bytes(data: &[u8]) -> Vec<u8> {
    klave::crypto::sha::digest("SHA-256", data)
        .unwrap_or_else(|_| vec![0; 32])
}

pub fn encrypt_data(key_name: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let key = klave::crypto::aes::generate_key(key_name)
        .map_err(|e| format!("Key generation failed: {}", e))?;
    key.encrypt(data)
        .map_err(|e| format!("Encryption failed: {}", e))
}

pub fn decrypt_data(key_name: &str, encrypted_data: &[u8]) -> Result<Vec<u8>, String> {
    let key = klave::crypto::aes::get_key(key_name)
        .map_err(|e| format!("Key retrieval failed: {}", e))?;
    key.decrypt(encrypted_data)
        .map_err(|e| format!("Decryption failed: {}", e))
}

pub fn generate_encryption_key(key_name: &str) -> Result<(), String> {
    klave::crypto::aes::generate_key(key_name)
        .map(|_| ())
        .map_err(|e| format!("Key generation failed: {}", e))
}

pub fn sign_data(key_name: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let key = klave::crypto::ecc::get_key(key_name)
        .map_err(|e| format!("Key retrieval failed: {}", e))?;
    key.sign(data)
        .map_err(|e| format!("Signing failed: {}", e))
}

pub fn verify_signature(key_name: &str, data: &[u8], signature: &[u8]) -> Result<bool, String> {
    let key = klave::crypto::ecc::get_key(key_name)
        .map_err(|e| format!("Key retrieval failed: {}", e))?;
    match key.verify(data, signature) {
        Ok(result) => Ok(result.is_valid()),
        Err(e) => Err(format!("Verification failed: {}", e)),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecureConfig {
    pub encrypted_data: Vec<u8>,
    pub key_name: String,
    pub hash: String,
}

impl SecureConfig {
    pub fn new(data: &[u8], key_name: &str) -> Result<Self, String> {
        let encrypted_data = encrypt_data(key_name, data)?;
        let hash = compute_sha256_hex_string(data);
        
        Ok(Self {
            encrypted_data,
            key_name: key_name.to_string(),
            hash,
        })
    }

    pub fn decrypt(&self) -> Result<Vec<u8>, String> {
        let decrypted = decrypt_data(&self.key_name, &self.encrypted_data)?;
        
        // Verify hash
        let computed_hash = compute_sha256_hex_string(&decrypted);
        if computed_hash != self.hash {
            return Err("Data integrity check failed".to_string());
        }
        
        Ok(decrypted)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityResult {
    pub public_key: String,
    pub identity_id: String,
}

pub fn generate_identity() -> IdentityResult {
    let identity_id = crate::utils::generate_uuid();
    
    // For now, return a mock public key
    // In a real implementation, this would generate an actual key pair
    IdentityResult {
        public_key: format!("mcp_client_pubkey_{}", &identity_id[0..8]),
        identity_id,
    }
}
