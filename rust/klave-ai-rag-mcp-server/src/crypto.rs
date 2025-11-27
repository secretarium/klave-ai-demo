use klave::crypto::subtle::{self, CryptoKey};

// AES-GCM constants
const AES_GCM_IV_SIZE: usize = 12;      // 12 bytes (96 bits) - optimal for AES-GCM
const AES_GCM_TAG_SIZE: u8 = 16;       // 16 bytes (128 bits) - maximum security
const AES_GCM_TAG_SIZE_BITS: u32 = 128; // Same as above but in bits
pub const AES_GCM_TAG_HEX_SIZE: usize = 32;  // 16 bytes * 2 hex chars per byte
pub const AES_GCM_NONCE_HEX_SIZE: usize = 24; // 12 bytes * 2 hex chars per byte

// SHA-256 constants
pub const SHA256_HEX_SIZE: usize = 64;  // 32 bytes * 2 hex chars per byte

// ECC-256 constants
pub const ECC256_PUBLIC_KEY_HEX_SIZE: usize = 128; // 64 bytes * 2 hex chars per byte


#[derive(Debug, Clone)]
pub struct EncryptionResult {
    pub ciphertext: Vec<u8>,
    pub iv: Vec<u8>,
    pub ephemeral_public_key: Option<CryptoKey>,
}

pub fn generate_crypto_key() -> Result<CryptoKey, Box<dyn std::error::Error>> {
    let ec_params = subtle::EcKeyGenParams { named_curve: "P-256".to_string() };
    let gen_algorithm = subtle::KeyGenAlgorithm::Ecc(ec_params);

    let private_key = match subtle::generate_key(&gen_algorithm, false, &["sign", "derive_key"]) {
        Ok(result) => result,
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return Err(err.into());
        }
    };
    Ok(private_key)
}

pub fn create_shared_encryption_key(
    private_key: &CryptoKey,
    public_key: &CryptoKey,
) -> Result<CryptoKey, Box<dyn std::error::Error>> {
    let derivation_params = subtle::EcdhDerivParams { public: public_key.clone().name() };
    let derivation_algorithm = subtle::KeyDerivationAlgorithm::Ecdh(derivation_params);
    let derived_key_algorithm = subtle::DerivedKeyAlgorithm::Aes(subtle::AesKeyGenParams { length: 256 });

    let shared_key = match subtle::derive_key(&derivation_algorithm, &private_key, &derived_key_algorithm, true, &["derive_key"]) {
        Ok(result) => result,
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return Err(err.into());
        }
    };

    let salt = klave::crypto::random::get_random_bytes(32).unwrap();
    let info = b"klave-ai-rag-mcp-server-v1.0-content".to_vec();

    let hkdf_key = match subtle::derive_key(
        &subtle::KeyDerivationAlgorithm::Hkdf(subtle::HkdfDerivParams {
            hash: "SHA-256".to_string(),
            salt: salt,
            info: info
        }),
        &shared_key,
        &subtle::DerivedKeyAlgorithm::Aes(subtle::AesKeyGenParams { length: 256 }),
        true,
        &["encrypt", "decrypt"])
    {
        Ok(result) => result,
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return Err(err.into());
        }
    };

    Ok(hkdf_key)

}

/// Generate a random IV for AES-GCM (12 bytes)
fn generate_iv() -> Vec<u8> {
    klave::crypto::random::get_random_bytes(AES_GCM_IV_SIZE as i32).unwrap()
}

/// Generate default additional data (can be customized)
fn default_additional_data(context: Option<&str>) -> Vec<u8> {
    match context {
        Some(ctx) => format!("klave-rag-{}", ctx).into_bytes(),
        None => b"klave-rag-content".to_vec(),
    }
}

/// Encrypt with default parameters (recommended)
pub fn encrypt_with_defaults(
    encryption_key: &CryptoKey,
    plaintext: &[u8]
) -> Result<EncryptionResult, Box<dyn std::error::Error>> {
    let iv = generate_iv();
    let additional_data = default_additional_data(None);

    encrypt_with_params(encryption_key, plaintext, &iv, &additional_data, AES_GCM_TAG_SIZE)
}

/// Encrypt with custom context for additional data
pub fn encrypt_with_context(
    encryption_key: &CryptoKey,
    plaintext: &[u8],
    context: &str
) -> Result<EncryptionResult, Box<dyn std::error::Error>> {
    let iv = generate_iv();
    let additional_data = default_additional_data(Some(context));

    encrypt_with_params(encryption_key, plaintext, &iv, &additional_data, AES_GCM_TAG_SIZE)
}

/// Encrypt with all parameters specified
pub fn encrypt_with_params(
    encryption_key: &CryptoKey,
    plaintext: &[u8],
    iv: &[u8],
    additional_data: &[u8],
    tag_length: u8,
) -> Result<EncryptionResult, Box<dyn std::error::Error>> {
    let aes_params = subtle::AesGcmParams {
        iv: iv.to_vec(),
        additional_data: additional_data.to_vec(),
        tag_length: tag_length as u32,
    };

    let crypt_algorithm = subtle::EncryptAlgorithm::AesGcm(aes_params);
    let encrypted_data = match subtle::encrypt(&crypt_algorithm, encryption_key, &plaintext) {
        Ok(result) => result,
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return Err(err.into());
        }
    };

    Ok(EncryptionResult {
        ciphertext: encrypted_data,
        iv: iv.to_vec(),
        ephemeral_public_key: Some(encryption_key.clone()),
    })
}

pub fn decrypt(
    encryption_key: &CryptoKey,
    ciphertext: &[u8],
    iv: &[u8]
) -> Result<String, Box<dyn std::error::Error>> {
    // Combine ciphertext and tag for AES-GCM
    let encrypted_data = ciphertext.to_vec();
    let additional_data = default_additional_data(None);

    let aes_params = subtle::AesGcmParams {
        iv: iv.to_vec(),
        additional_data: additional_data,
        tag_length: AES_GCM_TAG_SIZE_BITS,
    };

    let crypt_algorithm = subtle::EncryptAlgorithm::AesGcm(aes_params);
    let decrypted_data = match subtle::decrypt(&crypt_algorithm, encryption_key, &encrypted_data) {
        Ok(result) => result,
        Err(err) => {
            klave::notifier::send_string(&err.to_string());
            return Err(err.into());
        }
    };

    Ok(String::from_utf8(decrypted_data)?)
}

pub fn compute_sha256_hex_string(data: &[u8]) -> String {
    // Using Klave's crypto utilities
    match klave::crypto::sha::digest("SHA2-256", data) {
        Ok(hash) => hex::encode(hash),
        Err(e) => {
            klave::notifier::send_string(&format!("SHA2-256 computation failed: {}", e));
            String::new()
        }
    }
}

