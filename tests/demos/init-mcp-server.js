import dotenv from 'dotenv';
import fs from 'fs';
import { readdirSync, readFileSync, statSync } from 'fs';
import { join, extname } from 'path';
import https from 'https';
import express from 'express';
import bodyParser from 'body-parser';
import path from 'path';
import { fileURLToPath } from 'url';
import multer from 'multer';
import { fqdn, klaveCloseConnection, klaveOpenConnection, TEST_CONFIGURATION } from '../common/config.js';
import { checkFqdnAvailability } from '../common/utils/deployment.js';
import { 
    withConnectionTx, 
    withConnectionQuery,
} from '../common/platform/sdk.js';

const upload = multer({ dest: '/tmp/uploads' });
const __dirname = path.dirname(fileURLToPath(import.meta.url));
dotenv.config({ path: path.join(__dirname, '.env') });

// Qwen3 8B model configuration for embeddings (efficient and effective)
const QWEN3_8B_MODEL_CONFIG = {
    name: "Qwen3-Embedding-8B",
    metadata: {
        type: "Model",
        local_path: process.env.NVIDIA_EMBD_MODEL_NAME,
        url: process.env.NVIDIA_EMBD_MODEL_NAME,
        description: {
            brief: "Powerful, efficient 8 billion parameter open-source embedding model.",
            task: "embeddings"
        },
        format: "Gguf",
        engine_type: "TdxLlamaCpp",
        engine_config: {
            multimodal: false,
            server_name: process.env.NVIDIA_EMBD_LLAMA_SERVER,
            server_port: process.env.NVIDIA_EMBD_LLAMA_PORT
        },
        tensor_type: "Fp32",
        dependencies: [""],
        parent_component: ""
    },
    encryption_type: "None",
    encryption_key: [],
    hash_type: "None",
    hash: [],
    is_loaded: false,
    access: "Public",
    inactivity_timeout: 30000
};

const RAG_CONTEXT_CONFIG = {
    model_name: QWEN3_8B_MODEL_CONFIG.name,
    context_name: "klave-rag-demo-" + Date.now(),
    system_prompt: "You are a helpful assistant with access to document knowledge base.",
    overrides: {
        mode: "chat",
        temperature: 0.8,
        topp: 0.9,
        steps: 256,
        sliding_window: false,
        embeddings: false // Built-in RAG handles embeddings internally
    }
};

// RAG database configuration - matches runFullRagDemo approach  
const RAG_DB_CONFIG = {
    databaseName: process.env.DATABASE_NAME,
    level1Name: process.env.DATABASE_NAME + "_level1",
    level2Name: process.env.DATABASE_NAME + "_level2"
};

// OCR configuration
const OCR_CONFIG = {
    host: "https://" + process.env.OCR_SERVER_NAME + ":" + process.env.OCR_SERVER_PORT + "/",
};

// MCP Client configuration
const MCP_CLIENT_CONFIG = { 
    name: "klave-ai-mcp-client",
    version: "1.0.0",
};

// Enum for chunking strategies
const ChunkingStrategy = {
    NONE: "none",
    FIXED: "fixed",
    SENTENCE: "sentence",
    PARAGRAPH: "paragraph"
};

const MAX_CHUNK_LENGTH = 2048;

/**
 * Create RAG database using built-in RAG system (matches rag_utils.js)
 */
const createDatabase = async (user, fqdn) => {
    console.log(`📚 Creating Database: klave_rag`);
    
    // Create PostgreSQL database connection
    let database_id = await withConnectionTx.pgsqlCreate(user, fqdn,
        "hellomylovelies.secretivecomputing.org",
        "klave_rag",
        "klave",
        "RlOsujsb3M6zZ78"
    );
    
    // List databases to verify
    let retrieved_database_id = await withConnectionQuery.pgsqlList(user, fqdn);
    console.log("Database ID:", database_id);

    return database_id;
};

/**
 * Create RAG database using built-in RAG system (matches rag_utils.js)
 */
const createRagTable = async (user, fqdn, token_jwt, database_id, modelName, ragName, toolName, max_chunk_length, description) => {
    console.log(`📚 Creating RAG table: ${ragName}`);
        
    // Create RAG instance using built-in system
    let rag_id = await withConnectionTx.ragCreate(user, fqdn, token_jwt, database_id, modelName, ragName, toolName, max_chunk_length, description);
    console.log("RAG ID:", rag_id);
    
    return rag_id;
};

/**
 * Create OCR client 
 */
const createOcrClient = async (user, fqdn, host) => {
    console.log(`📚 Creating OCR client`);

    // Create OCR instance using built-in system
    let ocr_id = await withConnectionTx.ocrCreate(user, fqdn, host);
    console.log("OCR ID:", ocr_id);

    return ocr_id;
};

/**
 * Extract date from document content (optional enhancement)
 */
const extractDateFromContent = (content) => {
    // Common date patterns in documents
    const datePatterns = [
        /(\d{4}[-\/]\d{1,2}[-\/]\d{1,2})/g,           // YYYY-MM-DD or YYYY/MM/DD
        /(\d{1,2}[-\/]\d{1,2}[-\/]\d{4})/g,           // MM-DD-YYYY or MM/DD/YYYY
        /(January|February|March|April|May|June|July|August|September|October|November|December)\s+\d{1,2},?\s+\d{4}/gi,
        /(\d{1,2}\s+(January|February|March|April|May|June|July|August|September|October|November|December)\s+\d{4})/gi
    ];
    
    let latestDate = null;
    
    for (const pattern of datePatterns) {
        const matches = content.match(pattern);
        if (matches) {
            for (const match of matches) {
                const parsedDate = new Date(match);
                if (!isNaN(parsedDate.getTime()) && parsedDate.getFullYear() > 1900) {
                    if (!latestDate || parsedDate > latestDate) {
                        latestDate = parsedDate;
                    }
                }
            }
        }
    }
    
    return latestDate;
};

/**
 * Extract meaningful date from file (creation, modification, or content-based)
 */
const extractFileDate = (filePath, content = null) => {
    try {
        const stats = statSync(filePath);
        
        // Try different date sources in order of preference:
        // 1. Creation time (if available and not epoch)
        // 2. Modification time  
        // 3. Content-based date extraction (for documents)
        // 4. Access time as fallback
        
        let fileDate = null;
        
        // Check if birthtime is available and meaningful (not epoch)
        if (stats.birthtime && stats.birthtime.getTime() > 0) {
            fileDate = stats.birthtime;
        } 
        // Fall back to modification time
        else if (stats.mtime) {
            fileDate = stats.mtime;
        }
        // Last resort: access time
        else if (stats.atime) {
            fileDate = stats.atime;
        }
        
        // Try to extract date from content for text files (optional enhancement)
        if (content && typeof content === 'string') {
            const contentDate = extractDateFromContent(content);
            if (contentDate) {
                // Use content date if it's more recent than file date or if no file date
                if (!fileDate || contentDate > fileDate) {
                    fileDate = contentDate;
                }
            }
        }
        
        // Format as YYYY-MM-DD
        return fileDate ? fileDate.toISOString().split('T')[0] : new Date().toISOString().split('T')[0];
        
    } catch (error) {
        console.warn(`⚠️ Could not extract date from ${filePath}: ${error.message}`);
        // Fallback to current date
        return new Date().toISOString().split('T')[0];
    }
};

/**
 * Fill RAG database from folder with proper file type detection and OCR
 */
const fillRagFromFolder = async (user, fqdn, jwt_token, ocr_id,rag_id, folderPath) => {
    console.log(`📂 Filling RAG ${rag_id} from folder: ${folderPath}`);
    
    try {
        const fileNames = readdirSync(folderPath);
        console.log(`Found ${fileNames.length} files to process`);
        
        // Define supported file types and their MIME types
        const FILE_TYPE_MAP = {
            '.pdf': 'application/pdf',
            '.txt': 'text/plain',
            '.docx': 'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
            '.pptx': 'application/vnd.openxmlformats-officedocument.presentationml.presentation',
            '.doc': 'application/msword',
            '.ppt': 'application/vnd.ms-powerpoint',
            '.rtf': 'application/rtf',
            '.odt': 'application/vnd.oasis.opendocument.text',
            '.png': 'image/png',
            '.jpg': 'image/jpeg',
            '.jpeg': 'image/jpeg',
            '.tiff': 'image/tiff',
            '.bmp': 'image/bmp'
        };

        const TEXT_EXTENSIONS = ['.txt', '.rtf', '.md'];
        const OCR_EXTENSIONS = ['.pdf', '.docx', '.pptx', '.doc', '.ppt', '.odt', '.png', '.jpg', '.jpeg', '.tiff', '.bmp'];
        
        for (const fileName of fileNames) {
            const filePath = join(folderPath, fileName);
            const fileExtension = extname(fileName).toLowerCase();
            const contentType = FILE_TYPE_MAP[fileExtension] || 'application/octet-stream';
            
            console.log(`Processing file: ${fileName} (${contentType})`);
            
            let content;
            let useOcr = false;
            
            // Determine if we need OCR or can read as text
            if (TEXT_EXTENSIONS.includes(fileExtension)) {
                // Read as text directly
                content = readFileSync(filePath, 'utf-8');
                useOcr = false;
                continue; // Skip processing for pure text files
                console.log(`📄 Reading ${fileName} as text (${content.length} chars)`);
            } else if (OCR_EXTENSIONS.includes(fileExtension)) {
                // Read as binary and convert to base64 for OCR processing
                const binaryContent = readFileSync(filePath);
                content = binaryContent.toString('base64');
                useOcr = true;
                // continue; // Skip OCR processing for now, as it's handled internally by the platform
                console.log(`🔍 Processing ${fileName} with OCR (${content.length} bytes)`);
            } else {
                console.warn(`⚠️ Unsupported file type: ${fileName} (${fileExtension}), skipping...`);
                continue;
            }

            // Extract meaningful date from file
            const fileDate = extractFileDate(filePath, useOcr ? null : content);
            console.log(`📅 Using date: ${fileDate} for ${fileName}`);

            try {
                let result = await withConnectionTx.ragAddDocument(user, fqdn, jwt_token, rag_id, {
                    url: fileName, // Use actual filename with real extension
                    version: "1.0",
                    length: content.length,
                    content: content,
                    date: fileDate,
                    content_type: contentType,
                    controller_public_key: "controller_public_key_example",
                }, MAX_CHUNK_LENGTH, 0.1,
                ChunkingStrategy.SENTENCE, // Simple chunking strategy
                ocr_id,
                useOcr, // Enable OCR for non-text files
                100                
                );
                
                console.log(`✅ Added document: ${fileName} ${useOcr ? '(with OCR)' : '(direct text)'} - Date: ${fileDate}`);
            } catch (docError) {
                console.error(`❌ Failed to add document ${fileName}: ${docError.message}`);
                // Continue with other files instead of failing completely
                continue;
            }
        }
        
        console.log(`✅ Successfully processed ${fileNames.length} files for RAG ${rag_id}`);
        return fileNames.length;
    } catch (error) {
        console.error('❌ Error reading folder:', error);
        throw error;
    }
};

const initializeRagMCPServer = async (user, fqdn) => {
    // Step 1: Deploy RAG MCP Server App if not already deployed
    console.log("1️⃣ Checking RAG MCP Server deployment...");

    // Check FQDN availability before proceeding
    const isAvailable = await checkFqdnAvailability(fqdn);
    if (!isAvailable) {
        throw new Error(`FQDN '${fqdn}' is not deployed. Please deploy the app first.`);
    }

    let tokenId = {
        "sub": "auth0|123456",
        "aud": "http://my-domain.auth0.com",
        "ept": "klave",
        "iat": 1311280970
    }
    let headerB64 = Buffer.from(JSON.stringify({ alg: "HS256", typ: "JWT" })).toString('base64');
    let payloadB64 = Buffer.from(JSON.stringify(tokenId)).toString('base64');
    let token_jwt = `${headerB64}.${payloadB64}.signature`;

    console.log(`Generated JWT token ID for session: ${token_jwt}`);

    const startTime = Date.now();
    let contextName = null;
    let ocr_id = null;
    let database_id = null;
    let rag1_id = null;
    let rag2_id = null;
        
    // Step 2: Build RAG databases from folders (matches runFullRagDemo)
    console.log("\n2️⃣ Building RAG databases from folders...");
    
    try {

        ocr_id = await createOcrClient(user, fqdn, OCR_CONFIG.host);
        database_id = await createDatabase(user, fqdn);

        // Create Level 1 RAG database
        // console.log("Creating Level 1 RAG database...");
        // rag1_id = await createRagTable(user, fqdn, token_jwt, database_id, QWEN3_8B_MODEL_CONFIG.name, RAG_DB_CONFIG.level1Name, "secretarium_tech_docs_jeremie", MAX_CHUNK_LENGTH, "RAG database for Secretarium Technical Documents");
        // const docs1Count = await fillRagFromFolder(user, fqdn, token_jwt, ocr_id, rag1_id, "/home/jlabbe/repo/klave/sanctum-app/config/files/Rag_Level1");
        // console.log(`Level 1 RAG database created with ${docs1Count} documents ✅`);
        
        // // Create Level 2 RAG database
        // console.log("Creating Level 2 RAG database...");
        // rag2_id = await createRagTable(user, fqdn, token_jwt, database_id, QWEN3_8B_MODEL_CONFIG.name, RAG_DB_CONFIG.level2Name, "secretarium_api_reference", MAX_CHUNK_LENGTH, "RAG database for Secretarium API Reference");
        // const docs2Count = await fillRagFromFolder(user, fqdn, token_jwt, ocr_id, rag2_id, "/home/jlabbe/repo/klave/sanctum-app/config/files/Rag_Level2");
        // console.log(`Level 2 RAG database created with ${docs2Count} documents ✅`);
        

        // Step 3: List RAG databases (matches runFullRagDemo)
        console.log("\n3️⃣ Listing RAG databases...");
        let rag_list_user1 = await withConnectionQuery.ragList(user, fqdn, token_jwt);
        console.log("RAG List:", rag_list_user1);

        let tokenIdUser2 = {
            "sub": "auth1|234567",
            "aud": "http://my-domain.auth1.com",
            "ept": "klavo",
            "iat": 1311280979
        }
        let headerB64 = Buffer.from(JSON.stringify({ alg: "HS256", typ: "JWT" })).toString('base64');
        let payloadB64 = Buffer.from(JSON.stringify(tokenIdUser2)).toString('base64');
        let token_jwt_user2 = `${headerB64}.${payloadB64}.signature`;

        let rag_list_user2 = await withConnectionQuery.ragList(user, fqdn, token_jwt_user2);
        console.log("RAG List:", rag_list_user2);

        for (const rag of rag_list_user1) {
            await withConnectionTx.ragDelete(user, fqdn, token_jwt, rag.rag_id);
        }

        console.log("📈 Setting up RAG MCP server...");

        // Step 4: Test RAG inference (matches runFullRagDemo but with enhanced streaming)
        if (rag_list && rag_list.length > 0) {
            return true;
        } else {
            throw new Error("No RAG databases found after creation");
        }    
    } catch (error) {
        console.error(`❌ RAG database setup failed: ${error.message}`);
        throw error;
    }
};

/**
 * Main HTTPS to SCP demo function
 */
export const runInitMcpServer = async (user = 'user2') => {
    console.log("🚀 KLAVE MCP INIT MCP SERVER DEMO");
    console.log("=" .repeat(65));
    console.log(`Configuration: ${TEST_CONFIGURATION.description}`);
    console.log(`FQDN: ${TEST_CONFIGURATION.fqdn}`);
    console.log(`User: ${user}`);
    console.log();

    //Initialize LLM Model
    console.log("1️⃣ Setting up LLM model...");
    const modelResult = await withConnectionTx.graphSaveComponent(user, TEST_CONFIGURATION.fqdn, QWEN3_8B_MODEL_CONFIG);
    const loadResult = await withConnectionTx.graphLoadByName(user, TEST_CONFIGURATION.fqdn, 
        { model_name: QWEN3_8B_MODEL_CONFIG.name });
    console.log(`LLM model setup: ${modelResult ? '✅' : '⚠️'}`);

    // Initialize MCP Server with RAG
    await initializeRagMCPServer(user, TEST_CONFIGURATION.fqdn);    
}

// Export for use in other modules
export default runInitMcpServer;

