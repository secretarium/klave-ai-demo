/**
 * Platform SDK - Complete SDK Interface
 * 
 * Exports all platform SDK functions mapped from platform/crates/klave/wit/sdk/sdk.wit
 * Provides both connection-wrapped and direct access to all 105 SDK functions.
 * Includes high-level AI operations with built-in connection management.
 */

// Connection management
export * from './connection.js';

// Transaction operations (write/modify state)
export * from './transactional.js';

// Query operations (read state)
export * from './query.js';

// Re-export with connection wrappers for convenience
import { withConnection } from './connection.js';
import * as transactions from './transactional.js';
import * as queries from './query.js';

/**
 * All transaction operations wrapped with connection management
 */
export const withConnectionTx = {
    // User routes
    addUserTransaction: (user, fqdn, transactionName) => 
        withConnection(user, () => transactions.addUserTransaction(fqdn, transactionName)),

    // Ledger operations
    writeLedger: (user, fqdn, table, key, value) => 
        withConnection(user, () => transactions.writeLedger(fqdn, table, key, value)),
    removeFromLedger: (user, fqdn, table, key) => 
        withConnection(user, () => transactions.removeFromLedger(fqdn, table, key)),

    // Crypto key management
    generateKey: (user, fqdn, keyName, algorithm, algoMetadata, extractable, usages) => 
        withConnection(user, () => transactions.generateKey(fqdn, keyName, algorithm, algoMetadata, extractable, usages)),
    importKey: (user, fqdn, keyName, keyFormat, keyData, algorithm, algoMetadata, extractable, usages) => 
        withConnection(user, () => transactions.importKey(fqdn, keyName, keyFormat, keyData, algorithm, algoMetadata, extractable, usages)),
    deriveKey: (user, fqdn, baseKeyName, derivationAlgorithm, derivationMetadata, derivedKeyAlgorithm, derivedKeyMetadata, extractable, usages) => 
        withConnection(user, () => transactions.deriveKey(fqdn, baseKeyName, derivationAlgorithm, derivationMetadata, derivedKeyAlgorithm, derivedKeyMetadata, extractable, usages)),
    saveKey: (user, fqdn, keyName) => 
        withConnection(user, () => transactions.saveKey(fqdn, keyName)),
    persistKey: (user, fqdn, keyPersistParams) => 
        withConnection(user, () => transactions.persistKey(fqdn, keyPersistParams)),
    deleteKey: (user, fqdn, keyName) => 
        withConnection(user, () => transactions.deleteKey(fqdn, keyName)),

    // Simple crypto generation
    generateSimpleEncryptionKey: (user, fqdn, keyName) => 
        withConnection(user, () => transactions.generateSimpleEncryptionKey(fqdn, keyName)),
    generateSimpleSigningKey: (user, fqdn, keyName) => 
        withConnection(user, () => transactions.generateSimpleSigningKey(fqdn, keyName)),
    
    // PostgreSQL operations
    sqlExec: (user, fqdn, connection, command) => 
        withConnection(user, () => transactions.sqlExec(fqdn, connection, command)),

    // Graph operations
    graphSaveComponent: (user, fqdn, componentJson) => 
        withConnection(user, () => transactions.graphSaveComponent(fqdn, componentJson)),
    graphLoadByName: (user, fqdn, modelName) => 
        withConnection(user, () => transactions.graphLoadByName(fqdn, modelName)),
    graphUnloadByName: (user, fqdn, modelName) => 
        withConnection(user, () => transactions.graphUnloadByName(fqdn, modelName)),
    graphInitExecutionContext: (user, fqdn, inputJson) => 
        withConnection(user, () => transactions.graphInitExecutionContext(fqdn, inputJson)),
    graphDeleteExecutionContext: (user, fqdn, contextName) => 
        withConnection(user, () => transactions.graphDeleteExecutionContext(fqdn, contextName)),
    graphDeleteAllExecutionContexts: (user, fqdn) => 
        withConnection(user, () => transactions.graphDeleteAllExecutionContexts(fqdn)),

    // Inference operations
    inferenceAddPrompt: (user, fqdn, contextName, userPrompt) => 
        withConnection(user, () => transactions.inferenceAddPrompt(fqdn, contextName, userPrompt)),
    inferenceAddFrame: (user, fqdn, contextName, userPrompt, frameBytesB64) => 
        withConnection(user, () => transactions.inferenceAddFrame(fqdn, contextName, userPrompt, frameBytesB64)),
    inferenceIngest: (user, fqdn, contextName, tokenIds) => 
        withConnection(user, () => transactions.inferenceIngest(fqdn, contextName, tokenIds)),

    // LightGBM operations
    loadLightgbmModel: (user, fqdn, name, model) => 
        withConnection(user, () => transactions.loadLightgbmModel(fqdn, name, model)),
    unloadLightgbmModel: (user, fqdn, name) => 
        withConnection(user, () => transactions.unloadLightgbmModel(fqdn, name)),

    // Subscription operations
    startRecording: (user, fqdn) => 
        withConnection(user, () => transactions.startRecording(fqdn)),
    stopRecording: (user, fqdn) => 
        withConnection(user, () => transactions.stopRecording(fqdn)),

    // MCP operations
    mcpUpdateTools: (user, fqdn, serverId, tools) => 
        withConnection(user, () => transactions.mcpUpdateTools(fqdn, serverId, tools)),
    mcpSessionUpdate: (user, fqdn, sessionId, tool_name, enabled) =>
        withConnection(user, () => transactions.mcpSessionUpdate(fqdn, sessionId, tool_name, enabled)),
    mcpInstallNode: (user, fqdn) => 
        withConnection(user, () => transactions.mcpInstallNode(fqdn)),

    mcpServerCreate: (user, fqdn, serverConfig) => 
        withConnection(user, () => transactions.mcpServerCreate(fqdn, serverConfig)),
    mcpServerCreateForUser: (user, fqdn, serverConfig, tokenId) => 
        withConnection(user, () => transactions.mcpServerCreateForUser(fqdn, serverConfig, tokenId)),

    // RAG operations
    pgsqlCreate: (user, fqdn, host, dbname, dbUser, password) => 
        withConnection(user, () => transactions.pgsqlCreate(fqdn, host, dbname, dbUser, password)),
    pgsqlDelete: (user, fqdn, databaseId) => 
        withConnection(user, () => transactions.pgsqlDelete(fqdn, databaseId)),
    ragCreate: (user, fqdn, jwtToken, databaseId, modelName, ragName, toolName, chunkLength = 512, description = "") => 
        withConnection(user, () => transactions.ragCreate(fqdn, jwtToken, databaseId, modelName, ragName, toolName, chunkLength, description)),
    ragDelete: (user, fqdn, jwtToken, ragId) => 
        withConnection(user, () => transactions.ragDelete(fqdn, jwtToken, ragId)),
    ragAddDocument: (user, fqdn, jwtToken, ragId, document, nbTokensPerChunk = null, overlapRatio = null, chunkStrategy = null, ocrId = null, useOcr = false, maxBatch = 1000) => 
        withConnection(user, () => transactions.ragAddDocument(fqdn, jwtToken, ragId, document, nbTokensPerChunk, overlapRatio, chunkStrategy, ocrId, useOcr, maxBatch)),
    ragDeleteDocument: (user, fqdn, jwtToken, ragId, documentId) => 
        withConnection(user, () => transactions.ragDeleteDocument(fqdn, jwtToken, ragId, documentId)),

    ocrCreate: (user, fqdn, host) => 
        withConnection(user, () => transactions.ocrCreate(fqdn, host)),
    ocrDelete: (user, fqdn, ocrId) => 
        withConnection(user, () => transactions.ocrDelete(fqdn, ocrId)),    


    userRegisterToken: (user, fqdn, tokenId) => 
        withConnection(user, () => transactions.userRegisterToken(fqdn, tokenId)),  
    userAssociateContext: (user, fqdn, tokenId, contextId, contextName, sessionIds) =>
        withConnection(user, () => transactions.userAssociateContext(fqdn, tokenId, contextId, contextName, sessionIds)),
};

/**
 * All query operations wrapped with connection management
 */
export const withConnectionQuery = {
    // User routes
    addUserQuery: (user, fqdn, queryName) => 
        withConnection(user, () => queries.addUserQuery(fqdn, queryName)),
    
    // Context operations
    queryContext: (user, fqdn, param) => 
        withConnection(user, () => queries.queryContext(fqdn, param)),
    
    // Ledger operations
    readLedger: (user, fqdn, table, key) => 
        withConnection(user, () => queries.readLedger(fqdn, table, key)),
    
    // Crypto operations
    keyExists: (user, fqdn, keyName) => 
        withConnection(user, () => queries.keyExists(fqdn, keyName)),
    exportKey: (user, fqdn, keyName, keyFormat) => 
        withConnection(user, () => queries.exportKey(fqdn, keyName, keyFormat)),
    getPublicKey: (user, fqdn, keyName) => 
        withConnection(user, () => queries.getPublicKey(fqdn, keyName)),
    getPublicKeyAsCryptokey: (user, fqdn, keyName) => 
        withConnection(user, () => queries.getPublicKeyAsCryptokey(fqdn, keyName)),
    loadKey: (user, fqdn, keyName) => 
        withConnection(user, () => queries.loadKey(fqdn, keyName)),
    
    // Crypto processing
    encrypt: (user, fqdn, keyName, encryptAlgoId, encryptMetadata, plainTxt) => 
        withConnection(user, () => queries.encrypt(fqdn, keyName, encryptAlgoId, encryptMetadata, plainTxt)),
    decrypt: (user, fqdn, keyName, decryptAlgoId, decryptMetadata, cipherTxt) => 
        withConnection(user, () => queries.decrypt(fqdn, keyName, decryptAlgoId, decryptMetadata, cipherTxt)),
    sign: (user, fqdn, keyName, signAlgoId, signMetadata, txt) => 
        withConnection(user, () => queries.sign(fqdn, keyName, signAlgoId, signMetadata, txt)),
    verify: (user, fqdn, keyName, signAlgoId, signMetadata, txt, signature) => 
        withConnection(user, () => queries.verify(fqdn, keyName, signAlgoId, signMetadata, txt, signature)),
    digest: (user, fqdn, algoId, hashMetadata, txt) => 
        withConnection(user, () => queries.digest(fqdn, algoId, hashMetadata, txt)),
    unwrapKey: (user, fqdn, decryptKeyName, decryptAlgoId, decryptMetadata, keyNameToImport, keyFormat, wrappedKeyData, algorithm, algoMetadata, extractable, usages) => 
        withConnection(user, () => queries.unwrapKey(fqdn, decryptKeyName, decryptAlgoId, decryptMetadata, keyNameToImport, keyFormat, wrappedKeyData, algorithm, algoMetadata, extractable, usages)),
    wrapKey: (user, fqdn, keyNameToExport, keyFormat, encryptKeyName, encryptAlgoId, encryptMetadata) => 
        withConnection(user, () => queries.wrapKey(fqdn, keyNameToExport, keyFormat, encryptKeyName, encryptAlgoId, encryptMetadata)),
    
    // Simple crypto
    simpleEncrypt: (user, fqdn, keyName, plainTxt) => 
        withConnection(user, () => queries.simpleEncrypt(fqdn, keyName, plainTxt)),
    simpleDecrypt: (user, fqdn, keyName, cipherTxt) => 
        withConnection(user, () => queries.simpleDecrypt(fqdn, keyName, cipherTxt)),
    simpleSign: (user, fqdn, keyName, txt) => 
        withConnection(user, () => queries.simpleSign(fqdn, keyName, txt)),
    simpleVerify: (user, fqdn, keyName, txt, signature) => 
        withConnection(user, () => queries.simpleVerify(fqdn, keyName, txt, signature)),
    simpleDigest: (user, fqdn, txt) => 
        withConnection(user, () => queries.simpleDigest(fqdn, txt)),
    
    // Random operations
    getRandomBytes: (user, fqdn, len) => 
        withConnection(user, () => queries.getRandomBytes(fqdn, len)),
    
    // HTTP operations
    httpsQuery: (user, fqdn, request) => 
        withConnection(user, () => queries.httpsQuery(fqdn, request)),
    
    // Attestation operations
    getQuote: (user, fqdn, challenge) => 
        withConnection(user, () => queries.getQuote(fqdn, challenge)),
    verifyQuote: (user, fqdn, currentTime, quoteBinary) => 
        withConnection(user, () => queries.verifyQuote(fqdn, currentTime, quoteBinary)),
    
    // PostgreSQL operations
    connectionOpen: (user, fqdn, uri) => 
        withConnection(user, () => queries.connectionOpen(fqdn, uri)),
    sqlQuery: (user, fqdn, connection, query) => 
        withConnection(user, () => queries.sqlQuery(fqdn, connection, query)),
    
    // Graph operations
    graphModels: (user, fqdn) => 
        withConnection(user, () => queries.graphModels(fqdn)),
    graphTokenizers: (user, fqdn) => 
        withConnection(user, () => queries.graphTokenizers(fqdn)),
    graphModelNEmbd: (user, fqdn, modelName) => 
        withConnection(user, () => queries.graphModelNEmbd(fqdn, modelName)),
    
    // Inference operations
    inferenceGetPiece: (user, fqdn, contextName) => 
        withConnection(user, () => queries.inferenceGetPiece(fqdn, contextName)),
    inferenceGetPieces: (user, fqdn, contextName, nbPieces) => 
        withConnection(user, () => queries.inferenceGetPieces(fqdn, contextName, nbPieces)),
    inferenceModelNEmbd: (user, fqdn, contextName) => 
        withConnection(user, () => queries.inferenceModelNEmbd(fqdn, contextName)),
    inferenceGetAggregateEmbeddings: (user, fqdn, contextName, windowSize, aggRule) => 
        withConnection(user, () => queries.inferenceGetAggregateEmbeddings(fqdn, contextName, windowSize, aggRule)),
    inferenceEncode: (user, fqdn, contextName, prompt) => 
        withConnection(user, () => queries.inferenceEncode(fqdn, contextName, prompt)),
    inferenceDecode: (user, fqdn, contextName, tokenIds) => 
        withConnection(user, () => queries.inferenceDecode(fqdn, contextName, tokenIds)),
    
    // LightGBM operations
    inferFromLightgbmModel: (user, fqdn, name, data, nbOutputs) => 
        withConnection(user, () => queries.inferFromLightgbmModel(fqdn, name, data, nbOutputs)),
    
    // Query utilities
    queryUntil: (user, fqdn, operation, params, condition) => 
        withConnection(user, () => queries.queryUntil(fqdn, operation, params, condition)),
    
    // Notifications
    notify: (user, fqdn, msg) => 
        withConnection(user, () => queries.notify(fqdn, msg)),
    notifyError: (user, fqdn, msg) => 
        withConnection(user, () => queries.notifyError(fqdn, msg)),
    onSuccessNotify: (user, fqdn, msg) => 
        withConnection(user, () => queries.onSuccessNotify(fqdn, msg)),
    
    // MCP Client operations
    mcpServerList: (user, fqdn) => 
        withConnection(user, () => queries.mcpServerList(fqdn)),
    mcpServerListForUser: (user, fqdn, tokenId) => 
        withConnection(user, () => queries.mcpServerListForUser(fqdn, tokenId)),
    mcpCapabilitiesList: (user, fqdn, serverId) => 
        withConnection(user, () => queries.mcpCapabilitiesList(fqdn, serverId)),
    mcpSessionInitialize: (user, fqdn, serverId, capabilities) => 
        withConnection(user, () => queries.mcpSessionInitialize(fqdn, serverId, capabilities)),
    mcpSessionStatus: (user, fqdn, sessionId) => 
        withConnection(user, () => queries.mcpSessionStatus(fqdn, sessionId)),
    mcpClientToolList: (user, fqdn, sessionId) => 
        withConnection(user, () => queries.mcpClientToolList(fqdn, sessionId)),
    mcpClientToolCall: (user, fqdn, sessionId, toolName, toolArgs) => 
        withConnection(user, () => queries.mcpClientToolCall(fqdn, sessionId, toolName, toolArgs)),
    mcpResourceList: (user, fqdn, sessionId) => 
        withConnection(user, () => queries.mcpResourceList(fqdn, sessionId)),
    mcpResourceRead: (user, fqdn, sessionId, uri) => 
        withConnection(user, () => queries.mcpResourceRead(fqdn, sessionId, uri)),

    // MCP Server operations
    mcpInitialize: (user, fqdn, clientConfig) => 
        withConnection(user, () => queries.mcpInitialize(fqdn, clientConfig)),
    mcpInitialized: (user, fqdn) => 
        withConnection(user, () => queries.mcpInitialized(fqdn)),
    mcpServerToolList: (user, fqdn) => 
        withConnection(user, () => queries.mcpServerToolList(fqdn)),
    mcpServerToolCall: (user, fqdn, toolName, toolArgs) => 
        withConnection(user, () => queries.mcpServerToolCall(fqdn, toolName, toolArgs)),
    
    // RAG operations (read)
    pgsqlList: (user, fqdn) => 
        withConnection(user, () => queries.pgsqlList(fqdn)),
    ragList: (user, fqdn, jwtToken) => 
        withConnection(user, () => queries.ragList(fqdn, jwtToken)),
    ragDocumentList: (user, fqdn, ragId, jwtToken) => 
        withConnection(user, () => queries.ragDocumentList(fqdn, ragId, jwtToken)),

    // User operations
    userGetContexts: (user, fqdn, tokenId) => 
        withConnection(user, () => queries.userGetContexts(fqdn, tokenId)),
    userGetSessions: (user, fqdn, tokenId) =>
        withConnection(user, () => queries.userGetSessions(fqdn, tokenId)),
};
