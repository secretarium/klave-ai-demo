/**
 * Platform SDK - Transaction Operations
 * 
 * All write operations from the platform SDK that modify state.
 * These operations use klaveTransaction for state changes.
 */

import { klaveTransaction } from '../../../klave_network.js';

// ========================
// USER ROUTE REGISTRATION
// ========================

export const addUserTransaction = async (fqdn, transactionName) => {
    return await klaveTransaction(fqdn, 'add_user_transaction', { transaction_name: transactionName });
};

// ========================
// LEDGER OPERATIONS (WRITE)
// ========================

export const writeLedger = async (fqdn, table, key, value) => {
    return await klaveTransaction(fqdn, 'write_ledger', {
        table,
        key: Array.from(key),
        value: Array.from(value)
    });
};

export const removeFromLedger = async (fqdn, table, key) => {
    return await klaveTransaction(fqdn, 'remove_from_ledger', {
        table,
        key: Array.from(key)
    });
};

// ========================
// CRYPTO KEY MANAGEMENT (WRITE)
// ========================

export const generateKey = async (fqdn, keyName, algorithm, algoMetadata, extractable, usages) => {
    return await klaveTransaction(fqdn, 'generate_key', {
        key_name: keyName,
        algorithm,
        algo_metadata: algoMetadata,
        extractable,
        usages: Array.from(usages)
    });
};

export const importKey = async (fqdn, keyName, keyFormat, keyData, algorithm, algoMetadata, extractable, usages) => {
    return await klaveTransaction(fqdn, 'import_key', {
        key_name: keyName,
        key_format: keyFormat,
        key_data: Array.from(keyData),
        algorithm,
        algo_metadata: algoMetadata,
        extractable,
        usages: Array.from(usages)
    });
};

export const deriveKey = async (fqdn, baseKeyName, derivationAlgorithm, derivationMetadata, derivedKeyAlgorithm, derivedKeyMetadata, extractable, usages) => {
    return await klaveTransaction(fqdn, 'derive_key', {
        base_key_name: baseKeyName,
        derivation_algorithm: derivationAlgorithm,
        derivation_metadata: derivationMetadata,
        derived_key_algorithm: derivedKeyAlgorithm,
        derived_key_metadata: derivedKeyMetadata,
        extractable,
        usages: Array.from(usages)
    });
};

export const saveKey = async (fqdn, keyName) => {
    return await klaveTransaction(fqdn, 'save_key', { key_name: keyName });
};

export const persistKey = async (fqdn, keyPersistParams) => {
    return await klaveTransaction(fqdn, 'persist_key', { key_persist_params: keyPersistParams });
};

export const deleteKey = async (fqdn, keyName) => {
    return await klaveTransaction(fqdn, 'delete_key', { key_name: keyName });
};

// ========================
// SIMPLE CRYPTO GENERATION
// ========================

export const generateSimpleEncryptionKey = async (fqdn, keyName) => {
    return await klaveTransaction(fqdn, 'generate_simple_encryption_key', { key_name: keyName });
};

export const generateSimpleSigningKey = async (fqdn, keyName) => {
    return await klaveTransaction(fqdn, 'generate_simple_signing_key', { key_name: keyName });
};

// ========================
// POSTGRESQL OPERATIONS (WRITE)
// ========================

export const sqlExec = async (fqdn, connection, command) => {
    return await klaveTransaction(fqdn, 'sql_exec', { connection, command });
};

// ========================
// GRAPH OPERATIONS (WRITE)
// ========================

export const graphSaveComponent = async (fqdn, componentJson) => {
    return await klaveTransaction(fqdn, 'graph_save_component', componentJson);
};

export const graphLoadByName = async (fqdn, modelName) => {
    return await klaveTransaction(fqdn, 'graph_load_by_name', modelName);
};

export const graphUnloadByName = async (fqdn, modelName) => {
    return await klaveTransaction(fqdn, 'graph_unload_by_name', modelName);
};

export const graphInitExecutionContext = async (fqdn, inputJson) => {
    return await klaveTransaction(fqdn, 'graph_init_execution_context', inputJson);
};

export const graphDeleteExecutionContext = async (fqdn, contextName) => {
    return await klaveTransaction(fqdn, 'graph_delete_execution_context', { context_name: contextName });
};

export const graphDeleteAllExecutionContexts = async (fqdn) => {
    return await klaveTransaction(fqdn, 'graph_delete_all_execution_contexts', {});
};

// ========================
// INFERENCE OPERATIONS (WRITE)
// ========================

export const inferenceAddPrompt = async (fqdn, contextName, userPrompt) => {
    return await klaveTransaction(fqdn, 'inference_add_prompt', {
        context_name: contextName,
        user_prompt: userPrompt
    });
};

export const inferenceAddFrame = async (fqdn, contextName, userPrompt, frameBytesB64) => {
    return await klaveTransaction(fqdn, 'inference_add_frame', {
        context_name: contextName,
        user_prompt: userPrompt,
        frame_bytes_b64: frameBytesB64
    });
};

export const inferenceIngest = async (fqdn, contextName, tokenIds) => {
    return await klaveTransaction(fqdn, 'inference_ingest', {
        context_name: contextName,
        token_ids: Array.from(tokenIds)
    });
};

// ========================
// LIGHTGBM MODEL OPERATIONS (WRITE)
// ========================

export const loadLightgbmModel = async (fqdn, name, model) => {
    return await klaveTransaction(fqdn, 'load_lightgbm_model', { name, model });
};

export const unloadLightgbmModel = async (fqdn, name) => {
    return await klaveTransaction(fqdn, 'unload_lightgbm_model', { name });
};

// ========================
// SUBSCRIPTION OPERATIONS (WRITE)
// ========================

export const startRecording = async (fqdn) => {
    return await klaveTransaction(fqdn, 'start_recording', {});
};

export const stopRecording = async (fqdn) => {
    return await klaveTransaction(fqdn, 'stop_recording', {});
};

// ========================
// MCP OPERATIONS (WRITE)
// ========================

export const mcpServerCreate = async (fqdn, serverConfig) => {
    return await klaveTransaction(fqdn, 'mcp_server_create', serverConfig);
};

export const mcpServerCreateForUser = async (fqdn, serverConfig, tokenId) => {
    return await klaveTransaction(fqdn, 'mcp_server_create_for_user', 
        {
            ...serverConfig,
            user_id: tokenId
        }
    );
};

export const mcpUpdateTools = async (fqdn, serverId, tools) => {
    return await klaveTransaction(fqdn, 'mcp_update_tools', { server_id: serverId, tools });
};

export const mcpSessionUpdate = async (fqdn, sessionId, tool_name, enabled) => {
    return await klaveTransaction(fqdn, 'mcp_session_update', { session_id: sessionId, tool_name, enabled });
};

export const mcpInstallNode = async (fqdn) => {
    return await klaveTransaction(fqdn, 'install_mcp_node', {});
};

// ========================
// RAG OPERATIONS (WRITE)
// ========================

export const pgsqlCreate = async (fqdn, host, dbname, user, password) => {
    return await klaveTransaction(fqdn, 'pgsql_create', {
        host,
        dbname,
        user,
        password
    });
};

export const pgsqlDelete = async (fqdn, databaseId) => {
    return await klaveTransaction(fqdn, 'pgsql_delete', {
        database_id: databaseId
    });
};

export const ragCreate = async (fqdn, jwtToken, databaseId, modelName, ragName, toolName, chunkLength, description) => {
    return await klaveTransaction(fqdn, 'rag_create', {
        jwt_token: jwtToken,
        database_id: databaseId,
        model_name: modelName,
        rag_name: ragName,
        tool_name: toolName,
        chunk_length: chunkLength,
        description: description,
    });
};

export const ragDelete = async (fqdn, jwtToken, ragId) => {
    return await klaveTransaction(fqdn, 'rag_delete', {
        jwt_token: jwtToken,
        rag_id: ragId
    });
};

export const ragAddDocument = async (fqdn, jwtToken, ragId, document, nbTokensPerChunk = null, overlapRatio = null, chunkStrategy = null, ocrId = null, useOcr = false, maxBatch = 1000) => {
    return await klaveTransaction(fqdn, 'rag_add_document', {
        jwt_token: jwtToken,
        rag_id: ragId,
        document: document,
        nb_tokens_per_chunk: nbTokensPerChunk,
        overlap_ratio: overlapRatio,
        chunk_strategy: chunkStrategy,
        ocr_id: ocrId,
        perform_ocr: useOcr,
        batch_size: maxBatch
    });
};

export const ragDeleteDocument = async (fqdn, jwtToken, ragId, documentId) => {
    return await klaveTransaction(fqdn, 'rag_delete_document', {
        jwt_token: jwtToken,
        rag_id: ragId,
        document_id: documentId
    });
};

// ========================
export const ocrCreate = async (fqdn, host) => {
    return await klaveTransaction(fqdn, 'ocr_create', {
        host: host
    });
};

export const ocrDelete = async (fqdn, ocrId) => {
    return await klaveTransaction(fqdn, 'ocr_delete', {
        ocr_id: ocrId
    });
};

export const userRegisterToken = async (fqdn, tokenId, userIdentifier) => {
    return await klaveTransaction(fqdn, 'user_register_token', {
        token_id: tokenId,
        user_identifier: userIdentifier
    });
};

export const userAssociateContext = async (fqdn, tokenId, contextId, contextName, session_ids) => {
    return await klaveTransaction(fqdn, 'user_associate_context', {
        token_id: tokenId,
        context_id: contextId,
        context_name: contextName,
        session_ids: session_ids
    });
};

export const userSetTokenLimit = async (fqdn, tokenId, tokenLimit, periodSeconds) => {
    return await klaveTransaction(fqdn, 'user_set_token_limit', {
        token_id: tokenId,
        token_limit: tokenLimit,
        period_seconds: periodSeconds
    });
};

export const userUpdateUsage = async (fqdn, tokenId, usageData) => {
    return await klaveTransaction(fqdn, 'user_update_usage', {
        token_id: tokenId,
    });
}; 

export const userUpdateContextUsage = async (fqdn, tokenId, contextId, tokensUsed) => {
    return await klaveTransaction(fqdn, 'user_update_context_usage', {
        token_id: tokenId,
        context_id: contextId,
        tokens_used: tokensUsed
    });
};