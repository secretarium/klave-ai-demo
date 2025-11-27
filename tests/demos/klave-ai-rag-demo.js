/**
 * Klave AI RAG Demo - Built-in RAG System Testing
 * 
 * Demonstrates Klave's built-in RAG capabilities:
 * - RAG database creation and management
 * - Document ingestion from folders
 * - RAG-enhanced inference with persistent connections
 * - Testing the Rust RAG app functionality
 */

import { 
    withConnectionTx, 
    withConnectionQuery,
} from '../common/platform/sdk.js';
import { openPersistentConnection } from '../common/platform/connection.js';
import { checkFqdnAvailability } from '../common/utils/deployment.js';
import * as transactions from '../common/platform/transactional.js';
import * as queries from '../common/platform/query.js';
import { TEST_CONFIGURATION, fqdn, klaveQueryUntil } from '../common/config.js';
import { readdirSync, readFileSync } from 'fs';
import { join } from 'path';

// RAG-optimized model configuration (Mistral for RAG as in runFullRagDemo)
const RAG_MODEL_CONFIG = {
    name: "bartowski_Mistral-Small-24B-Instruct-2501-GGUF_Mistral-Small-24B-Instruct-2501-Q6_K_L.gguf-Thranduil2",
    metadata: {
        type: "Model",
        local_path: "bartowski_Mistral-Small-24B-Instruct-2501-GGUF_Mistral-Small-24B-Instruct-2501-Q6_K_L.gguf",
        url: "bartowski_Mistral-Small-24B-Instruct-2501-GGUF_Mistral-Small-24B-Instruct-2501-Q6_K_L.gguf",
        description: {
            brief: "Powerful, efficient 24 billion parameter open-source language model for text generation and chat.",
            task: "text-generation"
        },
        format: "Gguf",
        engine_type: "TdxLlamaCpp",
        engine_config: {
            multimodal: false,
            server_name: "jyq9wjf3pb-jeremie.secretarium.org",
            server_port: "15443"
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
    model_name: RAG_MODEL_CONFIG.name,
    context_name: "klave-rag-demo-" + Date.now(),
    mode: "chat",
    system_prompt: "You are a helpful assistant with access to document knowledge base.",
    temperature: 0.8,
    topp: 0.9,
    steps: 256,
    sliding_window: false,
    embeddings: false // Built-in RAG handles embeddings internally
};

// RAG database configuration - matches runFullRagDemo approach  
const RAG_DB_CONFIG = {
    databaseName: "rag_demo_" + Date.now(),
    level1Name: "rag_demo_level1_" + Date.now(),
    level2Name: "rag_demo_level2_" + Date.now()
};

/**
 * Create RAG database using built-in RAG system (matches rag_utils.js)
 */
const createRagDatabase = async (user, modelName, ragName, toolName, chunkLength, description) => {
    console.log(`📚 Creating RAG database: ${ragName}`);
    
    // Create PostgreSQL database connection
    let database_id = await withConnectionTx.pgsqlCreate(user, 
        "hellomylovelies.secretivecomputing.org", 
        "klave_rag", 
        "klave", 
        "RlOsujsb3M6zZ78"
    );
    
    // List databases to verify
    let retrieved_database_id = await withConnectionQuery.pgsqlList(user);
    console.log("Database ID:", database_id);
    
    // Create RAG instance using built-in system
    let rag_id = await withConnectionTx.ragCreate(user, database_id, modelName, ragName, toolName, chunkLength, description);
    console.log("RAG ID:", rag_id);
    
    return rag_id;
};

/**
 * Fill RAG database from folder (matches runFullRagDemo approach)
 */
const fillRagFromFolder = async (user, rag_id, folderPath) => {
    console.log(`📂 Filling RAG ${rag_id} from folder: ${folderPath}`);
    
    try {
        const fileNames = readdirSync(folderPath);
        console.log(`Found ${fileNames.length} files to process`);
        
        for (const fileName of fileNames) {
            const filePath = join(folderPath, fileName);
            const content = readFileSync(filePath, 'utf-8');
            
            // Replace extension ".txt" with a random one within pdf, pptx, docx, txt
            const randomExtension = ['pdf', 'pptx', 'docx', 'txt'][Math.floor(Math.random() * 4)];
            const fileNameWithExtension = `${fileName.split('.')[0]}.${randomExtension}`;

            // Random date in the past 5 years with the format YYYY-MM-DD
            const randomDate = new Date(Date.now() - Math.floor(Math.random() * 5 * 365 * 24 * 60 * 60 * 1000));
            const formattedDate = randomDate.toISOString().split('T')[0];

            await withConnectionTx.ragAddDocument(user, rag_id, {
                url: fileNameWithExtension,
                version: "1.0",
                length: content.length,
                content: content,
                date: formattedDate,
                content_type: randomExtension === 'pdf' ? 'application/pdf' :
                            randomExtension === 'pptx' ? 'application/vnd.openxmlformats-officedocument.presentationml.presentation' :
                            randomExtension === 'docx' ? 'application/vnd.openxmlformats-officedocument.wordprocessingml.document' :
                            'text/plain',
                controller_public_key: "controller_public_key_example",
            }, 96, 128);
            
            console.log(`✅ Added document: ${fileNameWithExtension}`);
        }
        
        console.log(`✅ Successfully added ${fileNames.length} documents to RAG ${rag_id}`);
        return fileNames.length;
    } catch (error) {
        console.error('❌ Error reading folder:', error);
        throw error;
    }
};

/**
 * Create execution context for RAG (using persistent connection)
 */
const createRagExecutionContext = async (contextConfig) => {
    console.log(`🔧 Creating RAG execution context: ${contextConfig.context_name}`);
    
    let graph_ctx_id = await transactions.graphInitExecutionContext(contextConfig);
    console.log('Graph context ID:', graph_ctx_id);
    return graph_ctx_id;
};

/**
 * Perform RAG inference using built-in system with klaveQueryUntil
 */
const performRagInference = async (user, contextName, prompt, ragId, nRagChunks = 4, nMaxAugmentations = 2) => {
    console.log(`💬 Performing RAG inference for: "${prompt}"`);
    
    let add_prompt_input_with_rag = {
        context_name: contextName,
        user_prompt: prompt,
        rag_id: ragId,
        n_rag_chunks: nRagChunks,
        n_max_augmentations: nMaxAugmentations
    };

    // Add RAG prompt using persistent connection
    let response = await transactions.inferenceRagAddPrompt(add_prompt_input_with_rag);
    console.log('RAG Prompt Response:', response);
    
    // Get response using klaveQueryUntil for robust streaming
    let fullResponse = "";
    let tokenCount = 0;
    let startTime = Date.now();
    let firstTokenTime = null;
    
    console.log("🤖 Generating RAG response...");
    
    let args = {
        context_name: contextName,
        nb_pieces: 5,
    };

    let result = await klaveQueryUntil(fqdn, "inference_get_pieces", args, (result) => {
        if (typeof result === "string" && result.includes("Failed")) {
            console.log("Result indicates failure:", result);
            return true;
        }
        
        if (result.piece && result.piece.length > 0) {
            // Mark time of first token
            if (firstTokenTime === null) {
                firstTokenTime = Date.now();
                console.log(`Time to first token: ${firstTokenTime - startTime} ms`);
            }
            
            let pieceText = String.fromCharCode.apply(null, result.piece);
            process.stdout.write(pieceText);
            
            tokenCount += args.nb_pieces;
            fullResponse = (fullResponse || "") + pieceText;
        }
        
        return result.complete == true;
    });
    
    let endTime = Date.now();
    let totalTime = endTime - startTime;
    let inferenceTime = firstTokenTime ? endTime - firstTokenTime : totalTime;
    let tokensPerSecond = tokenCount / (inferenceTime / 1000);
    
    console.log(`\n=== RAG Performance Metrics ===`);
    console.log(`Total tokens generated: ${tokenCount}`);
    console.log(`Total time: ${totalTime} ms`);
    console.log(`Inference time: ${inferenceTime} ms`);
    console.log(`Tokens per second: ${tokensPerSecond.toFixed(2)} tokens/s`);
    console.log(`Time to first token: ${firstTokenTime ? firstTokenTime - startTime : 'N/A'} ms`);
    
    return {
        success: true,
        response: fullResponse,
        ragId: ragId,
        nRagChunks: nRagChunks
    };
};

/**
 * Clean up RAG context and resources - matches runFullRagDemo cleanup
 */
const cleanupRagContext = async (contextName) => {
    try {
        // Delete execution context
        await transactions.graphDeleteExecutionContext(contextName);
        
        // List and delete RAG databases
        const rag_list = await queries.aiRagList('user1');
        if (rag_list && rag_list.length > 0) {
            for (const rag_entry of rag_list) {
                await queries.aiRagDelete('user1', rag_entry.rag_id);
            }
        }
        
        return true;
    } catch (error) {
        console.warn(`⚠️ Cleanup error: ${error.message}`);
        return false;
    }
};

/**
 * Main RAG demo function - matches runFullRagDemo workflow with persistent connections
 */
export const runKlaveAIRagDemo = async (user = 'user1') => {
    console.log("🚀 KLAVE AI RAG DEMO - Built-in RAG System Testing");
    console.log("=" .repeat(60));
    console.log(`Configuration: ${TEST_CONFIGURATION.description}`);
    console.log(`FQDN: ${TEST_CONFIGURATION.fqdn}`);
    console.log(`User: ${user}`);
    console.log();
    
    // Check FQDN availability before proceeding
    const isAvailable = await checkFqdnAvailability(TEST_CONFIGURATION.fqdn);
    if (!isAvailable) {
        throw new Error(`FQDN '${TEST_CONFIGURATION.fqdn}' is not deployed. Please deploy the app first.`);
    }
    
    const startTime = Date.now();
    let contextName = null;
    let rag1_id = null;
    let rag2_id = null;
    
    // Use persistent connection for entire RAG workflow to maintain session continuity
    const { connection: persistentConnection, close } = await openPersistentConnection(user);
    
    try {
        // Check if connection is established
        if (!persistentConnection) {
            throw new Error(`Failed to open persistent connection for user: ${user}`);
        }

        // Step 1: Setup RAG model using persistent connection (same as runFullRagDemo)
        console.log("1️⃣ Setting up RAG model...");
        const modelResult = await transactions.graphSaveComponent(RAG_MODEL_CONFIG);
        await transactions.graphLoadByName(RAG_MODEL_CONFIG.name);
        console.log(`RAG model setup: ${modelResult ? '✅' : '⚠️'}`);
        
        // Step 2: Build RAG databases from folders (matches runFullRagDemo)
        console.log("\n2️⃣ Building RAG databases from folders...");
        
        // Create Level 1 RAG database
        console.log("Creating Level 1 RAG database...");
        rag1_id = await createRagDatabase(user, RAG_MODEL_CONFIG.name, RAG_DB_CONFIG.level1Name, "secretarium_tech_docs", 96, "RAG database for Secretarium Technical Documents");
        const docs1Count = await fillRagFromFolder(user, rag1_id, "/home/jlabbe/repo/klave/sanctum-app/config/files/Rag_Level1");
        console.log(`Level 1 RAG database created with ${docs1Count} documents ✅`);
        
        // Create Level 2 RAG database
        console.log("Creating Level 2 RAG database...");
        rag2_id = await createRagDatabase(user, RAG_MODEL_CONFIG.name, RAG_DB_CONFIG.level2Name, "secretarium_api_reference", 96, "RAG database for Secretarium API Reference");
        const docs2Count = await fillRagFromFolder(user, rag2_id, "/home/jlabbe/repo/klave/sanctum-app/config/files/Rag_Level2");
        console.log(`Level 2 RAG database created with ${docs2Count} documents ✅`);
        
        // Step 3: List RAG databases (matches runFullRagDemo)
        console.log("\n3️⃣ Listing RAG databases...");
        let rag_list = await withConnectionQuery.ragList(user);
        console.log("RAG List:", rag_list);
        
        // Step 4: Test RAG inference (matches runFullRagDemo but with enhanced streaming)
        if (rag_list && rag_list.length > 0) {
            console.log("\n4️⃣ Testing RAG inference...");
            
            // Create execution context using persistent connection
            contextName = RAG_CONTEXT_CONFIG.context_name;
            await createRagExecutionContext(RAG_CONTEXT_CONFIG);
            console.log("RAG execution context created ✅");
            
            // Test queries with the first RAG database
            const testQueries = [
                "What do you know about Secretarium Identity Protocol? Just a short answer.",
                "Tell me about the Klave platform features.",
                "What are the security features mentioned in the documents?"
            ];
            
            const ragResults = [];
            for (const query of testQueries) {
                console.log(`\n📝 Testing query: "${query}"`);
                
                try {
                    const ragResult = await performRagInference(
                        user,
                        contextName,
                        query,
                        rag_list[0].rag_id,
                        4, // n_rag_chunks
                        2  // n_max_augmentations
                    );
                    
                    ragResults.push({
                        query,
                        ...ragResult
                    });
                    
                } catch (error) {
                    console.error(`❌ RAG inference failed: ${error.message}`);
                    ragResults.push({
                        query,
                        success: false,
                        error: error.message
                    });
                }
            }
            
            // Step 5: Display results
            console.log("\n5️⃣ RAG Demo Results:");
            console.log("-" .repeat(40));
            
            const successfulQueries = ragResults.filter(r => r.success);
            console.log(`✅ Successful RAG queries: ${successfulQueries.length}/${ragResults.length}`);
            console.log(`📚 RAG databases created: 2`);
            console.log(`📄 Total documents processed: ${docs1Count + docs2Count}`);
            console.log(`🗄️ RAG system: Built-in Klave RAG (Rust)`);
            
            const duration = ((Date.now() - startTime) / 1000).toFixed(1);
            console.log(`\n🏁 RAG Demo completed in ${duration}s`);
            
            return {
                success: true,
                modelName: RAG_MODEL_CONFIG.name,
                contextName,
                rag1_id,
                rag2_id,
                rag_list,
                documentsProcessed: docs1Count + docs2Count,
                queriesRun: ragResults.length,
                queriesSuccessful: successfulQueries.length,
                results: ragResults,
                duration: parseFloat(duration)
            };
        } else {
            throw new Error("No RAG databases found after creation");
        }
        
    } catch (error) {
        console.error(`❌ RAG Demo failed: ${error.message}`);
        return {
            success: false,
            error: error.message,
            contextName,
            rag1_id,
            rag2_id
        };
        
    } finally {
        // Cleanup using persistent connection
        if (contextName) {
            console.log("\n🧹 Cleaning up RAG resources...");
            try {
                await cleanupRagContext(contextName);
                console.log("RAG context cleaned up ✅");
            } catch (error) {
                console.warn(`⚠️ Cleanup warning: ${error.message}`);
            }
        }
        
        // Always close the persistent connection
        await close();
        console.log("✅ Full RAG Demo completed successfully!");
    }
};

// Export for use in other modules
export default runKlaveAIRagDemo;
