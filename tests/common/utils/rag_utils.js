/**
 * Common RAG Utilities
 * 
 * Shared functions for RAG (Retrieval-Augmented Generation) operations:
 * - RAG database creation and management
 * - Document management
 * - RAG-enhanced inference
 * - File and folder processing for RAG
 */

import { withConnectionQuery, withConnectionTx } from '../platform/sdk.js';
import { initializeNode } from './deployment.js';
import { readdirSync, readFileSync } from 'fs';
import { join } from 'path';

// ========================
// RAG DATABASE MANAGEMENT
// ========================

export const fillRagFromFolder = async (user, fqdn, rag_id, folderPath) => {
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

      await withConnectionTx.ragAddDocument(user, fqdn, rag_id, {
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
      });
      
      console.log(`✅ Added document: ${fileNameWithExtension}`);
    }
    
    console.log(`✅ Successfully added ${fileNames.length} documents to RAG ${rag_id}`);
  } catch (error) {
    console.error('❌ Error reading folder:', error);
    throw error;
  }    
};

export const buildRagFromFolder = async (user, fqdn, ragName, folderPath, modelName = "Mistral-7B") => {
  console.log(`🏗️ Building RAG database ${ragName} from ${folderPath}`);
  
  let rag_id = await createRagDatabase(user, fqdn, ragName, modelName);
  await fillRagFromFolder(user, fqdn, rag_id, folderPath);

  return rag_id;
};

// ========================
// RAG INFERENCE OPERATIONS
// ========================

export const createRagExecutionContext = async (user, fqdn, contextName, modelName = "Mistral-7B") => {
  let graph_init_execution_context_input = {
    model_name: modelName,
    context_name: contextName,
    mode: "chat",
    system_prompt: "You are a helpful assistant.",
    temperature: 0.8,
    topp: 0.9,
    steps: 256,
    sliding_window: false,
    embeddings: false
  }; 
  
  let graph_ctx_id = await withConnectionTx.graphInitExecutionContext(user, fqdn, graph_init_execution_context_input);
  console.log('Graph context ID:', graph_ctx_id);
  return graph_ctx_id;
};

export const performRagInference = async (user, fqdn, contextName, prompt, ragId, nRagChunks = 4, nMaxAugmentations = 2) => {
  let add_prompt_input_with_rag = {
    context_name: contextName,
    user_prompt: prompt,
    rag_id: ragId,
    n_rag_chunks: nRagChunks,
    n_max_augmentations: nMaxAugmentations
  };

  let response = await withConnectionTx.inferenceRagAddPrompt(user, fqdn, add_prompt_input_with_rag);
  console.log('RAG Prompt Response:', response);
  
  // Get the inference result
  let result = await withConnectionQuery.inferenceGetPieces(user, fqdn, contextName, 5);
  console.log('RAG Inference Result:', result);
  
  return result;
};

export const cleanupRagContext = async (user, fqdn, contextName) => {
  let delete_context = {
    context_name: contextName,
  };     
  await withConnectionTx.graphDeleteExecutionContext(user, fqdn, delete_context);
  console.log(`🧹 Cleaned up context: ${contextName}`);
};

// ========================
// FULL RAG DEMO WORKFLOW
// ========================

export const runFullRagDemo = async (user = 'user1') => {
  console.log("🚀 Running Full RAG Demo Workflow");
  
  // Initialize node
  await initializeNode();
  
  // Load Mistral model for RAG
  await loadMistralForRag(user);
  
  // Build RAG databases
  const ragDatabaseDemoName = "rag_be_careful_demo";
  let rag1_id = await buildRagFromFolder(user, fqdn, ragDatabaseDemoName + "_level1", "/home/jlabbe/repo/klave/sanctum-app/config/files/Rag_Level1");
  let rag2_id = await buildRagFromFolder(user, fqdn, ragDatabaseDemoName + "_level2", "/home/jlabbe/repo/klave/sanctum-app/config/files/Rag_Level2");
  
  // List RAG databases
  let rag_list = await withConnectionQuery.ragList(user, fqdn);
  console.log("RAG List:", rag_list);
  
  // Test RAG inference
  if (rag_list && rag_list.length > 0) {
    const contextName = "mistral_user_context_1";
    
    // Create execution context
    await createRagExecutionContext(user, fqdn, contextName);

    // Perform RAG inference
    await performRagInference(
      user,
      fqdn,
      contextName,
      "What do you know about Secretarium Identity Protocol? Just a short answer.",
      rag_list[0].rag_id
    );
    
    // Cleanup
    await cleanupRagContext(user, fqdn, contextName);
  }
  
  console.log("✅ Full RAG Demo completed successfully!");
  
  return {
    rag1_id,
    rag2_id,
    rag_list
  };
};
