use serde::{Deserialize, Serialize};
use base64::{engine::general_purpose::{URL_SAFE_NO_PAD, STANDARD}, Engine as _};

/// JWT Claims structure containing the expected fields
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: String,      // Subject (user identifier)
    pub aud: String,      // Audience
    #[serde(flatten)]
    pub expiration: ExpirationField,  // Handle both ept (string) and exp (number)
    pub iat: i64,         // Issued at
}

/// Handle both ept (string) and exp (number) fields for expiration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExpirationField {
    EptString { ept: String },        // Our custom string field
    ExpNumber { exp: i64 },           // Standard JWT numeric exp field
}

/// Extract the user ID from JWT token's 'sub' claim
/// 
/// JWT tokens have the format: header.payload.signature
/// We only need to decode the payload to extract the 'sub' claim
pub fn extract_user_id_from_jwt(jwt_token: &str) -> Result<String, String> {
    // Split JWT into parts (header, payload, signature)
    let parts: Vec<&str> = jwt_token.split('.').collect();
    if parts.len() != 3 {
        return Err("Invalid JWT format: expected 3 parts separated by dots".to_string());
    }

    // Decode the payload (second part)
    let payload_b64 = parts[1];
    
    // Add padding if needed for base64 decoding
    let padded_payload = add_base64_padding(payload_b64);
    
    // Decode base64 payload - try URL_SAFE_NO_PAD first, then standard base64
    let payload_bytes = URL_SAFE_NO_PAD.decode(&padded_payload)
        .or_else(|_| base64::engine::general_purpose::STANDARD.decode(&padded_payload))
        .map_err(|e| format!("Failed to decode JWT payload: {}", e))?;

    // Parse JSON payload
    let payload_str = String::from_utf8(payload_bytes)
        .map_err(|e| format!("Invalid UTF-8 in JWT payload: {}", e))?;

    let claims: JwtClaims = serde_json::from_str(&payload_str)
        .map_err(|e| format!("Failed to parse JWT claims: {}", e))?;

    Ok(claims.sub)
}

/// Check if a token looks like a JWT (has the format header.payload.signature)
pub fn is_jwt_token(token: &str) -> bool {
    token.split('.').count() == 3
}

/// Extract user ID from either JWT token or fallback to using the token as-is
/// This provides backward compatibility
pub fn extract_user_id(token: &str) -> Result<String, String> {
    if is_jwt_token(token) {
        extract_user_id_from_jwt(token)
    } else {
        // Fallback: use token as-is for backward compatibility
        Ok(token.to_string())
    }
}

/// Add padding to base64 string if needed
fn add_base64_padding(base64_str: &str) -> String {
    // Remove existing padding first, then add the correct amount
    let mut padded = base64_str.trim_end_matches('=').to_string();
    while padded.len() % 4 != 0 {
        padded.push('=');
    }
    padded
}

/// Validate that JWT is not expired (basic validation)
pub fn validate_jwt_not_expired(jwt_token: &str) -> Result<bool, String> {
    if !is_jwt_token(jwt_token) {
        return Ok(true); // Not a JWT, skip validation
    }

    let parts: Vec<&str> = jwt_token.split('.').collect();
    let payload_b64 = parts[1];
    let padded_payload = add_base64_padding(payload_b64);
    
    let payload_bytes = URL_SAFE_NO_PAD.decode(&padded_payload)
        .or_else(|_| STANDARD.decode(&padded_payload))
        .map_err(|e| format!("Failed to decode JWT payload: {}", e))?;

    let payload_str = String::from_utf8(payload_bytes)
        .map_err(|e| format!("Invalid UTF-8 in JWT payload: {}", e))?;

    let claims: JwtClaims = serde_json::from_str(&payload_str)
        .map_err(|e| format!("Failed to parse JWT claims: {}", e))?;

    // Check if token is expired (try to parse expiration field as timestamp, skip validation if not numeric)
    let current_time = crate::utils::current_timestamp_secs() as i64;
    
    match &claims.expiration {
        ExpirationField::EptString { ept } => {
            if let Ok(exp_time) = ept.parse::<i64>() {
                Ok(exp_time > current_time)
            } else {
                // If ept is not a valid timestamp, skip expiration validation
                Ok(true)
            }
        }
        ExpirationField::ExpNumber { exp } => {
            Ok(*exp > current_time)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_user_id_from_jwt() {
        // Create a test JWT with proper base64 encoding
        // Header: {"alg":"HS256","typ":"JWT"}
        let header = r#"{"alg":"HS256","typ":"JWT"}"#;
        let header_b64 = URL_SAFE_NO_PAD.encode(header.as_bytes());
        
        // Payload: {"sub":"auth0|123456","aud":"http://my-domain.auth0.com","ept":"1234567890","iat":1234567890}
        let payload = r#"{"sub":"auth0|123456","aud":"http://my-domain.auth0.com","ept":"1234567890","iat":1234567890}"#;
        let payload_b64 = URL_SAFE_NO_PAD.encode(payload.as_bytes());
        
        let test_jwt = format!("{}.{}.signature", header_b64, payload_b64);
        
        let user_id = extract_user_id_from_jwt(&test_jwt).unwrap();
        assert_eq!(user_id, "auth0|123456");
    }

    #[test]
    fn test_real_jwt_format() {
        // Test with actual format from the user's description
        // Create a JWT manually with the expected payload structure
        let header = r#"{"alg":"HS256","typ":"JWT"}"#;
        let header_b64 = URL_SAFE_NO_PAD.encode(header.as_bytes());
        
        // Payload: {"sub":"auth0|123456","aud":"http://my-domain.auth0.com","ept":"asdadad","iat":1311280970}
        let payload = r#"{"sub":"auth0|123456","aud":"http://my-domain.auth0.com","ept":"asdadad","iat":1311280970}"#;
        let payload_b64 = URL_SAFE_NO_PAD.encode(payload.as_bytes());
        
        // Create a test JWT (header.payload.signature)
        let test_jwt = format!("{}.{}.fake_signature", header_b64, payload_b64);
        
        let user_id = extract_user_id_from_jwt(&test_jwt).unwrap();
        assert_eq!(user_id, "auth0|123456");
    }

    #[test]
    fn test_is_jwt_token() {
        assert!(is_jwt_token("header.payload.signature"));
        assert!(!is_jwt_token("not-a-jwt"));
        assert!(!is_jwt_token("header.payload"));
    }

    #[test]
    fn test_extract_user_id_fallback() {
        // JWT token should extract sub
        let header = r#"{"alg":"HS256","typ":"JWT"}"#;
        let header_b64 = URL_SAFE_NO_PAD.encode(header.as_bytes());
        let payload = r#"{"sub":"auth0|123456","aud":"http://my-domain.auth0.com","ept":"asdadad","iat":1311280970}"#;
        let payload_b64 = URL_SAFE_NO_PAD.encode(payload.as_bytes());
        let jwt = format!("{}.{}.signature", header_b64, payload_b64);
        
        assert_eq!(extract_user_id(&jwt).unwrap(), "auth0|123456");

        // Non-JWT should return as-is
        let simple_token = "simple-token-123";
        assert_eq!(extract_user_id(simple_token).unwrap(), "simple-token-123");
    }

    #[test]
    fn test_real_life_jwt() {
        // Test with the real JWT provided by the user
        let real_jwt = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJhdXRoMHwxMjM0NTYiLCJhdWQiOiJodHRwOi8vbXktZG9tYWluLmF1dGgwLmNvbSIsImVwdCI6ImtsYXZlIiwiaWF0IjoxMzExMjgwOTcwfQ==.signature";
        
        let user_id = extract_user_id_from_jwt(real_jwt).unwrap();
        assert_eq!(user_id, "auth0|123456");
    }

    #[test]
    fn test_real_damian_jwt() {
        // Test with the real JWT provided by the user
        let real_jwt = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJraWR3XzBfODBjZmFkZWNjZTQ2Y2IzYWVjNTViNjczZmRiOTU0ZjYzMGYxYjk2MjcyZmNhM2UxODMxOTgzYTVkNzMyZWU3MCIsImF1ZCI6Imh0dHBzOi8va2xhdmUuaWQiLCJlcHQiOiJwcnZfMDVjZmQ2YjQ4YzhiNThhNTQ4MzZjMjczMmFhYzFkMmEwZGFkMTVhZjIyODFkYTExZTIxZDlkYzM1NjlmMjRmYSIsImlhdCI6MTc2MTAzODA0OH0.lk2EPNDKPpKJGbp98rXL6FS6GPXOl5dB08r-LBLFg1A";
        let user_id = extract_user_id_from_jwt(real_jwt).unwrap();
        assert_eq!(user_id, "kidw_0_80cfadecce46cb3aec55b673fdb954f630f1b96272fca3e1831983a5d732ee70");
    }
}