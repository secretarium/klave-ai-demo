pub fn vector_to_string(vec: &[f32]) -> String {
    format!("[{}]", vec.iter()
        .map(|v| v.to_string())
        .collect::<Vec<String>>()
        .join(","))
}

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

pub fn current_timestamp_secs() -> u64 {
    // Get the trusted time in nanoseconds and convert to seconds
    nanos_to_secs(get_trusted_time_nanos())
}

pub fn bytes_to_f32_vector(bytes: &[u8]) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
    if bytes.len() % 4 != 0 {
        return Err("Byte array length must be divisible by 4 for f32 conversion".into());
    }

    let floats = bytes
        .chunks_exact(4)
        .map(|chunk| {
            let array: [u8; 4] = chunk.try_into().unwrap();
            f32::from_le_bytes(array)
        })
        .collect();

    Ok(floats)
}

pub fn f32_vector_to_bytes(floats: &[f32]) -> Vec<u8> {
    floats
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect()
}


/// Calculate the window size for embeddings, ensuring extra tokens on both sides for context preservation
/// 
/// # Arguments
/// * `chunk_length` - The length of the current chunk in tokens
/// * `requested_window_size` - Optional user-requested window size
/// * `context_padding_ratio` - Ratio of additional context to add (default: 0.25 = 25%)
/// * `min_context_tokens` - Minimum number of extra tokens to add on each side (default: 10)
/// 
/// # Returns
/// The calculated window size that balances the requested size with context preservation
pub fn calculate_window_size_with_context(
    chunk_length: usize, 
    requested_window_size: Option<i32>,
    context_padding_ratio: f32,
    min_context_tokens: usize
) -> usize {
    let base_context_tokens = (chunk_length as f32 * context_padding_ratio).max(min_context_tokens as f32) as usize;
    let default_window_size = chunk_length + base_context_tokens;
    
    match requested_window_size {
        Some(ws) => {
            let ws_usize = ws as usize;
            if ws_usize <= chunk_length {
                // If requested window is smaller than chunk, use chunk length + minimum context
                chunk_length + min_context_tokens
            } else if ws_usize > default_window_size {
                // If requested window is larger than our calculated default, cap it at default
                default_window_size
            } else {
                // Use the requested window size as it's reasonable
                ws_usize
            }
        },
        None => default_window_size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_window_size_no_requested_size() {
        // Test with default behavior (no requested window size)
        let result = calculate_window_size_with_context(100, None, 0.25, 10);
        // Expected: 100 + (100 * 0.25) = 100 + 25 = 125
        assert_eq!(result, 125);
    }

    #[test]
    fn test_calculate_window_size_small_chunk_uses_min_context() {
        // Test with small chunk where percentage would be less than minimum
        let result = calculate_window_size_with_context(20, None, 0.25, 10);
        // Expected: 20 + max(20 * 0.25, 10) = 20 + max(5, 10) = 20 + 10 = 30
        assert_eq!(result, 30);
    }

    #[test]
    fn test_calculate_window_size_return_chunk_size() {
        // Test with small chunk where percentage would be less than minimum
        let result = calculate_window_size_with_context(20, None, 0.0, 0);
        // Expected: 20 + max(20 * 0, 0) = 20 + max(0, 0) = 20 + 0 = 20
        assert_eq!(result, 20);
    }


    #[test]
    fn test_calculate_window_size_requested_smaller_than_chunk() {
        // Test when requested window size is smaller than chunk length
        let result = calculate_window_size_with_context(100, Some(50), 0.25, 10);
        // Expected: chunk_length + min_context_tokens = 100 + 10 = 110
        assert_eq!(result, 110);
    }

    #[test]
    fn test_calculate_window_size_requested_reasonable() {
        // Test when requested window size is reasonable (between chunk and default)
        let result = calculate_window_size_with_context(100, Some(115), 0.25, 10);
        // Default would be 125, requested is 115, so use requested
        assert_eq!(result, 115);
    }

    #[test]
    fn test_calculate_window_size_requested_too_large() {
        // Test when requested window size is larger than default
        let result = calculate_window_size_with_context(100, Some(150), 0.25, 10);
        // Expected: cap at default = 100 + 25 = 125
        assert_eq!(result, 125);
    }

    #[test]
    fn test_calculate_window_size_edge_case_zero_chunk() {
        // Test edge case with zero chunk length
        let result = calculate_window_size_with_context(0, None, 0.25, 10);
        // Expected: 0 + max(0 * 0.25, 10) = 0 + 10 = 10
        assert_eq!(result, 10);
    }

    #[test]
    fn test_calculate_window_size_edge_case_zero_padding() {
        // Test with zero padding ratio
        let result = calculate_window_size_with_context(100, None, 0.0, 5);
        // Expected: 100 + max(100 * 0.0, 5) = 100 + 5 = 105
        assert_eq!(result, 105);
    }

    #[test]
    fn test_calculate_window_size_high_padding_ratio() {
        // Test with high padding ratio
        let result = calculate_window_size_with_context(100, None, 0.5, 10);
        // Expected: 100 + (100 * 0.5) = 100 + 50 = 150
        assert_eq!(result, 150);
    }

    #[test]
    fn test_calculate_window_size_requested_equals_chunk() {
        // Test when requested window size equals chunk length
        let result = calculate_window_size_with_context(100, Some(100), 0.25, 15);
        // Expected: chunk_length + min_context_tokens = 100 + 15 = 115
        assert_eq!(result, 115);
    }

    #[test]
    fn test_calculate_window_size_requested_equals_default() {
        // Test when requested window size equals the calculated default
        let result = calculate_window_size_with_context(100, Some(125), 0.25, 10);
        // Default is 125, requested is 125, so use requested
        assert_eq!(result, 125);
    }

    #[test]
    fn test_calculate_window_size_very_small_values() {
        // Test with very small values
        let result = calculate_window_size_with_context(1, Some(1), 0.1, 2);
        // Expected: chunk_length + min_context_tokens = 1 + 2 = 3
        assert_eq!(result, 3);
    }

    #[test]
    fn test_calculate_window_size_large_values() {
        // Test with large values to ensure no overflow issues
        let result = calculate_window_size_with_context(10000, None, 0.25, 100);
        // Expected: 10000 + (10000 * 0.25) = 10000 + 2500 = 12500
        assert_eq!(result, 12500);
    }
}
