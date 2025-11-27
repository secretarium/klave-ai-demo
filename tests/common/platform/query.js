/**
 * Platform SDK - Query Operations
 * 
 * All read operations from the platform SDK that don't modify state.
 * These operations use klaveQuery for data retrieval.
 */

import { klaveQuery, klaveQueryUntil } from '../../../klave_network.js';

// ========================
// USER ROUTE REGISTRATION
// ========================

export const addUserQuery = async (fqdn, queryName) => {
    return await klaveQuery(fqdn, 'add_user_query', { query_name: queryName });
};

// ========================
// CONTEXT OPERATIONS
// ========================

export const queryContext = async (fqdn, param) => {
    return await klaveQuery(fqdn, 'query_context', { param });
};

// ========================
// LEDGER OPERATIONS (READ)
// ========================

export const readLedger = async (fqdn, table, key) => {
    return await klaveQuery(fqdn, 'read_ledger', {
        table,
        key: Array.from(key)
    });
};

// ========================
// CRYPTO OPERATIONS (READ)
// ========================

export const keyExists = async (fqdn, keyName) => {
    return await klaveQuery(fqdn, 'key_exists', { key_name: keyName });
};

export const exportKey = async (fqdn, keyName, keyFormat) => {
    return await klaveQuery(fqdn, 'export_key', {
        key_name: keyName,
        key_format: keyFormat
    });
};

export const getPublicKey = async (fqdn, keyName) => {
    return await klaveQuery(fqdn, 'get_public_key', { key_name: keyName });
};

export const getPublicKeyAsCryptokey = async (fqdn, keyName) => {
    return await klaveQuery(fqdn, 'get_public_key_as_cryptokey', { key_name: keyName });
};

export const loadKey = async (fqdn, keyName) => {
    return await klaveQuery(fqdn, 'load_key', { key_name: keyName });
};

// ========================
// CRYPTO OPERATIONS (PROCESSING)
// ========================

export const encrypt = async (fqdn, keyName, encryptAlgoId, encryptMetadata, plainTxt) => {
    return await klaveQuery(fqdn, 'encrypt', {
        key_name: keyName,
        encrypt_algo_id: encryptAlgoId,
        encrypt_metadata: encryptMetadata,
        plain_txt: Array.from(plainTxt)
    });
};

export const decrypt = async (fqdn, keyName, decryptAlgoId, decryptMetadata, cipherTxt) => {
    return await klaveQuery(fqdn, 'decrypt', {
        key_name: keyName,
        decrypt_algo_id: decryptAlgoId,
        decrypt_metadata: decryptMetadata,
        cipher_txt: Array.from(cipherTxt)
    });
};

export const sign = async (fqdn, keyName, signAlgoId, signMetadata, txt) => {
    return await klaveQuery(fqdn, 'sign', {
        key_name: keyName,
        sign_algo_id: signAlgoId,
        sign_metadata: signMetadata,
        txt: Array.from(txt)
    });
};

export const verify = async (fqdn, keyName, signAlgoId, signMetadata, txt, signature) => {
    return await klaveQuery(fqdn, 'verify', {
        key_name: keyName,
        sign_algo_id: signAlgoId,
        sign_metadata: signMetadata,
        txt: Array.from(txt),
        signature: Array.from(signature)
    });
};

export const digest = async (fqdn, algoId, hashMetadata, txt) => {
    return await klaveQuery(fqdn, 'digest', {
        algo_id: algoId,
        hash_metadata: hashMetadata,
        txt: Array.from(txt)
    });
};

export const unwrapKey = async (fqdn, decryptKeyName, decryptAlgoId, decryptMetadata, keyNameToImport, keyFormat, wrappedKeyData, algorithm, algoMetadata, extractable, usages) => {
    return await klaveQuery(fqdn, 'unwrap_key', {
        decrypt_key_name: decryptKeyName,
        decrypt_algo_id: decryptAlgoId,
        decrypt_metadata: decryptMetadata,
        key_name_to_import: keyNameToImport,
        key_format: keyFormat,
        wrapped_key_data: Array.from(wrappedKeyData),
        algorithm,
        algo_metadata: algoMetadata,
        extractable,
        usages: Array.from(usages)
    });
};

export const wrapKey = async (fqdn, keyNameToExport, keyFormat, encryptKeyName, encryptAlgoId, encryptMetadata) => {
    return await klaveQuery(fqdn, 'wrap_key', {
        key_name_to_export: keyNameToExport,
        key_format: keyFormat,
        encrypt_key_name: encryptKeyName,
        encrypt_algo_id: encryptAlgoId,
        encrypt_metadata: encryptMetadata
    });
};

// ========================
// SIMPLE CRYPTO OPERATIONS
// ========================

export const simpleEncrypt = async (fqdn, keyName, plainTxt) => {
    return await klaveQuery(fqdn, 'simple_encrypt', {
        key_name: keyName,
        plain_txt: Array.from(plainTxt)
    });
};

export const simpleDecrypt = async (fqdn, keyName, cipherTxt) => {
    return await klaveQuery(fqdn, 'simple_decrypt', {
        key_name: keyName,
        cipher_txt: Array.from(cipherTxt)
    });
};

export const simpleSign = async (fqdn, keyName, txt) => {
    return await klaveQuery(fqdn, 'simple_sign', {
        key_name: keyName,
        txt: Array.from(txt)
    });
};

export const simpleVerify = async (fqdn, keyName, txt, signature) => {
    return await klaveQuery(fqdn, 'simple_verify', {
        key_name: keyName,
        txt: Array.from(txt),
        signature: Array.from(signature)
    });
};

export const simpleDigest = async (fqdn, txt) => {
    return await klaveQuery(fqdn, 'simple_digest', {
        txt: Array.from(txt)
    });
};

// ========================
// RANDOM OPERATIONS
// ========================

export const getRandomBytes = async (fqdn, len) => {
    return await klaveQuery(fqdn, 'get_random_bytes', { len });
};

// ========================
// HTTP OPERATIONS
// ========================

export const httpsQuery = async (fqdn, request) => {
    return await klaveQuery(fqdn, 'https_query', { request });
};

// ========================
// ATTESTATION OPERATIONS
// ========================

export const getQuote = async (fqdn, challenge) => {
    return await klaveQuery(fqdn, 'get_quote', {
        challenge: Array.from(challenge)
    });
};

export const verifyQuote = async (fqdn, currentTime, quoteBinary) => {
    return await klaveQuery(fqdn, 'verify_quote', {
        current_time: currentTime,
        quote_binary: Array.from(quoteBinary)
    });
};

// ========================
// POSTGRESQL OPERATIONS (READ)
// ========================

export const connectionOpen = async (fqdn, uri) => {
    return await klaveQuery(fqdn, 'connection_open', { uri });
};

export const sqlQuery = async (fqdn, connection, query) => {
    return await klaveQuery(fqdn, 'sql_query', { connection, query });
};

// ========================
// GRAPH OPERATIONS (READ)
// ========================

export const graphModels = async (fqdn) => {
    return await klaveQuery(fqdn, 'graph_models', {});
};

export const graphTokenizers = async (fqdn) => {
    return await klaveQuery(fqdn, 'graph_tokenizers', {});
};

export const graphModelNEmbd = async (fqdn, modelName) => {
    return await klaveQuery(fqdn, 'graph_model_n_embd', { model_name: modelName });
};

// ========================
// INFERENCE OPERATIONS (READ)
// ========================

export const inferenceGetPiece = async (fqdn, contextName) => {
    return await klaveQuery(fqdn, 'inference_get_piece', { context_name: contextName });
};

export const inferenceModelNEmbd = async (fqdn, contextName) => {
    return await klaveQuery(fqdn, 'inference_model_n_embd', { context_name: contextName });
};

export const inferenceGetAggregateEmbeddings = async (fqdn, contextName, windowSize, aggRule) => {
    return await klaveQuery(fqdn, 'inference_get_aggregate_embeddings', {
        context_name: contextName,
        window_size: windowSize,
        agg_rule: aggRule
    });
};

export const inferenceEncode = async (fqdn, contextName, prompt) => {
    return await klaveQuery(fqdn, 'inference_encode', {
        context_name: contextName,
        prompt: Array.from(prompt)
    });
};

export const inferenceDecode = async (fqdn, contextName, tokenIds) => {
    return await klaveQuery(fqdn, 'inference_decode', {
        context_name: contextName,
        token_ids: Array.from(tokenIds)
    });
};

// ========================
// LIGHTGBM MODEL OPERATIONS (READ)
// ========================

export const inferFromLightgbmModel = async (fqdn, name, data, nbOutputs) => {
    return await klaveQuery(fqdn, 'infer_from_lightgbm_model', {
        name,
        data,
        nb_outputs: nbOutputs
    });
};

// ========================
// QUERY UTILITY FUNCTIONS
// ========================

/**
 * Continuously query until a condition is met
 * @param {string} operation - SDK operation name
 * @param {object} params - Parameters for the operation
 * @param {Function} condition - Function that returns true when done
 * @returns {Promise<any>} Final result
 */
export const queryUntil = async (fqdn, operation, params, condition) => {
    return await klaveQueryUntil(fqdn, operation, params, condition);
};

// ========================
// NOTIFICATION OPERATIONS
// ========================

export const notify = async (fqdn, msg) => {
    return await klaveQuery(fqdn, 'notify', { msg });
};

export const notifyError = async (fqdn, msg) => {
    return await klaveQuery(fqdn, 'notify_error', { msg });
};

export const onSuccessNotify = async (fqdn, msg) => {
    return await klaveQuery(fqdn, 'on_success_notify', { msg });
};

// ========================
// MCP CLIENT OPERATIONS (READ)
// ========================

export const mcpServerList = async (fqdn) => {
    return await klaveQuery(fqdn, 'mcp_server_list', {});
};

export const mcpServerListForUser = async (fqdn, tokenId) => {
    return await klaveQuery(fqdn, 'mcp_server_list_for_user', {
        user_id: tokenId
    });
}

export const mcpCapabilitiesList = async (fqdn, serverId) => {
    return await klaveQuery(fqdn, 'mcp_capabilities_list', { server_id: serverId });
};

export const mcpSessionInitialize = async (fqdn, serverId, capabilities) => {
    return await klaveQuery(fqdn, 'mcp_session_initialize', { server_id: serverId, capabilities });
};

export const mcpSessionStatus = async (fqdn, sessionId) => {
    return await klaveQuery(fqdn, 'mcp_session_status', { session_id: sessionId });
};

export const mcpClientToolList = async (fqdn, sessionId) => {
    return await klaveQuery(fqdn, 'mcp_tool_list', { session_id: sessionId });
};

export const mcpClientToolCall = async (fqdn, sessionId, toolName, toolArgs) => {
    return await klaveQuery(fqdn, 'mcp_tool_call', {
        session_id: sessionId,
        tool_name: toolName,
        arguments: toolArgs
    });
};

export const mcpResourceList = async (fqdn, sessionId) => {
    return await klaveQuery(fqdn, 'mcp_resource_list', { session_id: sessionId });
};

export const mcpResourceRead = async (fqdn, sessionId, uri) => {
    return await klaveQuery(fqdn, 'mcp_resource_read', { session_id: sessionId, uri });
};

// ========================
// MCP CLIENT OPERATIONS (READ)
// ========================

export const mcpInitialize = async (fqdn, protocolVersion, capabilities, clientInfo) => {
    return await klaveQuery(fqdn, 'mcp_initialize', {
        protocol_version: protocolVersion,
        capabilities: capabilities,
        client_info: clientInfo
    });
};

export const mcpInitialized = async (fqdn) => {
    return await klaveQuery(fqdn, 'mcp_initialized', {});
};

export const mcpServerToolList = async (fqdn) => {
    return await klaveQuery(fqdn, 'mcp_tool_list', {});
};

export const mcpServerToolCall = async (fqdn, toolName, toolArgs) => {
    return await klaveQuery(fqdn, 'mcp_tool_call', {
        name: toolName,
        args: toolArgs
    });
};

// ========================
// RAG OPERATIONS (READ)
// ========================

export const pgsqlList = async (fqdn) => {
    return await klaveQuery(fqdn, 'pgsql_list', {});
};

export const ragList = async (fqdn, jwtToken) => {
    return await klaveQuery(fqdn, 'rag_list', {
        jwt_token: jwtToken
    });
};

export const ragDocumentList = async (fqdn, ragId, jwtToken) => {
    return await klaveQuery(fqdn, 'rag_document_list', {
        jwt_token: jwtToken,
        rag_id: ragId
    });
};

// ========================
// LLM CONTEXT OPERATIONS
// ========================

export const llmContextCreate = async (fqdn, contextConfig) => {
    return await klaveQuery(fqdn, 'llm_context_create', contextConfig);
};

export const llmContextSendPrompt = async (fqdn, params) => {
    return await klaveQuery(fqdn, 'llm_context_send_prompt', params);
};

export const llmContextGetResponse = async (fqdn, params) => {
    return await klaveQuery(fqdn, 'llm_context_get_response', params);
};

export const llmContextGetMessages = async (fqdn, params) => {
    return await klaveQuery(fqdn, 'llm_context_get_messages', params);
};

export const llmContextGetParameters = async (fqdn, params) => {
    return await klaveQuery(fqdn, 'llm_context_get_parameters', params);
};

export const llmContextDelete = async (fqdn, params) => {
    return await klaveQuery(fqdn, 'llm_context_delete', params);
};

export const llmContextAddTools = async (fqdn, params) => {
    return await klaveQuery(fqdn, 'llm_context_add_tools', params);
};

export const llmContextGetCumulativeUsageMetrics = async (fqdn, params) => {
    return await klaveQuery(fqdn, 'llm_context_get_cumulative_usage_metrics', params);
};

export const llmContextGetUsageMetricsHistory = async (fqdn, params) => {
    return await klaveQuery(fqdn, 'llm_context_get_usage_metrics_history', params);
};

// ========================

export const userGetContexts = async (fqdn, tokenId) => {
    return await klaveQuery(fqdn, 'user_get_contexts', { token_id: tokenId });
};

export const userGetSessions = async (fqdn, tokenId) => {
    return await klaveQuery(fqdn, 'user_get_sessions', { token_id: tokenId });
};