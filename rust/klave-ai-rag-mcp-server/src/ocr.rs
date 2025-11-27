use base64::{engine::general_purpose, Engine};
use serde_json;
use serde::{Deserialize, Serialize};
use klave;
use http::{Request, Method};

use crate::db_rag;

pub(crate) const OCR_CLIENT_TABLE: &str = "JL_OCRClientTable";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateInput {
    pub host: String,
    pub user: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadInput {
    pub ocr_id: String,
    pub file_data: Vec<u8>,
    pub filename: String,
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteInput {
    pub ocr_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clients {
    pub(crate) clients: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrResponse {
    pub char_count: u32,
    pub file_type: String,
    pub file_type_display: String,
    pub filename: String,
    pub markdown: String,
    pub success: bool,
    pub text: String,
    pub word_count: u32,
}

impl Clients {
    pub fn new() -> Self {
        Self {
            clients: Vec::new(),
        }
    }

    pub fn load() -> Result<Clients, Box<dyn std::error::Error>> {
        match klave::ledger::get_table(OCR_CLIENT_TABLE).get("ALL") {
            Ok(v) => {
                let clients: Clients = match serde_json::from_slice(&v) {
                    Ok(w) => w,
                    Err(e) => {
                        klave::notifier::send_string(&format!("ERROR: failed to parse client list: {}", e));
                        return Err(e.into());
                    }
                };
                Ok(clients)
            },
            Err(e) => {
                Err(e.into())
            }
        }
    }

    fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let serialized_clients = match serde_json::to_string(&self) {
            Ok(s) => s,
            Err(e) => {
                klave::notifier::send_string(&format!("ERROR: failed to serialize ocr Clients: {}", e));
                return Err(e.into());
            }
        };
        klave::ledger::get_table(OCR_CLIENT_TABLE).set(&"ALL", &serialized_clients.as_bytes())
    }

    pub fn add(&mut self, host: &str, user: Option<&str>, password: Option<&str>) -> Result<String, Box<dyn std::error::Error>> {
        let ocr_id = match self.exists(&host, user, password) {
            Ok(id) => id,
            Err(_) => String::new(),
        };

        if ocr_id.is_empty() {
            let client = Client::new(
                &host,
                user,
                password
            );
            client.save()?;
            self.clients.push(client.ocr_id.clone());
            self.save()?;
            Ok(client.ocr_id)
        } else {
            Ok(ocr_id)
        }
    }

    pub fn exists(&self, host: &str, user: Option<&str>, password: Option<&str>) -> Result<String, Box<dyn std::error::Error>> {
        for ocr_id in self.clients.iter() {
            if let Ok(client) = Client::load(ocr_id.to_string()) {
                if client.host == host && client.user.as_deref() == user && client.password.as_deref() == password {
                    return Ok(ocr_id.to_string());
                }
            }
        }
        Err("OCR client does not exist".into())
    }

    pub fn delete(&mut self, ocr_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(pos) = self.clients.iter().position(|x| x == ocr_id) {
            self.clients.remove(pos);
            klave::ledger::get_table(OCR_CLIENT_TABLE).remove(ocr_id)?;
            self.save()?;
            Ok(())
        } else {
            Err("OCR ID not found".into())
        }
    }

    pub fn list(&self) -> Result<Vec<Client>, Box<dyn std::error::Error>> {
        let mut clients = Vec::new();
        for ocr_id in &self.clients {
            match Client::load(ocr_id.to_string()) {
                Ok(client) => clients.push(client),
                Err(e) => {
                    klave::notifier::send_string(&format!("Failed to load client {}: {}", ocr_id, e));
                }
            }
        }
        Ok(clients)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Client {
    ocr_id: String,
    host: String,
    user: Option<String>,
    password: Option<String>,
}

impl Client {

    pub fn new(
        host: &str,
        user: Option<&str>,
        password: Option<&str>
    ) -> Self {
        let ocr_id = match klave::crypto::random::get_random_bytes(64).map(|x| hex::encode(x)) {
            Ok(id) => id,
            Err(e) => {
                klave::notifier::send_string(&format!("Failed to generate OCR ID: {}", e));
                String::new()
            }
        };
        Self {
            ocr_id,
            host: host.to_string(),
            user: user.map(|s| s.to_string()),
            password: password.map(|s| s.to_string()),
        }
    }

    pub fn load(ocr_id: String) -> Result<Client, Box<dyn std::error::Error>> {
        match klave::ledger::get_table(OCR_CLIENT_TABLE).get(&ocr_id) {
            Ok(v) => {
                let ocr_client: Client = match serde_json::from_slice(&v) {
                    Ok(w) => w,
                    Err(e) => {
                        klave::notifier::send_string(&format!("ERROR: failed to deserialize OCR Client: {}", e));
                        return Err(e.into());
                    }
                };
                Ok(ocr_client)
            },
            Err(e) => Err(e.into())
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Serialize the Client instance to JSON
        let serialized = serde_json::to_string(self)?;

        // Store the serialized data in the ledger
        klave::ledger::get_table(OCR_CLIENT_TABLE).set(&self.ocr_id, serialized.as_bytes())?;

        Ok(())
    }

    pub fn upload(&self, upload_input: &UploadInput) -> Result<OcrResponse, Box<dyn std::error::Error>> {
        let boundary = self.generate_boundary();
        
        // If file_data is base64 encoded, decode it first to get actual size
        // Try to decode as base64 to get the real file size
        let actual_file_size = if let Ok(decoded_str) = std::str::from_utf8(&upload_input.file_data) {
            // If it's valid UTF-8, try to decode as base64
            if let Ok(decoded_data) = general_purpose::STANDARD.decode(decoded_str) {
                decoded_data.len()
            } else {
                // Not base64, use raw size
                upload_input.file_data.len()
            }
        } else {
            // Not UTF-8, assume it's already binary data
            upload_input.file_data.len()
        };
        
        let multipart_body = self.build_multipart_body(&upload_input.file_data, &upload_input.filename, &boundary)?;

        // Only add Expect: 100-continue for large requests (> 1MB)
        const EXPECT_100_CONTINUE_THRESHOLD: usize = 1024 * 1024; // 1MB
        let mut request_builder = Request::builder()
            .method(Method::POST)
            .uri(format!("{}/upload", self.host))
            .header("Content-Type", format!("multipart/form-data; boundary={}", boundary))
            .header("Host", &self.host);

        if actual_file_size > EXPECT_100_CONTINUE_THRESHOLD {
            request_builder = request_builder.header("Expect", "100-continue");
        }

        let request = request_builder.body(multipart_body)?;
        
        match klave::https::request(&request) {
            Ok(response) => {
                let response_body = response.body();
                let ocr_response = match serde_json::from_str::<OcrResponse>(response_body) {
                    Ok(res) => res,
                    Err(e) => {
                        klave::notifier::send_string(&format!("Failed to parse upload result: {}, {}", e, response_body));
                        return Err(e.into());
                    }
                };
                Ok(ocr_response)
            },
            Err(err) => {
                klave::notifier::send_string(&format!("Upload failed: {}", err));
                Err(err.into())
            }
        }
    }

    fn generate_boundary(&self) -> String {
        match klave::crypto::random::get_random_bytes(16) {
            Ok(bytes) => format!("----formdata-klave-{}", hex::encode(bytes)),
            Err(_) => "----formdata-klave-boundary".to_string()
        }
    }

    fn build_multipart_body(&self, file_data: &[u8], filename: &str, boundary: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut body = Vec::new();
        
        // Decode base64 data if needed
        let actual_file_data = if let Ok(data_str) = std::str::from_utf8(file_data) {
            // If it's valid UTF-8, try to decode as base64
            if let Ok(decoded_data) = general_purpose::STANDARD.decode(data_str) {
                decoded_data
            } else {
                // Not base64, use as-is
                file_data.to_vec()
            }
        } else {
            // Not UTF-8, assume it's already binary data
            file_data.to_vec()
        };
        
        // Start boundary
        body.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
        
        // Content-Disposition header
        body.extend_from_slice(format!("Content-Disposition: form-data; name=\"file\"; filename=\"{}\"\r\n", filename).as_bytes());
        
        // Content-Type header (use provided or default)
        let content_type = "application/octet-stream";  // Or derive from filename/extension
        body.extend_from_slice(format!("Content-Type: {}\r\n\r\n", content_type).as_bytes());
        
        // Raw binary file data (now properly decoded)
        body.extend_from_slice(&actual_file_data);
        
        // End boundary
        body.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());
        
        Ok(body)
    }
}

// Helper function for OCR processing
pub(crate) fn perform_ocr_processing(input: &db_rag::AddDocumentInput) -> Result<String, String> {
    // Validate OCR requirements
    let ocr_id = input.ocr_id.as_ref()
        .ok_or_else(|| "OCR ID required for OCR processing".to_string())?;
    
    // Decode base64 image data from document.content
    let image_data = general_purpose::STANDARD.decode(&input.document.content)
        .map_err(|err| format!("Failed to decode base64 image data: {}", err))?;

    // Load OCR client
    let client = Client::load(ocr_id.clone())
        .map_err(|err| format!("Failed to load OCR client: {}", err))?;

    // Prepare OCR upload input
    let ocr_input = UploadInput {
        ocr_id: ocr_id.clone(),
        file_data: image_data,
        filename: input.document.url.clone(),
        content_type: Some(input.document.content_type.clone()),
    };

    // Perform OCR upload and extract text
    let ocr_response = client.upload(&ocr_input)
        .map_err(|err| format!("OCR upload failed: {}", err))?;

    // Return extracted text from OCR response
    Ok(ocr_response.text)
}
