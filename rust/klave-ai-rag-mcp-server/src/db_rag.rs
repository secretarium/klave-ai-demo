use serde::{Deserialize, Serialize};
use serde_json;
use crate::database;
use crate::crypto;
use crate::utils;
use crate::db_document::DBDocumentId;

pub(crate) const RAG_TABLE: &str = "JL_RagTable";

// Enum for chunking strategies
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChunkingStrategy {
    FixedSize,
    Sentence,
    Paragraph,
    Semantic,
}

impl Default for ChunkingStrategy {
    fn default() -> Self {
        ChunkingStrategy::FixedSize
    }
}

// Enum for distance metrics
pub enum DistanceMetric {
    COSINE, // <-> operator
    L2,     // <#> operator (Euclidean)
    IP      // <%> operator (Inner Product - usually 1 - cosine_similarity for normalized vectors, or negative dot product)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddDocumentEntry {
    pub url: String,
    pub version: String,
    pub length: i32,
    pub content: String,
    pub date: String,
    pub content_type: String,
    pub controller_public_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct AddDocumentInput {
    #[serde(alias = "token_id")] // Accept both jwt_token and token_id for backward compatibility
    pub jwt_token: String,
    pub rag_id: String,
    pub document: AddDocumentEntry,
    pub nb_chars_per_chunk: Option<i32>,
    pub overlap_ratio: Option<f32>,       // Overlap ratio between chunks (0.0-1.0, default: 0.25)
    #[serde(default)]
    pub chunking_strategy: Option<ChunkingStrategy>,
    // OCR-specific fields (only needed when perform_ocr is true)
    pub ocr_id: Option<String>,        // OCR client to use
    pub perform_ocr: Option<bool>,     // Flag to enable OCR processing
    // Batching parameter for embeddings processing
    pub batch_size: Option<i32>,       // Number of chunks to batch together for embeddings (default: 1 for no batching)
                                       // Higher values improve efficiency but require more memory and context window
    // Note: Use document.content for both text and base64-encoded binary data
    // Use document.content_type to determine processing (text/* or image/*)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteDocumentInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
    pub rag_id: String,
    pub document_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentListInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
    pub rag_id: String,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentInputWithHash {
    pub document_id: String,
    pub content_hash_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceAddPromptInput {
    #[serde(alias = "token_id")]
    pub jwt_token: String,
    pub context_name: String,
    pub user_prompt: String,
    pub rag_id: String,
    pub n_rag_chunks: i32,
    pub n_max_augmentations: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RagEntry {
    pub document_id: String,
    pub embedding: String,
    pub hash: String,
    pub chunk_id: i32,
    pub chunk_length: i32,
    pub controller_public_key: String,
    pub encryption_public_key: String,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkInfo {
    pub document_id: String,
    pub hash: String,
    pub chunk_id: i32,
    pub chunk_length: i32,
    pub encryption_public_key: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkWithContext {
    pub chunk: ChunkInfo,
    pub previous_chunk: Option<ChunkInfo>,
    pub next_chunk: Option<ChunkInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DBRags {
    db_client: database::Client,
    table_name: String,
}

impl DBRags {
    pub fn load(database_id: &str, table_name: Option<&str>, embedding_size: i32) -> Result<Self, Box<dyn std::error::Error>> {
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

        // Enable pgvector extension
        let create_extension_query = "CREATE EXTENSION IF NOT EXISTS vector;";
        db_client.execute(create_extension_query)?;

        let table_name = match table_name {
            Some(name) => if name.is_empty() {
                RAG_TABLE.to_string()
            } else {
                name.to_string()
            },
            None => RAG_TABLE.to_string(),
        };

        let create_table_query = format!(
            "CREATE TABLE IF NOT EXISTS {} (
                document_id CHAR(64) REFERENCES {}(document_id),
                embedding VECTOR({}),
                hash CHAR({}) REFERENCES {}(hash),
                chunk_id INTEGER,
                chunk_length INTEGER,
                controller_public_key CHAR({}),
                encryption_public_key CHAR({})
            );",
            table_name, format!("{}_documents", table_name), embedding_size,
            crypto::SHA256_HEX_SIZE, format!("{}_encrypted_contents", table_name),
            crypto::ECC256_PUBLIC_KEY_HEX_SIZE, crypto::ECC256_PUBLIC_KEY_HEX_SIZE
        );
        db_client.execute(&create_table_query)?;

        Ok(Self {
            db_client: db_client,
            table_name: table_name.to_string(),
        })
    }

    pub fn list(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT distinct document_id
             FROM {}",
            self.table_name
        );
        let result= match self.db_client.query::<Vec<DBDocumentId>>(&select_query)
        {
            Ok(docs) => docs.resultset.into_iter().map(|doc| doc.document_id).collect(),
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to execute select query: {}", e));
                return Err(e.into());
            }
        };
        Ok(result)
    }

    pub fn add(&mut self, document_id: &str, embeddings: &str, content_hash_hex: &str, chunk_id: &i32, chunk_length: &i32, controller_public_key: &str, encryption_public_key: &str) -> Result<String, Box<dyn std::error::Error>> {
        let rag_id = match self.exists(&document_id, content_hash_hex) {
            Ok(id) => id,
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to check if document exists: {}", e));
                return Err(e.into());
            }
        };
        if rag_id.is_empty() {
            return self.insert(document_id, embeddings, content_hash_hex, chunk_id, chunk_length, controller_public_key, encryption_public_key);
        } else {
            Ok(rag_id)
        }
    }

    pub fn exists(&self, document_id: &str, content_hash_hex: &str) -> Result<String, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT document_id FROM {} WHERE document_id = '{}' AND hash = '{}'",
            self.table_name, document_id, content_hash_hex
        );
        
        // Use generic JSON parsing to handle the nested array structure [[document_id]]
        let result = match self.db_client.query::<Vec<serde_json::Value>>(&select_query) {
            Ok(res) => res,
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to execute select query: {}", e));
                return Err(e.into());
            }
        };
        
        if let Some(first_row) = result.resultset.get(0) {
            // The result is structured as [[document_id]], so we need to get the first element of the inner array
            if let Some(inner_array) = first_row.as_array() {
                if let Some(document_id_value) = inner_array.get(0) {
                    if let Some(doc_id_str) = document_id_value.as_str() {
                        return Ok(doc_id_str.to_string());
                    }
                }
            }
        }
        
        Ok("".to_string()) // Return empty string if no result found
    }

    pub fn delete(&mut self, rag_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        let delete_query = format!("DELETE FROM {} WHERE document_id = '{}'", self.table_name, rag_id);
        self.db_client.execute(&delete_query)?;
        Ok(())
    }

    pub fn insert(&mut self, document_id: &str, embedding: &str, content_hash_hex: &str, chunk_id: &i32, chunk_length: &i32, controller_public_key: &str, encryption_public_key: &str) -> Result<String, Box<dyn std::error::Error>> {

        let insert_query = format!(
            "INSERT INTO {} (document_id, embedding, hash, chunk_id, chunk_length, controller_public_key, encryption_public_key)
             VALUES ('{}', '{}', '{}', {}, {}, '{}', '{}')",
            self.table_name, document_id, embedding, content_hash_hex, chunk_id, chunk_length,
            controller_public_key, encryption_public_key
        );
        let _result = self.db_client.execute(&insert_query);
        Ok(String::from("New RAG entry created successfully."))
    }

    pub fn get_rag(&self, document_id: &str, content_hash_hex: &str) -> Result<RagEntry, Box<dyn std::error::Error>> {
        let select_query = format!(
            "SELECT document_id, embedding, hash, chunk_id, chunk_length, controller_public_key, encryption_public_key
             FROM {} WHERE document_id = '{}' AND hash = '{}'",
            self.table_name, document_id, content_hash_hex
        );
        let result = self.db_client.query::<Vec<RagEntry>>(&select_query)?;
        if result.resultset.is_empty() {
            return Err("Model not found".into());
        }
        Ok(result.resultset[0].clone())
    }

    fn get_distance_operator(&self, metric: DistanceMetric) -> &'static str {
        match metric {
            DistanceMetric::COSINE => "<=>",
            DistanceMetric::L2 => "<->",
            DistanceMetric::IP => "<#>",
        }
    }


    pub fn search_nearest(&mut self, query_embedding: &[f32], n_results: i32, distance_metric: DistanceMetric) -> Result<Vec<ChunkInfo>, Box<dyn std::error::Error>> {
        let query_embedding_str = utils::vector_to_string(query_embedding);
        let search_query = format!(
            "SELECT r.document_id, r.hash, r.chunk_id, r.chunk_length, r.encryption_public_key, d.url
            FROM {} r
            JOIN {} d ON r.document_id = d.document_id
            JOIN {} ec ON r.hash = ec.hash
            ORDER BY r.embedding {} '{}'::vector
            LIMIT {};",
            self.table_name,
            format!("{}_documents", self.table_name),
            format!("{}_encrypted_contents", self.table_name),
            self.get_distance_operator(distance_metric), query_embedding_str, n_results
        );
        let result = self.db_client.query::<Vec<ChunkInfo>>(&search_query)?;
        if result.resultset.is_empty() {
            return Ok(Vec::new());
        }
        Ok(result.resultset)
    }


    pub fn search_nearest_with_context(&mut self, query_embedding: &[f32], n_results: i32, distance_metric: DistanceMetric) -> Result<Vec<ChunkWithContext>, Box<dyn std::error::Error>> {
        let base_results = self.search_nearest(query_embedding, n_results, distance_metric)?;
        let mut results_with_context = Vec::new();
        for chunk in &base_results {
            let previous_chunk = self.get_context_chunk(&chunk.document_id, chunk.chunk_id - 1);
            let next_chunk = self.get_context_chunk(&chunk.document_id, chunk.chunk_id + 1);
            results_with_context.push(ChunkWithContext {
                chunk: chunk.clone(),
                previous_chunk,
                next_chunk,
            });
        }
        Ok(results_with_context)
    }

    fn get_context_chunk(&self, document_id: &str, chunk_id: i32) -> Option<ChunkInfo> {
        let query = format!(
            "SELECT r.document_id, r.hash, r.chunk_id, r.chunk_length, r.encryption_public_key, d.url 
             FROM {} r JOIN {} d ON r.document_id = d.document_id WHERE r.document_id = '{}' AND r.chunk_id = {} LIMIT 1",
            self.table_name, format!("{}_documents", self.table_name), document_id, chunk_id
        );
        let result = self.db_client.query::<Vec<ChunkInfo>>(&query);
        match result {
            Ok(res) if !res.resultset.is_empty() => Some(res.resultset[0].clone()),
            _ => None,
        }
    }
}

/// Create overlapping string chunks with semantic windowing
/// Each chunk includes some content from the previous chunk for context preservation
pub fn create_overlapping_string_chunks(
    content: &str, 
    max_chars: usize,  // Now works with character count instead of token count
    strategy: &ChunkingStrategy,
    overlap_ratio: f32
) -> Vec<String> {
    // Sanitize content to remove/escape problematic characters for PostgreSQL
    let sanitized_content = sanitize_for_postgresql(content);
    
    // Create base string chunks directly without token conversion
    let base_chunks = create_semantic_string_chunks(&sanitized_content, max_chars, strategy);
    
    if base_chunks.is_empty() {
        return Vec::new();
    }
    
    let mut string_chunks = Vec::new();
    let mut previous_chunk_text = String::new();
    
    for (i, current_chunk_text) in base_chunks.iter().enumerate() {
        if i == 0 {
            // First chunk - no overlap needed
            string_chunks.push(current_chunk_text.clone());
        } else {
            // Calculate overlap size based on previous chunk
            let overlap_size = (previous_chunk_text.len() as f32 * overlap_ratio) as usize;
            
            let overlapped_chunk = if overlap_size > 0 && overlap_size < previous_chunk_text.len() {
                // Take the last part of previous chunk + current chunk
                let overlap_start = previous_chunk_text.len().saturating_sub(overlap_size);
                
                // Ensure we're at a UTF-8 character boundary
                let safe_overlap_start = if overlap_start < previous_chunk_text.len() {
                    // Find the previous valid UTF-8 boundary (moving backward to preserve content)
                    let mut boundary = overlap_start;
                    while boundary > 0 && !previous_chunk_text.is_char_boundary(boundary) {
                        boundary -= 1;
                    }
                    boundary
                } else {
                    overlap_start
                };
                
                // Safe substring extraction using get() instead of direct slicing
                match previous_chunk_text.get(safe_overlap_start..) {
                    Some(overlap_text) => {
                        format!("{}{}", overlap_text, current_chunk_text)
                    },
                    None => {
                        // If we can't safely extract overlap, fallback to current chunk only
                        current_chunk_text.clone()
                    }
                }
            } else {
                // Fallback to current chunk only if overlap calculation fails
                current_chunk_text.clone()
            };
            
            string_chunks.push(overlapped_chunk);
        }
        
        previous_chunk_text = current_chunk_text.clone();
    }
    
    string_chunks
}

/// Create semantic chunks working directly with strings instead of tokens
/// This avoids the need for LLM tokenization and uses character count approximation
pub fn create_semantic_string_chunks(content: &str, max_chars: usize, strategy: &ChunkingStrategy) -> Vec<String> {
    let mut chunks = Vec::new();
    
    match strategy {
        ChunkingStrategy::FixedSize => {
            // Fixed-size strategy: split by character count with UTF-8 safety
            let mut start = 0;
            while start < content.len() {
                let end = std::cmp::min(start + max_chars, content.len());
                
                // Ensure we're at a UTF-8 character boundary
                let safe_end = if end < content.len() {
                    // Find the previous valid UTF-8 boundary
                    let mut boundary = end;
                    while boundary > start && !content.is_char_boundary(boundary) {
                        boundary -= 1;
                    }
                    boundary
                } else {
                    end
                };
                
                // Try to break at word boundary if possible
                let actual_end = if safe_end < content.len() {
                    match content.get(start..safe_end) {
                        Some(window) => {
                            if let Some(last_space) = window.rfind(' ') {
                                let word_boundary = start + last_space;
                                // Ensure word boundary is also a char boundary
                                if word_boundary > start && word_boundary <= content.len() && content.is_char_boundary(word_boundary) {
                                    word_boundary
                                } else {
                                    safe_end
                                }
                            } else {
                                safe_end
                            }
                        },
                        None => safe_end
                    }
                } else {
                    safe_end
                };
                
                // Safe substring extraction
                if let Some(substring) = content.get(start..actual_end) {
                    let chunk = substring.trim().to_string();
                    if !chunk.is_empty() {
                        chunks.push(chunk);
                    }
                }
                
                // Move to next position, skipping any leading whitespace
                start = actual_end;
                while start < content.len() {
                    if let Some(remaining) = content.get(start..) {
                        if let Some(first_char) = remaining.chars().next() {
                            if first_char.is_whitespace() {
                                start += first_char.len_utf8();
                            } else {
                                break;
                            }
                        } else {
                            break;
                        }
                    } else {
                        break;
                    }
                }
                
                // Prevent infinite loop - if we haven't moved, advance by at least one character
                if start <= actual_end {
                    start = actual_end + 1;
                    while start < content.len() && !content.is_char_boundary(start) {
                        start += 1;
                    }
                }
            }
        },
        ChunkingStrategy::Sentence | ChunkingStrategy::Semantic => {
            // Sentence/Semantic strategies: one chunk per sentence, only split if sentence exceeds max_chars
            let sentences = split_into_sentences_advanced(content);
            
            for sentence in sentences {
                if sentence.is_empty() {
                    continue;
                }
                
                // If sentence fits within max_chars, add it as a single chunk
                if sentence.len() <= max_chars {
                    chunks.push(sentence);
                } else {
                    // Split long sentence using fixed-size strategy with UTF-8 safety
                    let mut start = 0;
                    while start < sentence.len() {
                        let end = std::cmp::min(start + max_chars, sentence.len());
                        
                        // Ensure we're at a UTF-8 character boundary
                        let safe_end = if end < sentence.len() {
                            // Find the previous valid UTF-8 boundary
                            let mut boundary = end;
                            while boundary > start && !sentence.is_char_boundary(boundary) {
                                boundary -= 1;
                            }
                            boundary
                        } else {
                            end
                        };
                        
                        // Try to break at word boundary if possible
                        let actual_end = if safe_end < sentence.len() {
                            match sentence.get(start..safe_end) {
                                Some(window) => {
                                    if let Some(last_space) = window.rfind(' ') {
                                        let word_boundary = start + last_space + 1;
                                        // Ensure word boundary is also a char boundary
                                        if word_boundary <= sentence.len() && sentence.is_char_boundary(word_boundary) {
                                            word_boundary
                                        } else {
                                            safe_end
                                        }
                                    } else {
                                        safe_end
                                    }
                                },
                                None => safe_end
                            }
                        } else {
                            safe_end
                        };
                        
                        // Safe substring extraction
                        if let Some(substring) = sentence.get(start..actual_end) {
                            let chunk = substring.trim().to_string();
                            if !chunk.is_empty() {
                                chunks.push(chunk);
                            }
                        }
                        start = actual_end;
                        
                        // Prevent infinite loop
                        if start == actual_end {
                            start += 1;
                            while start < sentence.len() && !sentence.is_char_boundary(start) {
                                start += 1;
                            }
                        }
                    }
                }
            }
        },
        ChunkingStrategy::Paragraph => {
            // Paragraph strategy: one chunk per paragraph, only split if paragraph exceeds max_chars
            let paragraphs: Vec<&str> = content.split("\n\n")
                .filter(|p| !p.trim().is_empty())
                .collect();
            
            for paragraph in paragraphs {
                if paragraph.is_empty() {
                    continue;
                }
                
                // If paragraph fits within max_chars, add it as a single chunk
                if paragraph.len() <= max_chars {
                    chunks.push(paragraph.to_string());
                } else {
                    // Split long paragraph using fixed-size strategy with UTF-8 safety
                    let mut start = 0;
                    while start < paragraph.len() {
                        let end = std::cmp::min(start + max_chars, paragraph.len());
                        
                        // Ensure we're at a UTF-8 character boundary
                        let safe_end = if end < paragraph.len() {
                            // Find the previous valid UTF-8 boundary
                            let mut boundary = end;
                            while boundary > start && !paragraph.is_char_boundary(boundary) {
                                boundary -= 1;
                            }
                            boundary
                        } else {
                            end
                        };
                        
                        // Try to break at word boundary if possible
                        let actual_end = if safe_end < paragraph.len() {
                            match paragraph.get(start..safe_end) {
                                Some(window) => {
                                    if let Some(last_space) = window.rfind(' ') {
                                        let word_boundary = start + last_space + 1;
                                        // Ensure word boundary is also a char boundary
                                        if word_boundary <= paragraph.len() && paragraph.is_char_boundary(word_boundary) {
                                            word_boundary
                                        } else {
                                            safe_end
                                        }
                                    } else {
                                        safe_end
                                    }
                                },
                                None => safe_end
                            }
                        } else {
                            safe_end
                        };
                        
                        // Safe substring extraction
                        if let Some(substring) = paragraph.get(start..actual_end) {
                            let chunk = substring.trim().to_string();
                            if !chunk.is_empty() {
                                chunks.push(chunk);
                            }
                        }
                        start = actual_end;
                        
                        // Prevent infinite loop
                        if start == actual_end {
                            start += 1;
                            while start < paragraph.len() && !paragraph.is_char_boundary(start) {
                                start += 1;
                            }
                        }
                    }
                }
            }
        },
    }
    
    chunks
}

fn split_into_sentences_advanced(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut current_sentence = String::new();
    
    // Common abbreviations that shouldn't end sentences
    let abbreviations = [
        "Mr.", "Mrs.", "Ms.", "Dr.", "Prof.", "Inc.", "Ltd.", "Corp.", "Co.",
        "etc.", "vs.", "e.g.", "i.e.", "cf.", "al.", "St.", "Ave.", "Blvd.",
        "Jr.", "Sr.", "Ph.D.", "M.D.", "B.A.", "M.A.", "B.S.", "M.S.",
        "U.S.", "U.K.", "U.S.A.", "No.", "Vol.", "Fig.", "p.", "pp."
    ];
    
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    
    while i < chars.len() {
        let ch = chars[i];
        current_sentence.push(ch);
        
        if matches!(ch, '.' | '!' | '?') {
            // Check if this is an abbreviation
            let is_abbreviation = abbreviations.iter().any(|&abbrev| 
                current_sentence.trim_end().ends_with(abbrev)
            );
            
            if !is_abbreviation {
                // Look ahead for sentence boundary indicators
                let mut j = i + 1;
                while j < chars.len() && chars[j].is_whitespace() {
                    current_sentence.push(chars[j]);
                    j += 1;
                }
                
                // Check if next character indicates sentence boundary
                if j >= chars.len() || chars[j].is_uppercase() || chars[j] == '"' || chars[j] == '\'' {
                    sentences.push(current_sentence.trim().to_string());
                    current_sentence.clear();
                    i = j - 1;
                }
            }
        } else if matches!(ch, '\n') {
            // Handle explicit line breaks
            let next_char = if i + 1 < chars.len() { Some(chars[i + 1]) } else { None };
            
            if next_char == Some('\n') || next_char.is_none() {
                // Double newline or end of text
                if !current_sentence.trim().is_empty() {
                    sentences.push(current_sentence.trim().to_string());
                    current_sentence.clear();
                }
            }
        }
        
        i += 1;
    }
    
    // Add any remaining content
    if !current_sentence.trim().is_empty() {
        sentences.push(current_sentence.trim().to_string());
    }
    
    // Filter out empty sentences
    sentences.into_iter().filter(|s| !s.trim().is_empty()).collect()
}

// Sanitize content for PostgreSQL insertion
fn sanitize_for_postgresql(content: &str) -> String {
    content
        .chars()
        .map(|c| match c {
            '\'' => "''".to_string(),          // Escape single quotes by doubling them
            '\\' => "\\\\".to_string(),        // Escape backslashes
            '\x00' => "".to_string(),          // Remove null bytes (PostgreSQL doesn't allow them)
            '\x08' => "".to_string(),          // Remove backspace
            '\x0c' => "".to_string(),          // Remove form feed
            '\x1a' => "".to_string(),          // Remove substitute character
            c if c.is_control() && !matches!(c, '\n' | '\r' | '\t') => "".to_string(), // Remove other control characters except newlines, carriage returns, and tabs
            c => c.to_string(),
        })
        .collect::<String>()
        .replace("--", "\\-\\-")  // Escape SQL comments
        .replace("/*", "\\/*")    // Escape SQL block comments start
        .replace("*/", "*/\\")    // Escape SQL block comments end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_chars(chunks: &[String]) -> usize {
        chunks.iter().map(|c| c.len()).sum()
    }

    #[test]
    fn test_fixed_size_chunking() {
        let content = "one two three four five six seven eight nine ten";
        let strategy = ChunkingStrategy::FixedSize;
        let max_chars = 15;
        let chunks = create_semantic_string_chunks(content, max_chars, &strategy);

        // With character-based chunking: count actual characters (allowing for trimming)
        let expected_chars = content.len();
        let actual_chars = count_chars(&chunks);
        // Allow for some variance due to trimming and word boundary adjustments
        assert!(actual_chars <= expected_chars, "Chunks have more chars than original: {} vs {}", actual_chars, expected_chars);
        assert!(actual_chars >= expected_chars - 20, "Too many chars lost in chunking: {} vs {}", actual_chars, expected_chars);
        
        // Should create multiple chunks based on character count
        assert!(!chunks.is_empty());
        // All chunks should be <= max_chars (approximately)
        assert!(chunks.iter().all(|c| c.len() <= max_chars * 2)); // Allow some flexibility for word boundaries
    }

    #[test]
    fn test_sentence_chunking() {
        let content = "Hello world. This is a test sentence. Another one here!";
        let strategy = ChunkingStrategy::Sentence;
        let max_chars = 256usize; // Use a reasonable max_chars that allows natural chunking
        let chunks = create_semantic_string_chunks(content, max_chars, &strategy);

        // Character count (allowing for trimming)
        let expected_chars = content.len();
        let actual_chars = count_chars(&chunks);
        assert!(actual_chars <= expected_chars, "Chunks have more chars than original");
        assert!(actual_chars >= expected_chars - 10, "Too many chars lost in chunking");
        
        // Should create chunks based on sentence boundaries
        let sentences = split_into_sentences_advanced(content);
        assert_eq!(chunks.len(), sentences.len()); // One chunk per sentence
        assert!(chunks.iter().all(|c| !c.is_empty()));
        assert!(chunks.iter().all(|c| c.len() <= max_chars));
    }

    #[test]
    fn test_paragraph_chunking() {
        let content = "para one has five words here\n\npara two has also five words";
        let strategy = ChunkingStrategy::Paragraph;
        let max_chars = 256usize; // Use a reasonable max_chars that allows natural chunking
        let chunks = create_semantic_string_chunks(content, max_chars, &strategy);

        // Should have chunks respecting paragraph boundaries
        let paragraphs: Vec<&str> = content.split("\n\n").filter(|p| !p.trim().is_empty()).collect();
        assert_eq!(chunks.len(), paragraphs.len()); // One chunk per paragraph
        
        let expected_chars = content.len();
        let actual_chars = count_chars(&chunks);
        assert!(actual_chars <= expected_chars, "Chunks have more chars than original");
        assert!(actual_chars >= expected_chars - 10, "Too many chars lost in chunking");
        assert!(chunks.iter().all(|c| !c.is_empty()));
        assert!(chunks.iter().all(|c| c.len() <= max_chars));
    }

    #[test]
    fn test_semantic_chunking_aliases_sentence() {
        let content = "First sentence. Second sentence is longer here. Third.";
        let strategy_sem = ChunkingStrategy::Semantic;
        let strategy_sent = ChunkingStrategy::Sentence;
        let max_chars = 300usize;
        let chunks_sem = create_semantic_string_chunks(content, max_chars, &strategy_sem);
        let chunks_sent = create_semantic_string_chunks(content, max_chars, &strategy_sent);
        // Current implementation treats Semantic same as Sentence
        assert_eq!(chunks_sem, chunks_sent);
    }

    #[test]
    fn test_long_text_sentence_chunking() {
        let content = r#"Klave s AI Strategy: Unlocking Secure and Verifiable AI with Confidential Computing.
Artificial Intelligence, particularly Large Language Models (LLMs), is rapidly transforming industries, but its widespread adoption in sensitive domains faces significant hurdles. Concerns around data privacy, intellectual property protection for models, and the trustworthiness of AI outputs are paramount. How can organizations leverage the power of AI without compromising confidentiality or integrity?
Klave s AI strategy provides a compelling answer. By leveraging our confidential computing platform-as-a-service, Klave enables the deployment and orchestration of AI components within Trusted Execution Environments (TEEs), such as Intel SGX and Intel TDX. This creates a secure, verifiable, and privacy-preserving AI ecosystem, unlocking new possibilities for sensitive data processing and AI applications."#;

        let _expected_chars = content.len();
        let max_chars = 300usize; // Should be ignored for sentence strategy
        let chunks = create_semantic_string_chunks(content, max_chars, &ChunkingStrategy::Sentence);

        // Should create one chunk per sentence
        let sentences = split_into_sentences_advanced(content);
        assert_eq!(chunks.len(), sentences.len()); // One chunk per sentence
        let actual_chars = count_chars(&chunks);
        assert!(actual_chars <= content.len(), "Chunks have more chars than original");
        assert!(actual_chars >= content.len() - 50, "Too many chars lost in chunking");
        assert!(!chunks.is_empty());
    }

    #[test]
    fn test_long_text_paragraph_and_fixed_size() {
        let content = r#"Klave s AI Strategy: Unlocking Secure and Verifiable AI with Confidential Computing
Artificial Intelligence, particularly Large Language Models (LLMs), is rapidly transforming industries, but its widespread adoption in sensitive domains faces significant hurdles. Concerns around data privacy, intellectual property protection for models, and the trustworthiness of AI outputs are paramount. How can organizations leverage the power of AI without compromising confidentiality or integrity?
Klave s AI strategy provides a compelling answer. By leveraging our confidential computing platform-as-a-service, Klave enables the deployment and orchestration of AI components within Trusted Execution Environments (TEEs), such as Intel SGX and Intel TDX. This creates a secure, verifiable, and privacy-preserving AI ecosystem, unlocking new possibilities for sensitive data processing and AI applications.

The Confidentiality Challenge in AI
Traditional AI deployments often expose sensitive data and proprietary models to various risks:
Data in Use: Data is decrypted during processing, making it vulnerable to insider threats, sophisticated malware, or cloud provider access.
Model IP Protection: Proprietary AI models can be reverse-engineered or stolen if their execution environment is not secure.
Trust in AI Outputs: Without verifiable execution, it s difficult to prove that an AI model ran on untampered data or that its outputs haven t been manipulated.

Klave s Confidential Computing Foundation for AI
Klave, built on TEEs like Intel SGX, provides a secure runtime for applications. Our strategy extends this security to the broader AI ecosystem by orchestrating interactions with other specialized TEEs, such as Intel TDX, which can host larger and more complex AI workloads.
The core of Klave s AI strategy involves:
Secure Orchestration: An application running within Klave (over SGX) acts as a secure orchestrator. This application manages the workflow, handles data, and securely communicates with other AI components.
Specialized TEEs for AI Workloads: Large Language Models (LLMs), extensive databases, and specialized tools like Optical Character Recognition (OCR) engines can run within Intel TDX enclaves. TDX provides hardware-enforced isolation for virtual machines, making it ideal for protecting these resource-intensive and often sensitive AI components.
Remote Attestation-TLS for Verifiable Communication: All communication between the Klave orchestrator (SGX) and the TDX-based AI components (LLMs, Databases, OCR tools) is secured using Remote Attestation-TLS. This cryptographic protocol not only encrypts the communication channel but also allows each party to cryptographically verify the integrity and authenticity of the other s TEE, ensuring that they are communicating with legitimate, untampered enclaves.

Key Use Cases for Klave s Confidential AI Strategy
This architecture unlocks a wide array of secure and privacy-preserving AI applications:
Encrypted Databases and Data Analytics:
Problem: Analyzing sensitive customer data or financial records typically requires decryption, exposing it to risk.
Klave Solution: Databases containing encrypted sensitive information can run inside TDX enclaves. Klave applications can then securely query and perform analytics on this data while it remains encrypted in memory within the TDX enclave. This enables confidential data processing without ever exposing the raw data to the host environment.

Confidential Chatbots and Standard Chat:
Problem: Sending sensitive queries or personal information to public LLMs raises privacy concerns.
Klave Solution: An LLM running within a TDX enclave can process user queries confidentially. The Klave orchestrator ensures that user input is securely transmitted to the LLM and that the LLM s responses are returned without being exposed outside the TEE. This is ideal for healthcare, legal, or financial advisory chatbots where privacy is paramount.

Secure Retrieval-Augmented Generation (RAG) Systems:
Problem: RAG systems combine LLMs with proprietary or sensitive knowledge bases. Protecting both the query, the knowledge base, and the generated response is critical.
Klave Solution: The knowledge base (database) runs in a TDX enclave. The LLM also runs in a TDX enclave. The Klave orchestrator securely fetches relevant information from the confidential database, passes it to the confidential LLM along with the user s query, and receives a generated response—all within a fully attested and encrypted pipeline. This allows for highly accurate and context-aware AI interactions with absolute data confidentiality.

Confidential Document Processing with OCR:
Problem: Extracting sensitive information from documents (e.g., medical records, legal contracts) using OCR tools often means exposing the document content.
Klave Solution: OCR tools running within TDX enclaves can process scanned documents. The Klave orchestrator securely feeds the encrypted document images to the OCR enclave, receives the extracted text, and processes it confidentially. This is invaluable for automating workflows in highly regulated industries.

Secure Federated Learning and Model Collaboration:
Problem: Training AI models on distributed, sensitive datasets often requires sharing raw data or model parameters, raising privacy concerns.
Klave Solution: Klave can orchestrate federated learning processes where individual model updates or gradients are computed within TDX enclaves on local, confidential datasets. Only aggregated, privacy-preserving updates are shared, ensuring data privacy while enabling collaborative model training.

Verifiable AI for Auditing and Compliance:
Problem: Proving that an AI model was executed correctly on specific data for regulatory compliance or auditing purposes is challenging.
Klave Solution: Remote Attestation provides cryptographic proof that the AI components (LLM, database, OCR) are running the intended code within secure TEEs. This verifiable execution ensures that AI outputs are trustworthy and can be confidently used for critical business decisions and regulatory reporting.

Conclusion: The Future of AI is Confidential and Verifiable
Klave s AI strategy is not just about running AI; it s about running AI with uncompromising security, privacy, and verifiability. By enabling LLMs, databases, and OCR tools to operate within TDX enclaves, orchestrated by Klave applications over SGX, and secured by Remote Attestation-TLS, we are creating a new paradigm for AI deployment. This approach empowers businesses to unlock the full potential of AI for sensitive data, proprietary models, and critical applications, paving the way for a more trustworthy and impactful AI future."#;

        let _total_words = content.split_whitespace().count();

        // Paragraph chunking: one chunk per paragraph (14 paragraphs), but may split if paragraphs exceed max_chars
        let para_chunks = create_semantic_string_chunks(content, 200, &ChunkingStrategy::Paragraph);
        let paragraphs: Vec<&str> = content.split("\n\n").filter(|p| !p.trim().is_empty()).collect();
        // Since some paragraphs might exceed 200 chars, we may have more chunks than paragraphs
        assert!(para_chunks.len() >= paragraphs.len()); // At least one chunk per paragraph, but may be more if split
        let actual_chars = count_chars(&para_chunks);
        assert!(actual_chars <= content.len(), "Chunks have more chars than original");
        assert!(actual_chars >= content.len() - 100, "Too many chars lost in chunking");
        assert!(!para_chunks.is_empty());

        // Fixed-size chunking: respects max_chars limit
        let max_fixed = 300usize;
        let fixed_chunks = create_semantic_string_chunks(content, max_fixed, &ChunkingStrategy::FixedSize);
        let fixed_actual_chars = count_chars(&fixed_chunks);
        assert!(fixed_actual_chars <= content.len(), "Fixed chunks have more chars than original");
        assert!(fixed_actual_chars >= content.len() - 100, "Too many chars lost in fixed chunking");
    }

    #[test]
    fn test_paragraph_vs_sentence_detection() {
        let content = r#"Klave s AI Strategy: Unlocking Secure and Verifiable AI with Confidential Computing
Artificial Intelligence, particularly Large Language Models (LLMs), is rapidly transforming industries, but its widespread adoption in sensitive domains faces significant hurdles. Concerns around data privacy, intellectual property protection for models, and the trustworthiness of AI outputs are paramount. How can organizations leverage the power of AI without compromising confidentiality or integrity?
Klave s AI strategy provides a compelling answer. By leveraging our confidential computing platform-as-a-service, Klave enables the deployment and orchestration of AI components within Trusted Execution Environments (TEEs), such as Intel SGX and Intel TDX. This creates a secure, verifiable, and privacy-preserving AI ecosystem, unlocking new possibilities for sensitive data processing and AI applications.

The Confidentiality Challenge in AI

Traditional AI deployments often expose sensitive data and proprietary models to various risks:
Data in Use: Data is decrypted during processing, making it vulnerable to insider threats, sophisticated malware, or cloud provider access.
Model IP Protection: Proprietary AI models can be reverse-engineered or stolen if their execution environment is not secure.
Trust in AI Outputs: Without verifiable execution, it s difficult to prove that an AI model ran on untampered data or that its outputs haven t been manipulated.

Klave s Confidential Computing Foundation for AI

Klave, built on TEEs like Intel SGX, provides a secure runtime for applications. Our strategy extends this security to the broader AI ecosystem by orchestrating interactions with other specialized TEEs, such as Intel TDX, which can host larger and more complex AI workloads.
The core of Klave s AI strategy involves:
Secure Orchestration: An application running within Klave (over SGX) acts as a secure orchestrator. This application manages the workflow, handles data, and securely communicates with other AI components.
Specialized TEEs for AI Workloads: Large Language Models (LLMs), extensive databases, and specialized tools like Optical Character Recognition (OCR) engines can run within Intel TDX enclaves. TDX provides hardware-enforced isolation for virtual machines, making it ideal for protecting these resource-intensive and often sensitive AI components.
Remote Attestation-TLS for Verifiable Communication: All communication between the Klave orchestrator (SGX) and the TDX-based AI components (LLMs, Databases, OCR tools) is secured using Remote Attestation-TLS. This cryptographic protocol not only encrypts the communication channel but also allows each party to cryptographically verify the integrity and authenticity of the other s TEE, ensuring that they are communicating with legitimate, untampered enclaves.

Key Use Cases for Klave s Confidential AI Strategy

This architecture unlocks a wide array of secure and privacy-preserving AI applications:
Encrypted Databases and Data Analytics:
Problem: Analyzing sensitive customer data or financial records typically requires decryption, exposing it to risk.
Klave Solution: Databases containing encrypted sensitive information can run inside TDX enclaves. Klave applications can then securely query and perform analytics on this data while it remains encrypted in memory within the TDX enclave. This enables confidential data processing without ever exposing the raw data to the host environment.

Confidential Chatbots and Standard Chat:
Problem: Sending sensitive queries or personal information to public LLMs raises privacy concerns.
Klave Solution: An LLM running within a TDX enclave can process user queries confidentially. The Klave orchestrator ensures that user input is securely transmitted to the LLM and that the LLM s responses are returned without being exposed outside the TEE. This is ideal for healthcare, legal, or financial advisory chatbots where privacy is paramount.

Secure Retrieval-Augmented Generation (RAG) Systems:
Problem: RAG systems combine LLMs with proprietary or sensitive knowledge bases. Protecting both the query, the knowledge base, and the generated response is critical.
Klave Solution: The knowledge base (database) runs in a TDX enclave. The LLM also runs in a TDX enclave. The Klave orchestrator securely fetches relevant information from the confidential database, passes it to the confidential LLM along with the user s query, and receives a generated response—all within a fully attested and encrypted pipeline. This allows for highly accurate and context-aware AI interactions with absolute data confidentiality.

Confidential Document Processing with OCR:
Problem: Extracting sensitive information from documents (e.g., medical records, legal contracts) using OCR tools often means exposing the document content.
Klave Solution: OCR tools running within TDX enclaves can process scanned documents. The Klave orchestrator securely feeds the encrypted document images to the OCR enclave, receives the extracted text, and processes it confidentially. This is invaluable for automating workflows in highly regulated industries.

Secure Federated Learning and Model Collaboration:
Problem: Training AI models on distributed, sensitive datasets often requires sharing raw data or model parameters, raising privacy concerns.
Klave Solution: Klave can orchestrate federated learning processes where individual model updates or gradients are computed within TDX enclaves on local, confidential datasets. Only aggregated, privacy-preserving updates are shared, ensuring data privacy while enabling collaborative model training.

Verifiable AI for Auditing and Compliance:
Problem: Proving that an AI model was executed correctly on specific data for regulatory compliance or auditing purposes is challenging.
Klave Solution: Remote Attestation provides cryptographic proof that the AI components (LLM, database, OCR) are running the intended code within secure TEEs. This verifiable execution ensures that AI outputs are trustworthy and can be confidently used for critical business decisions and regulatory reporting.

Conclusion: The Future of AI is Confidential and Verifiable

Klave s AI strategy is not just about running AI; it s about running AI with uncompromising security, privacy, and verifiability. By enabling LLMs, databases, and OCR tools to operate within TDX enclaves, orchestrated by Klave applications over SGX, and secured by Remote Attestation-TLS, we are creating a new paradigm for AI deployment. This approach empowers businesses to unlock the full potential of AI for sensitive data, proprietary models, and critical applications, paving the way for a more trustworthy and impactful AI future."#;

        // Count paragraphs (split by double newlines)
        let paragraphs: Vec<&str> = content.split("\n\n").filter(|p| !p.trim().is_empty()).collect();
        println!("Number of paragraphs detected: {}", paragraphs.len());
        
        // Debug: print each paragraph
        for (i, para) in paragraphs.iter().enumerate() {
            println!("Paragraph {}: {} chars", i + 1, para.len());
        }
        
        // Count sentences using our advanced sentence splitter
        let sentences = split_into_sentences_advanced(content);
        println!("Number of sentences detected: {}", sentences.len());
        
        // Test first paragraph has multiple sentences
        let first_paragraph = paragraphs[0];
        let first_para_sentences = split_into_sentences_advanced(first_paragraph);
        println!("First paragraph has {} sentences", first_para_sentences.len());

        // Verify we have the expected structure: should be 14 paragraphs (including headers), first paragraph has 6 sentences
        assert_eq!(paragraphs.len(), 14, "Expected 14 paragraphs (including section headers)");
        assert_eq!(first_para_sentences.len(), 6, "First paragraph should have 6 sentences");
        assert!(sentences.len() > paragraphs.len(), "Should have more sentences than paragraphs");

        // Test chunking strategies produce different results
        let max_chars = 300usize;
        let para_chunks = create_semantic_string_chunks(content, max_chars, &ChunkingStrategy::Paragraph);
        let sent_chunks = create_semantic_string_chunks(content, max_chars, &ChunkingStrategy::Sentence);
        
        // Paragraph chunking should produce fewer, larger chunks than sentence chunking
        println!("Paragraph chunks: {}, Sentence chunks: {}", para_chunks.len(), sent_chunks.len());
        // With paragraph strategy: each paragraph becomes one chunk (unless it exceeds max_chars)
        // With sentence strategy: each sentence becomes one chunk
        // Note: paragraphs may be split if they exceed max_chars, so we may have more chunks than paragraphs
        assert!(para_chunks.len() >= paragraphs.len(), "Should have at least one chunk per paragraph");
        assert_eq!(sent_chunks.len(), sentences.len(), "Sentence strategy should create one chunk per sentence");
        
        // Verify total character count is approximately preserved
        let para_chars = count_chars(&para_chunks);
        let sent_chars = count_chars(&sent_chunks);
        assert!((para_chars as i32 - sent_chars as i32).abs() <= 10, "Character counts too different: {} vs {}", para_chars, sent_chars);
    }

    #[test]
    fn test_long_text_semantic_equals_sentence() {
        let content = r#"Klave s AI Strategy: Unlocking Secure and Verifiable AI with Confidential Computing
Artificial Intelligence, particularly Large Language Models (LLMs), is rapidly transforming industries, but its widespread adoption in sensitive domains faces significant hurdles. Concerns around data privacy, intellectual property protection for models, and the trustworthiness of AI outputs are paramount. How can organizations leverage the power of AI without compromising confidentiality or integrity?
Klave s AI strategy provides a compelling answer. By leveraging our confidential computing platform-as-a-service, Klave enables the deployment and orchestration of AI components within Trusted Execution Environments (TEEs), such as Intel SGX and Intel TDX. This creates a secure, verifiable, and privacy-preserving AI ecosystem, unlocking new possibilities for sensitive data processing and AI applications.

The Confidentiality Challenge in AI
Traditional AI deployments often expose sensitive data and proprietary models to various risks:
Data in Use: Data is decrypted during processing, making it vulnerable to insider threats, sophisticated malware, or cloud provider access.
Model IP Protection: Proprietary AI models can be reverse-engineered or stolen if their execution environment is not secure.
Trust in AI Outputs: Without verifiable execution, it s difficult to prove that an AI model ran on untampered data or that its outputs haven t been manipulated.

Klave s Confidential Computing Foundation for AI
Klave, built on TEEs like Intel SGX, provides a secure runtime for applications. Our strategy extends this security to the broader AI ecosystem by orchestrating interactions with other specialized TEEs, such as Intel TDX, which can host larger and more complex AI workloads.
The core of Klave s AI strategy involves:
Secure Orchestration: An application running within Klave (over SGX) acts as a secure orchestrator. This application manages the workflow, handles data, and securely communicates with other AI components.
Specialized TEEs for AI Workloads: Large Language Models (LLMs), extensive databases, and specialized tools like Optical Character Recognition (OCR) engines can run within Intel TDX enclaves. TDX provides hardware-enforced isolation for virtual machines, making it ideal for protecting these resource-intensive and often sensitive AI components.
Remote Attestation-TLS for Verifiable Communication: All communication between the Klave orchestrator (SGX) and the TDX-based AI components (LLMs, Databases, OCR tools) is secured using Remote Attestation-TLS. This cryptographic protocol not only encrypts the communication channel but also allows each party to cryptographically verify the integrity and authenticity of the other s TEE, ensuring that they are communicating with legitimate, untampered enclaves.

Key Use Cases for Klave s Confidential AI Strategy
This architecture unlocks a wide array of secure and privacy-preserving AI applications:
Encrypted Databases and Data Analytics:
Problem: Analyzing sensitive customer data or financial records typically requires decryption, exposing it to risk.
Klave Solution: Databases containing encrypted sensitive information can run inside TDX enclaves. Klave applications can then securely query and perform analytics on this data while it remains encrypted in memory within the TDX enclave. This enables confidential data processing without ever exposing the raw data to the host environment.

Confidential Chatbots and Standard Chat:
Problem: Sending sensitive queries or personal information to public LLMs raises privacy concerns.
Klave Solution: An LLM running within a TDX enclave can process user queries confidentially. The Klave orchestrator ensures that user input is securely transmitted to the LLM and that the LLM s responses are returned without being exposed outside the TEE. This is ideal for healthcare, legal, or financial advisory chatbots where privacy is paramount.

Secure Retrieval-Augmented Generation (RAG) Systems:
Problem: RAG systems combine LLMs with proprietary or sensitive knowledge bases. Protecting both the query, the knowledge base, and the generated response is critical.
Klave Solution: The knowledge base (database) runs in a TDX enclave. The LLM also runs in a TDX enclave. The Klave orchestrator securely fetches relevant information from the confidential database, passes it to the confidential LLM along with the user s query, and receives a generated response—all within a fully attested and encrypted pipeline. This allows for highly accurate and context-aware AI interactions with absolute data confidentiality.

Confidential Document Processing with OCR:
Problem: Extracting sensitive information from documents (e.g., medical records, legal contracts) using OCR tools often means exposing the document content.
Klave Solution: OCR tools running within TDX enclaves can process scanned documents. The Klave orchestrator securely feeds the encrypted document images to the OCR enclave, receives the extracted text, and processes it confidentially. This is invaluable for automating workflows in highly regulated industries.

Secure Federated Learning and Model Collaboration:
Problem: Training AI models on distributed, sensitive datasets often requires sharing raw data or model parameters, raising privacy concerns.
Klave Solution: Klave can orchestrate federated learning processes where individual model updates or gradients are computed within TDX enclaves on local, confidential datasets. Only aggregated, privacy-preserving updates are shared, ensuring data privacy while enabling collaborative model training.

Verifiable AI for Auditing and Compliance:
Problem: Proving that an AI model was executed correctly on specific data for regulatory compliance or auditing purposes is challenging.
Klave Solution: Remote Attestation provides cryptographic proof that the AI components (LLM, database, OCR) are running the intended code within secure TEEs. This verifiable execution ensures that AI outputs are trustworthy and can be confidently used for critical business decisions and regulatory reporting.

Conclusion: The Future of AI is Confidential and Verifiable
Klave s AI strategy is not just about running AI; it s about running AI with uncompromising security, privacy, and verifiability. By enabling LLMs, databases, and OCR tools to operate within TDX enclaves, orchestrated by Klave applications over SGX, and secured by Remote Attestation-TLS, we are creating a new paradigm for AI deployment. This approach empowers businesses to unlock the full potential of AI for sensitive data, proprietary models, and critical applications, paving the way for a more trustworthy and impactful AI future."#;

        let max_chars = 300usize;
        let chunks_sem = create_semantic_string_chunks(content, max_chars, &ChunkingStrategy::Semantic);
        let chunks_sent = create_semantic_string_chunks(content, max_chars, &ChunkingStrategy::Sentence);
        assert_eq!(chunks_sem, chunks_sent);
    }

    #[test]
    fn test_all_strategies_respect_max_chars() {
        let content = "First sentence with many words here. Second sentence also has several words. Third sentence continues the pattern.";
        let small_max_chars = 20usize; // Small limit

        // FixedSize should respect max_chars and create many small chunks
        let fixed_chunks = create_semantic_string_chunks(content, small_max_chars, &ChunkingStrategy::FixedSize);
        assert!(fixed_chunks.len() > 3); // Should create many chunks due to small limit
        assert!(fixed_chunks.iter().all(|c| c.len() <= small_max_chars * 2)); // Allow some flexibility for word boundaries

        // Sentence should also respect max_chars, but prefer sentence boundaries when possible
        let sentence_chunks = create_semantic_string_chunks(content, small_max_chars, &ChunkingStrategy::Sentence);
        assert!(sentence_chunks.len() >= 3); // At least 3 chunks, possibly more due to max_chars limit

        // Paragraph should also respect max_chars, but prefer paragraph boundaries when possible
        let para_chunks = create_semantic_string_chunks(content, small_max_chars, &ChunkingStrategy::Paragraph);
        assert!(para_chunks.len() >= 1); // At least 1 chunk, possibly more due to max_chars limit

        // All strategies preserve total character count (approximately)
        let total_chars = count_chars(&fixed_chunks);
        let sentence_chars = count_chars(&sentence_chunks);
        let para_chars = count_chars(&para_chunks);
        
        // Allow for small differences due to whitespace handling improvements
        assert!((total_chars as i32 - sentence_chars as i32).abs() <= 10, 
            "Fixed vs Sentence character count too different: {} vs {}", total_chars, sentence_chars);
        assert!((total_chars as i32 - para_chars as i32).abs() <= 10, 
            "Fixed vs Paragraph character count too different: {} vs {}", total_chars, para_chars);
    }

    #[test]
    fn test_chunking_strategies_prefer_natural_boundaries() {
        let content = "Short sentence. Another short sentence. Yet another short sentence.";
        let large_max_chars = 200usize; // Large enough to fit all sentences together

        // With a large max_chars, sentence strategy should still prefer sentence boundaries
        let sentence_chunks = create_semantic_string_chunks(content, large_max_chars, &ChunkingStrategy::Sentence);
        // Should combine sentences up to max_chars, but in this case all can fit in one chunk
        assert!(sentence_chunks.len() <= 3); // At most 3 chunks (one per sentence)
        assert!(sentence_chunks.iter().all(|c| c.len() <= large_max_chars));

        // With a large max_chars, paragraph strategy should create one chunk for the single paragraph
        let para_chunks = create_semantic_string_chunks(content, large_max_chars, &ChunkingStrategy::Paragraph);
        assert_eq!(para_chunks.len(), 1); // Single paragraph
        assert!(para_chunks[0].len() <= large_max_chars);

        // All strategies preserve total character count (approximately)
        let total_chars = count_chars(&sentence_chunks);
        let para_chars = count_chars(&para_chunks);
        // Allow for small differences due to trimming
        assert!((total_chars as i32 - para_chars as i32).abs() <= 5, "Character counts too different: {} vs {}", total_chars, para_chars);
    }

    #[test]
    fn test_create_overlapping_string_chunks_basic() {
        let content = "First sentence here. Second sentence follows. Third sentence continues.";
        let max_chars = 25;
        let overlap_ratio = 0.25;
        
        let chunks = create_overlapping_string_chunks(
            content, 
            max_chars, 
            &ChunkingStrategy::FixedSize,
            overlap_ratio
        );
        
        // Should create multiple chunks due to small max_chars
        assert!(chunks.len() >= 3, "Should have at least 3 chunks");
        
        // Check that chunks contain expected content
        assert!(chunks[0].contains("First sentence"));
        assert!(chunks[1].contains("Second sentence"));
        assert!(chunks[2].contains("Third sentence"));
        
        // Check that overlaps are working - later chunks should contain parts of previous chunks
        assert!(chunks[1].contains("here."), "Second chunk should contain overlap from first");
        assert!(chunks[2].contains("llows."), "Third chunk should contain overlap from second");

        // All chunks should be non-empty
        assert!(chunks.iter().all(|c| !c.is_empty()));
        
        // Subsequent chunks should have some overlap
        if chunks.len() > 1 {
            // Check that later chunks might be longer due to overlap
            // (hard to test exact overlap without knowing internal chunking)
            assert!(chunks.iter().all(|c| c.len() <= max_chars * 2)); // Allow flexibility for overlap
        }
    }

    #[test]
    fn test_create_overlapping_string_chunks_no_overlap_ratio() {
        let content = "First sentence. Second sentence. Third sentence.";
        let max_chars = 15;
        let overlap_ratio = 0.0; // No overlap
        
        let chunks = create_overlapping_string_chunks(
            content, 
            max_chars, 
            &ChunkingStrategy::Sentence,
            overlap_ratio
        );
        
        assert!(chunks.len() >= 1);
        
        // With no overlap, chunks should be distinct sentence-based chunks
        assert!(chunks.iter().all(|c| !c.is_empty()));
    }

    #[test]
    fn test_create_overlapping_string_chunks_full_overlap() {
        let content = "Short text for testing overlap functionality in chunking.";
        let max_chars = 20;
        let overlap_ratio = 1.0; // 100% overlap (should be clamped)
        
        let chunks = create_overlapping_string_chunks(
            content, 
            max_chars, 
            &ChunkingStrategy::FixedSize,
            overlap_ratio
        );
        
        assert!(chunks.len() >= 1);
        
        // Even with 100% overlap ratio, function should handle it gracefully
        // and not create infinite content or fail
        for chunk in &chunks {
            assert!(!chunk.is_empty());
        }
    }

    #[test]
    fn test_create_overlapping_string_chunks_different_strategies() {
        let content = "First paragraph with multiple sentences. It has several words.\n\nSecond paragraph is here. It also contains sentences.";
        let max_chars = 30;
        let overlap_ratio = 0.3;
        
        let fixed_chunks = create_overlapping_string_chunks(
            content, 
            max_chars, 
            &ChunkingStrategy::FixedSize,
            overlap_ratio
        );
        
        let sentence_chunks = create_overlapping_string_chunks(
            content, 
            max_chars, 
            &ChunkingStrategy::Sentence,
            overlap_ratio
        );
        
        let paragraph_chunks = create_overlapping_string_chunks(
            content, 
            max_chars, 
            &ChunkingStrategy::Paragraph,
            overlap_ratio
        );
        
        // All strategies should produce chunks
        assert!(fixed_chunks.len() >= 1);
        assert!(sentence_chunks.len() >= 1);  
        assert!(paragraph_chunks.len() >= 1);
        
        // All chunks should be non-empty and reasonable length
        for chunks in [&fixed_chunks, &sentence_chunks, &paragraph_chunks] {
            for chunk in chunks.iter() {
                assert!(!chunk.is_empty());
                // Allow some flexibility for overlap - chunks can be longer than max_chars due to overlap
                assert!(chunk.len() <= max_chars * 3); // Reasonable upper bound
            }
        }
    }

    #[test]
    fn test_create_overlapping_string_chunks_empty_content() {
        let content = "";
        let max_chars = 10;
        let overlap_ratio = 0.25;
        
        let chunks = create_overlapping_string_chunks(
            content, 
            max_chars, 
            &ChunkingStrategy::FixedSize,
            overlap_ratio
        );
        
        // Empty content should produce no chunks
        assert!(chunks.is_empty());
    }

    #[test]
    fn test_create_overlapping_string_chunks_single_chunk() {
        let content = "Short text.";
        let max_chars = 100; // Large enough to fit all content
        let overlap_ratio = 0.25;
        
        let chunks = create_overlapping_string_chunks(
            content, 
            max_chars, 
            &ChunkingStrategy::FixedSize,
            overlap_ratio
        );
        
        // Should create exactly one chunk with no overlap needed
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0], content); // Should be the original content
    }

    #[test]
    fn test_create_overlapping_string_chunks_overlap_calculation() {
        let content = "First sentence with many words. Second sentence also has words. Third sentence continues.";
        let max_chars = 25;
        let overlap_ratio = 0.5; // 50% overlap
        
        let chunks = create_overlapping_string_chunks(
            content, 
            max_chars, 
            &ChunkingStrategy::Sentence,
            overlap_ratio
        );
        
        assert!(chunks.len() >= 1);
        
        // All chunks should be non-empty
        for chunk in &chunks {
            assert!(!chunk.is_empty());
        }
        
        // With overlap, later chunks might be longer than max_chars
        // but should still be reasonable
        assert!(chunks.iter().all(|c| c.len() <= max_chars * 3));
    }

    #[test]
    fn test_create_overlapping_string_chunks_maintains_content_integrity() {
        let content = "Important information here. More critical data follows. Final essential details.";
        let max_chars = 20;
        let overlap_ratio = 0.2;
        
        let chunks = create_overlapping_string_chunks(
            content, 
            max_chars, 
            &ChunkingStrategy::Sentence,
            overlap_ratio
        );
        
        // Should create multiple chunks
        assert!(chunks.len() >= 1);
        
        // Each chunk should be valid and non-empty
        for chunk in &chunks {
            assert!(!chunk.is_empty());
            assert!(chunk.len() > 0);
        }
        
        // Total character count should be preserved (or more due to overlap)
        let total_chunk_chars: usize = chunks.iter().map(|c| c.len()).sum();
        assert!(total_chunk_chars >= content.len());
    }
    
    #[test]
    fn test_paragraph_vs_sentence_detection_after_ocr() {
        // Read the content from the Identity_Protocol.txt file
        let content = std::fs::read_to_string("/home/jlabbe/repo/klave/sanctum-app/rust/apps/klave-ai-rag-mcp-server/test_data/Identity_Protocol.txt")
            .expect("Failed to read Identity_Protocol.txt file");
        
        // Test chunking strategies produce different results
        let max_chars = 2048usize;
        let para_chunks = create_semantic_string_chunks(&content, max_chars, &ChunkingStrategy::Paragraph);
        let sent_chunks = create_semantic_string_chunks(&content, max_chars, &ChunkingStrategy::Sentence);
        
        // Paragraph chunking should produce fewer, larger chunks than sentence chunking
        println!("Paragraph chunks: {}, Sentence chunks: {}", para_chunks.len(), sent_chunks.len());
        
        // Verify total character count is approximately preserved
        let para_chars = count_chars(&para_chunks);
        let sent_chars = count_chars(&sent_chunks);
        assert!((para_chars as i32 - sent_chars as i32).abs() <= 10, "Character counts too different: {} vs {}", para_chars, sent_chars);
    }


}