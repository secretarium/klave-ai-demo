use klave::attestation::{Quote3, Quote4};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap};
use base64::{engine::general_purpose, Engine};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AttestationType {
    Sgx,
    Tdx,
    Nvidia,
}

impl AttestationType {
    pub fn from_string(s: &str) -> Result<Self, String> {
        match s {
            "Sgx" => Ok(AttestationType::Sgx),
            "Tdx" => Ok(AttestationType::Tdx),
            "Nvidia" => Ok(AttestationType::Nvidia),
            _ => Err(format!("Invalid attestation type: {}", s)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SgxAttestation {
    pub id: String, // Unique identifier for this attestation
    pub attestation_type: AttestationType,
    pub description: String, // Human-readable description of the attestation
    pub quote: Quote3, // TEE measurement hash
    pub child_ids: Vec<String>,    // References to child attestation IDs
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TdxAttestation {
    pub id: String, // Unique identifier for this attestation
    pub attestation_type: AttestationType,
    pub description: String, // Human-readable description of the attestation
    pub quote: Quote4, // TEE measurement hash
    pub child_ids: Vec<String>,    // References to child attestation IDs
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NvidiaAttestation {
    pub id: String, // Unique identifier for this attestation
    pub attestation_type: AttestationType,
    pub description: String, // Human-readable description of the attestation
    // For now, using Quote3 structure - this will be updated when NVIDIA attestation spec is finalized
    pub quote: Quote3, // TEE measurement hash (placeholder structure)
    pub child_ids: Vec<String>,    // References to child attestation IDs
}

/// Tree structure for attestations that includes full child objects
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AttestationTreeNode {
    pub attestation: Option<Attestation>,
    pub children: Vec<AttestationTreeNode>,
}

impl AttestationTreeNode {
    /// Create a new empty AttestationTreeNode (with dummy attestation)
    pub fn new() -> Self {
        // You may want to adjust this to fit your use case.
        // Here, we use a default SGX attestation with empty fields.
        AttestationTreeNode {
            attestation: None,
            children: Vec::new(),
        }
    }
}

impl AttestationTreeNode {
    /// Get the attestation in this node
    pub fn get_attestation(&self) -> &Option<Attestation> {
        &self.attestation
    }
    
    /// Get the children of this node
    pub fn get_children(&self) -> &Vec<AttestationTreeNode> {
        &self.children
    }    
}

//Object Attestation should encompass SGX, TDX, and NVIDIA attestations
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Attestation {
    Sgx(SgxAttestation),
    Tdx(TdxAttestation),
    Nvidia(NvidiaAttestation),
}

impl Attestation {
    /// Generate a unique ID for this attestation
    pub fn generate_id(&self, prefix: &str) -> String {
        format!("{}_{}", prefix, crate::utils::generate_uuid())
    }
    
    /// Get the attestation ID
    pub fn get_id(&self) -> &str {
        match self {
            Attestation::Sgx(sgx_att) => &sgx_att.id,
            Attestation::Tdx(tdx_att) => &tdx_att.id,
            Attestation::Nvidia(nvidia_att) => &nvidia_att.id,
        }
    }

    /// Get the attestation description
    pub fn get_description(&self) -> &str {
        match self {
            Attestation::Sgx(sgx_att) => &sgx_att.description,
            Attestation::Tdx(tdx_att) => &tdx_att.description,
            Attestation::Nvidia(nvidia_att) => &nvidia_att.description,
        }
    }

    /// Get the attestation type
    pub fn get_type(&self) -> AttestationType {
        match self {
            Attestation::Sgx(sgx_att) => sgx_att.attestation_type.clone(),
            Attestation::Tdx(tdx_att) => tdx_att.attestation_type.clone(),
            Attestation::Nvidia(nvidia_att) => nvidia_att.attestation_type.clone(),
        }
    }
    
    /// Get references to child attestation IDs
    pub fn get_children(&self) -> &Vec<String> {
        match self {
            Attestation::Sgx(sgx_att) => &sgx_att.child_ids,
            Attestation::Tdx(tdx_att) => &tdx_att.child_ids,
            Attestation::Nvidia(nvidia_att) => &nvidia_att.child_ids,
        }
    }
    
    /// Get mutable references to child attestation IDs
    pub fn get_children_mut(&mut self) -> &mut Vec<String> {
        match self {
            Attestation::Sgx(sgx_att) => &mut sgx_att.child_ids,
            Attestation::Tdx(tdx_att) => &mut tdx_att.child_ids,
            Attestation::Nvidia(nvidia_att) => &mut nvidia_att.child_ids,
        }
    }
    
    /// Add a child attestation ID
    pub fn add_child(&mut self, child_id: String) {
        self.get_children_mut().push(child_id);
    }
    
    /// Create a new SGX attestation
    pub fn new_sgx(quote: Quote3, description: String) -> Self {
        let attestation_id = crate::utils::generate_uuid();
        Attestation::Sgx(SgxAttestation {
            id: attestation_id,
            attestation_type: AttestationType::Sgx,
            description,
            quote,
            child_ids: Vec::new(),
        })
    }
    
    /// Create a new TDX attestation
    pub fn new_tdx(quote: Quote4, description: String) -> Self {
        let attestation_id = crate::utils::generate_uuid();
        Attestation::Tdx(TdxAttestation {
            id: attestation_id,
            attestation_type: AttestationType::Tdx,
            description,
            quote,
            child_ids: Vec::new(),
        })
    }
    
    /// Create a new NVIDIA attestation (placeholder implementation)
    pub fn new_nvidia(quote: Quote3, description: String) -> Self {
        let attestation_id = crate::utils::generate_uuid();
        Attestation::Nvidia(NvidiaAttestation {
            id: attestation_id,
            attestation_type: AttestationType::Nvidia,
            description,
            quote, // Using Quote3 as placeholder
            child_ids: Vec::new(),
        })
    }
}


// Input structures for Guest API methods
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttestationAddInput {
    pub description: String,
    #[serde(rename = "type")]
    pub parent_id: Option<String>, // ID of parent attestation (optional - if None, becomes child of client)
    pub attestation: Attestation, // The entity this attestation is for (server_id, module_id, etc.)
}

// Input structures for Guest API methods
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttestationRemoveInput {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttestationManager {
    pub root: Option<Attestation>,
    pub list: HashMap<String, Attestation>,
}

impl AttestationManager {
    pub fn new() -> Self {
        Self {
            root: None,
            list: HashMap::new(),
        }
    }

    /// Generate a root attestation (using SGX by default)
    pub fn generate_root_attestation(&mut self) -> Result<Attestation, String> {
        // Create a minimal Quote3 manually for test mode to avoid random bytes generation
        use klave::attestation::{Quote3Header, ReportBody, QuoteAttributes};
        let quote = Quote3 {
            header: Quote3Header {
                version: 0,
                att_key_type: 0,
                att_key_data_0: 0,
                qe_svn: 0,
                pce_svn: 0,
                vendor_id: vec![],
                user_data: vec![],
            },
            report_body: ReportBody {
                cpu_svn: vec![],
                misc_select: 0,
                reserved1: vec![],
                isv_ext_prod_id: vec![],
                attributes: QuoteAttributes { flags: 0, xfrm: 0 },
                mr_enclave: vec![0; 32], // Fixed size instead of random
                reserved2: vec![],
                mr_signer: vec![0; 32], // Fixed size instead of random
                reserved3: vec![],
                config_id: vec![],
                isv_prod_id: 0,
                isv_svn: 0,
                config_svn: 0,
                reserved4: vec![],
                isv_family_id: vec![],
                report_data: vec![],
            },
            signature_data: vec![],
        };

        let attestation = Attestation::new_sgx(quote, "Root attestation for MCP session".to_string());
        self.root = Some(attestation.clone());
        self.list.insert(attestation.get_id().to_string(), attestation.clone());
        self.save()?;
        Ok(attestation)
    }

    /// Get all attestations as a tree structure starting from the client
    pub fn get_attestation_tree(&self) -> AttestationTreeNode {
        if let Some(root_att) = &self.root {
            // Clone the root attestation and build its full tree
            return self.build_attestation_tree(root_att);
        }        
        AttestationTreeNode::new()
    }

    /// Recursively build the full attestation tree starting from a given attestation
    fn build_attestation_tree(&self, attestation: &Attestation) -> AttestationTreeNode {
        let mut att_clone = attestation.clone();
        
        // Get all attestation IDs to look up
        let all_attestations = &self.list;

        // Replace child IDs with full child attestations
        let child_ids = att_clone.get_children().clone();
        att_clone.get_children_mut().clear(); // Clear IDs, we'll replace with full objects
        
        // Build child nodes
        let mut children = Vec::new();
        for child_id in &child_ids {
            if let Some(child_att) = all_attestations.get(child_id) {
                let child_node = self.build_attestation_tree(child_att);
                children.push(child_node);
            }
        }
        
        AttestationTreeNode {
            attestation: Some(att_clone),
            children,
        }
    }

    /// Add a new attestation with specified type, description, and parent
    pub fn add_attestation(&mut self, attestation: &Attestation, parent_id: Option<String>) -> Result<(), String> {
        if attestation.get_id().is_empty() {
            return Err("Entity ID cannot be empty".to_string());
        }

        // Ensure we have a root attestation
        if self.root.is_none() {
            let _ = self.generate_root_attestation()?;
        }

        // Determine the parent attestation
        let parent_attestation_id = if let Some(parent_id) = parent_id {
            // Verify the parent exists
            let all_attestations = self.list.clone();
            if !all_attestations.contains_key(&parent_id) {
                return Err(format!("Parent attestation with ID '{}' not found", parent_id));
            }
            parent_id
        } else {
            // Default to root attestation as parent
            self.root.as_ref().unwrap().get_id().to_string()
        };

        // Add the new attestation as a child of the parent
        let new_attestation_id = attestation.get_id().to_string();
        let new_attestation = attestation.clone();

        // Check if this attestation is already in the parent's children
        if let Some(root) = &mut self.root {
            if root.get_id() == parent_attestation_id {
                // Add the new attestation ID to the root's children
                if !root.get_children().contains(&new_attestation_id) {
                    root.add_child(new_attestation_id.clone());
                }
            }
        }
        
        // Also check in the list for non-root parents
        for (_id, parent_att) in self.list.iter_mut() {
            if parent_att.get_id() == parent_attestation_id {
                // Add the new attestation ID to the parent's children
                if !parent_att.get_children().contains(&new_attestation_id) {
                    parent_att.add_child(new_attestation_id.clone());
                }
                break;
            }
        }
        
        // Store the new attestation in the list if it is not already present
        if !self.list.contains_key(&new_attestation_id) {
            self.list.insert(new_attestation_id.clone(), new_attestation);
        }

        self.save()?;
        Ok(())
    }

    /// Remove an attestation by ID
    pub fn remove_attestation(&mut self, attestation_id: &str) -> Result<(), String> {
        // Ensure we have a root attestation
        if self.root.is_none() {
            return Err("No attestations available to remove".to_string());
        }

        // Remove all child attestations recursively
        let mut to_remove = vec![attestation_id.to_string()];
        while let Some(current_id) = to_remove.pop() {
            if let Some(current_att) = self.list.remove(&current_id) {
                // Queue up child IDs for removal
                for child_id in current_att.get_children() {
                    to_remove.push(child_id.clone());
                }
            }
        }

        // Remove references to this attestation from any parent's children
        for (_id, parent_att) in self.list.iter_mut() {
            parent_att.get_children_mut().retain(|child_id| child_id != attestation_id);
        }

        self.save()?;
        Ok(())
    }

    /// Save the attestation manager state to the ledger
    pub fn save(&self) -> Result<(), String> {
        // In test mode, skip the actual ledger save operation
        if cfg!(test) {
            // In tests, we just validate that serialization works
            let _data = serde_json::to_vec(self)
                .map_err(|e| format!("Failed to serialize attestation manager: {}", e))?;
            return Ok(());
        }
        
        let data = serde_json::to_vec(self)
            .map_err(|e| format!("Failed to serialize attestation manager: {}", e))?;
        
        klave::ledger::get_table("mcp_attestations").set("ALL", &data)
            .map_err(|e| format!("Failed to write attestations to ledger: {}", e))
    }

    /// Load the attestation manager state from the ledger
    pub fn load() -> Result<Self, String> {
        // In test mode, always return a new instance
        if cfg!(test) {
            return Ok(Self::new());
        }
        
        match klave::ledger::get_table("mcp_attestations").get("ALL") {
            Ok(data) => {
                if !data.is_empty() {
                    serde_json::from_slice(&data)
                        .map_err(|e| format!("Failed to deserialize attestation manager: {}", e))
                } else {
                    Ok(Self::new())
                }
            }
            Err(_) => Ok(Self::new()),
        }
    }

    /// Load existing attestation manager or create a new one, ensuring it's properly initialized
    pub fn load_or_new() -> Result<Self, String> {
        let mut manager = Self::load()?;
        
        // Ensure we have a root attestation
        if manager.root.is_none() {
            let _ = manager.generate_root_attestation()?;
        }
        
        Ok(manager)
    }
}

/// Structure to match the JSON format from the test data (used only for parsing)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComponentNode {
    #[serde(rename = "componentName")]
    pub component_name: String,
    pub description: String,
    pub quote: Option<serde_json::Value>, // Using generic JSON value to handle both Quote3 and Quote4
    #[serde(rename = "childComponent")]
    pub child_component: Vec<ComponentNode>,
}

impl ComponentNode {
    /// Get the description
    pub fn get_description(&self) -> &str {
        &self.description
    }

    /// Get the children
    pub fn get_children(&self) -> &Vec<ComponentNode> {
        &self.child_component
    }
}

/// Helper function to decode base64 string to Vec<u8>
fn decode_base64_string(s: &str) -> Result<Vec<u8>, String> {
    use base64::{engine::general_purpose, Engine};
    general_purpose::STANDARD.decode(s)
        .map_err(|e| format!("Failed to decode base64: {}", e))
}

/// Helper function to create a Quote3 from JSON with base64 fields
fn create_quote3_from_json(quote_json: &serde_json::Value) -> Result<Quote3, String> {
    use klave::attestation::{Quote3Header, ReportBody, QuoteAttributes};
    
    // Create Quote3 manually without calling default() to avoid random bytes generation
    let mut quote3 = Quote3 {
        header: Quote3Header {
            version: 0,
            att_key_type: 0,
            att_key_data_0: 0,
            qe_svn: 0,
            pce_svn: 0,
            vendor_id: vec![],
            user_data: vec![],
        },
        report_body: ReportBody {
            cpu_svn: vec![],
            misc_select: 0,
            reserved1: vec![],
            isv_ext_prod_id: vec![],
            attributes: QuoteAttributes { flags: 0, xfrm: 0 },
            mr_enclave: vec![0; 32], // Fixed size instead of random
            reserved2: vec![],
            mr_signer: vec![0; 32], // Fixed size instead of random
            reserved3: vec![],
            config_id: vec![],
            isv_prod_id: 0,
            isv_svn: 0,
            config_svn: 0,
            reserved4: vec![],
            isv_family_id: vec![],
            report_data: vec![],
        },
        signature_data: vec![],
    };
    
    // Parse header if available
    if let Some(header) = quote_json.get("header") {
        if let Some(version) = header.get("version").and_then(|v| v.as_u64()) {
            quote3.header.version = version as u16;
        }
        if let Some(att_key_type) = header.get("att_key_type").and_then(|v| v.as_u64()) {
            quote3.header.att_key_type = att_key_type as u16;
        }
        if let Some(vendor_id) = header.get("vendor_id").and_then(|v| v.as_str()) {
            quote3.header.vendor_id = decode_base64_string(vendor_id).unwrap_or_default();
        }
        if let Some(user_data) = header.get("user_data").and_then(|v| v.as_str()) {
            quote3.header.user_data = decode_base64_string(user_data).unwrap_or_default();
        }
    }
    
    // Parse report_body if available
    if let Some(report_body) = quote_json.get("report_body") {
        if let Some(mr_enclave) = report_body.get("mr_enclave").and_then(|v| v.as_str()) {
            quote3.report_body.mr_enclave = decode_base64_string(mr_enclave).unwrap_or_default();
        }
        if let Some(mr_signer) = report_body.get("mr_signer").and_then(|v| v.as_str()) {
            quote3.report_body.mr_signer = decode_base64_string(mr_signer).unwrap_or_default();
        }
        if let Some(report_data) = report_body.get("report_data").and_then(|v| v.as_str()) {
            quote3.report_body.report_data = decode_base64_string(report_data).unwrap_or_default();
        }
    }
    
    // Parse signature_data if available
    if let Some(signature_data) = quote_json.get("signature_data").and_then(|v| v.as_str()) {
        quote3.signature_data = decode_base64_string(signature_data).unwrap_or_default();
    }
    
    Ok(quote3)
}

/// Helper function to create a Quote4 from JSON with base64 fields  
fn create_quote4_from_json(quote_json: &serde_json::Value) -> Result<Quote4, String> {
    use klave::attestation::{Quote4Header, Report2Body};
    
    // Create Quote4 manually without calling default() to avoid random bytes generation
    let mut quote4 = Quote4 {
        header: Quote4Header {
            version: 0,
            att_key_type: 0,
            tee_type: 0,
            reserved: 0,
            vendor_id: vec![],
            user_data: vec![],
        },
        report_body: Report2Body {
            tee_tcb_svn: vec![],
            mr_seam: vec![],
            mr_signer_seam: vec![0; 32], // Fixed size instead of random
            seam_attributes: vec![],
            td_attributes: vec![],
            xfam: vec![],
            mr_td: vec![0; 32], // Fixed size instead of random
            mr_config_id: vec![],
            mr_owner: vec![],
            mr_owner_config: vec![],
            rt_mr: vec![],
            report_data: vec![],
        },
        signature_data: vec![],
    };
    
    // Parse header if available
    if let Some(header) = quote_json.get("header") {
        if let Some(version) = header.get("version").and_then(|v| v.as_u64()) {
            quote4.header.version = version as u16;
        }
        if let Some(att_key_type) = header.get("att_key_type").and_then(|v| v.as_u64()) {
            quote4.header.att_key_type = att_key_type as u16;
        }
        if let Some(vendor_id) = header.get("vendor_id").and_then(|v| v.as_str()) {
            quote4.header.vendor_id = decode_base64_string(vendor_id).unwrap_or_default();
        }
        if let Some(user_data) = header.get("user_data").and_then(|v| v.as_str()) {
            quote4.header.user_data = decode_base64_string(user_data).unwrap_or_default();
        }
    }
    
    // Parse report_body if available
    if let Some(report_body) = quote_json.get("report_body") {
        if let Some(mr_td) = report_body.get("mr_td").and_then(|v| v.as_str()) {
            quote4.report_body.mr_td = decode_base64_string(mr_td).unwrap_or_default();
        }
        if let Some(report_data) = report_body.get("report_data").and_then(|v| v.as_str()) {
            quote4.report_body.report_data = decode_base64_string(report_data).unwrap_or_default();
        }
    }
    
    // Parse signature_data if available
    if let Some(signature_data) = quote_json.get("signature_data").and_then(|v| v.as_str()) {
        quote4.signature_data = decode_base64_string(signature_data).unwrap_or_default();
    }
    
    Ok(quote4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use klave::attestation::{Quote3, Quote4};

    #[test]
    fn test_attestation_tree_from_json() {
        // Load the JSON test data using ComponentNode (just for parsing)
        let json_path = "test_data/attestation_tree.json";
        let json_content = fs::read_to_string(json_path)
            .expect("Failed to read attestation tree JSON file");
        
        // Parse the JSON into our ComponentNode structure (just for data extraction)
        let root_component: ComponentNode = serde_json::from_str(&json_content)
            .expect("Failed to parse JSON into ComponentNode");

        // Create an AttestationManager and generate the root attestation
        let mut manager = AttestationManager::new();
        let _root_attestation = manager.generate_root_attestation()
            .expect("Failed to generate root attestation");

        // Replace the root attestation with the one from JSON data
        let json_root_attestation = create_attestation_from_component(&root_component)
            .expect("Failed to create root attestation from JSON");
        
        // Update the root and list with the JSON root
        let json_root_id = json_root_attestation.get_id().to_string();
        manager.root = Some(json_root_attestation.clone());
        manager.list.insert(json_root_id.clone(), json_root_attestation);

        // Now add all the child components using the add_attestation method
        for child_component in root_component.get_children() {
            build_attestation_tree_using_add_method(&mut manager, child_component, Some(json_root_id.clone()))
                .expect("Failed to build child attestation");
        }

        // Verify the attestation tree was built correctly
        assert!(manager.root.is_some());
        assert!(!manager.list.is_empty());

        // Get and print the attestation tree
        let tree = manager.get_attestation_tree();
        println!("\n=== Attestation Tree Structure ===");
        print_attestation_tree(&tree, 0);
        println!("=== Total attestations in manager: {} ===\n", manager.list.len());

        // Verify the root attestation
        if let Some(root_attestation) = &manager.root {
            assert_eq!(root_attestation.get_description(), "Main inference AI agent running within Intel SGX");
            
            // Verify it has children (this confirms add_attestation is working)
            assert!(!root_attestation.get_children().is_empty());
            assert_eq!(root_attestation.get_children().len(), 3); // Should have 3 direct children
        }

        // Verify specific attestations exist in the manager
        let attestation_names = manager.list.values()
            .map(|att| att.get_description())
            .collect::<Vec<_>>();

        let expected_descriptions = vec![
            "Main inference AI agent running within Intel SGX",
            "GPT-OSS inference engine running within TDX", 
            "PipeDream external MCP server",
            "RAG Agent running within SGX",
            "QWEN-3 inference engine running within TDX",
            "OCR service running within TDX",
            "PGSQL DB running within TDX"
        ];

        for expected_desc in expected_descriptions {
            assert!(attestation_names.iter().any(|desc| desc.contains(&expected_desc.split(" ").take(3).collect::<Vec<_>>().join(" "))),
                "Could not find attestation with description containing: {}", expected_desc);
        }
    }

    /// Helper function to recursively build attestation tree using add_attestation method
    fn build_attestation_tree_using_add_method(
        manager: &mut AttestationManager, 
        component: &ComponentNode, 
        parent_id: Option<String>
    ) -> Result<String, String> {
        // Create an attestation based on the component data
        let attestation = create_attestation_from_component(component)?;
        let attestation_id = attestation.get_id().to_string();

        // Use the add_attestation method to properly add the attestation
        manager.add_attestation(&attestation, parent_id.clone())?;

        // Recursively add child components
        for child_component in component.get_children() {
            build_attestation_tree_using_add_method(manager, child_component, Some(attestation_id.clone()))?;
        }

        Ok(attestation_id)
    }

    /// Helper function to create an Attestation object from ComponentNode data
    fn create_attestation_from_component(component: &ComponentNode) -> Result<Attestation, String> {
        let description = component.get_description().to_string();

        // Check if the component has a quote to determine the attestation type
        if let Some(quote_value) = &component.quote {
            // Parse the quote to determine if it's V3 (SGX) or V4 (TDX)
            if let Some(version) = quote_value.get("version") {
                match version.as_str() {
                    Some("V3") => {
                        // Create SGX attestation with Quote3 parsed from JSON
                        let quote3 = create_quote3_from_json(quote_value)?;
                        Ok(Attestation::new_sgx(quote3, description))
                    },
                    Some("V4") => {
                        // Create TDX attestation with Quote4 parsed from JSON
                        let quote4 = create_quote4_from_json(quote_value)?;
                        Ok(Attestation::new_tdx(quote4, description))
                    },
                    _ => {
                        return Err(format!("Unknown quote version: {:?}", version));
                    }
                }
            } else {
                return Err("Quote missing version field".to_string());
            }
        } else {
            // No quote - create a default SGX attestation (for components like PipeDream MCP Server)
            // Create a minimal Quote3 manually to avoid random bytes generation
            use klave::attestation::{Quote3Header, ReportBody, QuoteAttributes};
            let default_quote = Quote3 {
                header: Quote3Header {
                    version: 0,
                    att_key_type: 0,
                    att_key_data_0: 0,
                    qe_svn: 0,
                    pce_svn: 0,
                    vendor_id: vec![],
                    user_data: vec![],
                },
                report_body: ReportBody {
                    cpu_svn: vec![],
                    misc_select: 0,
                    reserved1: vec![],
                    isv_ext_prod_id: vec![],
                    attributes: QuoteAttributes { flags: 0, xfrm: 0 },
                    mr_enclave: vec![0; 32],
                    reserved2: vec![],
                    mr_signer: vec![0; 32],
                    reserved3: vec![],
                    config_id: vec![],
                    isv_prod_id: 0,
                    isv_svn: 0,
                    config_svn: 0,
                    reserved4: vec![],
                    isv_family_id: vec![],
                    report_data: vec![],
                },
                signature_data: vec![],
            };
            Ok(Attestation::new_sgx(default_quote, description))
        }
    }

    /// Helper function to print the attestation tree structure
    fn print_attestation_tree(node: &AttestationTreeNode, indent: usize) {
        let prefix = "  ".repeat(indent);
        
        if let Some(attestation) = &node.attestation {
            println!("{}Attestation: {}", prefix, attestation.get_description());
            println!("{}  ID: {}", prefix, attestation.get_id());
            println!("{}  Type: {:?}", prefix, attestation.get_type());
            println!("{}  Children count: {}", prefix, node.children.len());
            
            // Print children
            for child in &node.children {
                print_attestation_tree(child, indent + 1);
            }
        } else {
            println!("{}Empty node", prefix);
        }
    }

    #[test]
    fn test_attestation_manager_basic_functionality() {
        let mut manager = AttestationManager::new();
        
        // Test initial state
        assert!(manager.root.is_none());
        assert!(manager.list.is_empty());

        // Test generating root attestation
        let root_attestation = manager.generate_root_attestation().unwrap();
        assert!(manager.root.is_some());
        assert_eq!(manager.list.len(), 1);
        assert_eq!(root_attestation.get_description(), "Root attestation for MCP session");

        // Test getting attestation tree
        let tree = manager.get_attestation_tree();
        assert!(tree.attestation.is_some());
    }
}
