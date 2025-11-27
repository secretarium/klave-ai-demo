// No imports needed for timestamp constants

// Counter for generating unique IDs in tests
#[cfg(test)]
static TEST_UUID_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(test)]
static TEST_REQUEST_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1000);

/// Convert nanoseconds to seconds
pub fn nanos_to_secs(nanos: u64) -> u64 {
    nanos / 1_000_000_000
}

/// Get the raw trusted time as nanoseconds (from string)
fn get_trusted_time_nanos() -> u64 {
    if cfg!(test) {
        // In test mode, use the exact value provided
        1759756441268849365_u64
    } else {
        // Use Klave's trusted time from context in production
        match klave::context::get("trusted_time") {
            Ok(time_str) => {
                // Parse the exact timestamp string
                if let Ok(timestamp) = time_str.parse::<u64>() {
                    timestamp
                } else {
                    // Fallback to a reasonable default (in nanos)
                    1640995200_u64 * 1_000_000_000
                }
            },
            Err(_) => {
                // Fallback to a reasonable default if context is not available (in nanos)
                1640995200_u64 * 1_000_000_000
            }
        }
    }
}

pub fn generate_uuid() -> String {
    // Generate UUID using trusted time and random bytes
    let timestamp = current_timestamp_secs();
    
    // Try to get random bytes, fall back to pseudo-random in tests
    let random_bytes = if cfg!(test) {
        // In test mode, use a deterministic but unique pseudo-random approach
        let trusted_nanos = get_trusted_time_nanos();
        #[cfg(test)]
        let counter = TEST_UUID_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        #[cfg(not(test))]
        let counter = 0; // This won't be reached but needed for compilation
        
        let mut bytes = vec![0u8; 12];
        for (i, byte) in bytes.iter_mut().enumerate() {
            *byte = ((trusted_nanos.wrapping_mul((i + 1) as u64).wrapping_add(counter)) % 256) as u8;
        }
        bytes
    } else {
        klave::crypto::random::get_random_bytes(12)
            .unwrap_or_else(|_| vec![0; 12])
    };
    
    // Convert timestamp to bytes for first 4 bytes of UUID
    let time_bytes = timestamp.to_be_bytes();
    
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        time_bytes[4], time_bytes[5], time_bytes[6], time_bytes[7], // Use last 4 bytes of timestamp
        random_bytes[0], random_bytes[1],
        random_bytes[2], random_bytes[3],
        random_bytes[4], random_bytes[5],
        random_bytes[6], random_bytes[7], random_bytes[8], random_bytes[9], random_bytes[10], random_bytes[11]
    )
}

pub fn generate_request_id() -> u64 {
    // Try to get random bytes, fall back to pseudo-random in tests
    let random_bytes = if cfg!(test) {
        // In test mode, use a deterministic pseudo-random approach based on trusted time
        let trusted_nanos = get_trusted_time_nanos();
        #[cfg(test)]
        let counter = TEST_REQUEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        #[cfg(not(test))]
        let counter = 1000; // This won't be reached but needed for compilation
        
        let mut bytes = vec![0u8; 8];
        for (i, byte) in bytes.iter_mut().enumerate() {
            *byte = ((trusted_nanos.wrapping_mul((i + 3) as u64).wrapping_add(counter)) % 256) as u8;
        }
        bytes
    } else {
        klave::crypto::random::get_random_bytes(8)
            .unwrap_or_else(|_| vec![0; 8])
    };
    
    u64::from_be_bytes([
        random_bytes[0], random_bytes[1], random_bytes[2], random_bytes[3],
        random_bytes[4], random_bytes[5], random_bytes[6], random_bytes[7],
    ])
}

pub fn current_timestamp() -> String {
    // Get the raw trusted time in nanoseconds and return as string
    get_trusted_time_nanos().to_string()
}

pub fn current_timestamp_secs() -> u64 {
    // Get the trusted time in nanoseconds and convert to seconds
    nanos_to_secs(get_trusted_time_nanos())
}

pub fn format_error(context: &str, error: &str) -> String {
    format!("{}: {}", context, error)
}

pub fn validate_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

pub fn sanitize_string(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_' || *c == '.' || *c == ' ')
        .collect()
}

pub fn truncate_string(input: &str, max_length: usize) -> String {
    if input.len() <= max_length {
        input.to_string()
    } else {
        format!("{}...", &input[..max_length.saturating_sub(3)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nanos_to_secs_conversion() {
        let nanos = 1759756441268849365_u64;
        let secs = nanos_to_secs(nanos);
        assert_eq!(secs, 1759756441); // Expected seconds value
    }

    #[test]
    fn test_trusted_time_consistency() {
        // In test mode, should always return the same value
        let timestamp1 = get_trusted_time_nanos();
        let timestamp2 = get_trusted_time_nanos();
        assert_eq!(timestamp1, timestamp2);
        assert_eq!(timestamp1, 1759756441268849365_u64);
    }

    #[test]
    fn test_current_timestamp_functions() {
        let timestamp_str = current_timestamp();
        let timestamp_secs = current_timestamp_secs();
        
        // Should be consistent between string and seconds versions
        let parsed_nanos: u64 = timestamp_str.parse().unwrap();
        assert_eq!(nanos_to_secs(parsed_nanos), timestamp_secs);
        
        // Should match expected values
        assert_eq!(timestamp_str, "1759756441268849365");
        assert_eq!(timestamp_secs, 1759756441);
    }

    #[test]
    fn test_uuid_generation_uniqueness() {
        let uuid1 = generate_uuid();
        let uuid2 = generate_uuid();
        
        // Should be different due to counter
        assert_ne!(uuid1, uuid2);
        
        // Should be valid UUID format
        assert!(uuid1.len() == 36);
        assert!(uuid2.len() == 36);
        assert!(uuid1.contains('-'));
        assert!(uuid2.contains('-'));
    }
}
