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
import { version } from 'os';
import { detectToolCall, extractCoreToolCall } from '../common/gpt-oss/gpt_oss_utils.js';
import { randomBytes } from 'crypto';

// Mistral 24B model configuration for financial MCP (proven to work well with tool calling)
const MISTRAL_24B_MODEL_CONFIG = {
    name: "Mistral-Small-24B-Instruct-2501-Q6_K_L.gguf",
    metadata: {
        type: "Model",
        local_path: process.env.THRANDUIL2_MODEL_NAME,
        url: process.env.THRANDUIL2_MODEL_NAME,
        description: {
            brief: "Powerful, efficient 24 billion parameter open-source language model for text generation and chat.",
            task: "text-generation"
        },
        format: "Gguf",
        engine_type: "TdxLlamaCpp",
        engine_config: {
            multimodal: false,
            server_name: process.env.THRANDUIL2_LLAMA_SERVER,
            server_port: process.env.THRANDUIL2_LLAMA_PORT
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

// Mistral 24B model configuration for financial MCP (proven to work well with tool calling)
const GPT_OSS_120B_MODEL_CONFIG = {
    name: "GPT-OSS-120B",
    metadata: {
        type: "Model",
        local_path: process.env.NVIDIA_MODEL_NAME,
        url: process.env.NVIDIA_MODEL_NAME,
        description: {
            brief: "Powerful, efficient 24 billion parameter open-source language model for text generation and chat.",
            task: "text-generation"
        },
        format: "Gguf",
        engine_type: "TdxLlamaCpp",
        engine_config: {
            multimodal: false,
            server_name: process.env.NVIDIA_LLAMA_SERVER,
            server_port: process.env.NVIDIA_LLAMA_PORT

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
    model_name: GPT_OSS_120B_MODEL_CONFIG.name,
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
    databaseName: process.env.RAG_DB_NAME,
    level1Name: process.env.RAG_DB_NAME + "_level1",
    level2Name: process.env.RAG_DB_NAME + "_level2"
};

// MCP Client configuration
const MCP_CLIENT_CONFIG = { 
    name: "klave-ai-mcp-client",
    version: "1.0.0",
};

// RAG MCP server configuration
const SECRETARIUM_RAG_MCP_SERVER = {
    name: "secretarium-knowledge-base",
    url: "https://jyq9wjf3pb-jeremie.secretarium.org:14544/https-to-scp",
    auth_type: "None",
    auth_config: {
        auth_type: "None",
        token: null,
        username: null,
        password: null
    },
    init_config: {
        protocolVersion: "2024-11-05",
        capabilities: {
            roots: { list_changed: false },
            sampling: {}
        },
        clientInfo: {
            name: MCP_CLIENT_CONFIG.name,
            version: MCP_CLIENT_CONFIG.version
        }
    },
    description: {
        brief: "Klave MCP server for Secretarium RAG",
        is_rag: true
    }
};

// Polygon MCP server configuration
const POLYGON_MCP_SERVER = {
    name: "pipedream-polygon-mcp",
    url: "https://mcp.pipedream.net/" + process.env.POLYGON_API_KEY + "/polygon",
    auth_type: process.env.POLYGON_API_KEY ? "ApiKey" : "None",
    auth_config: {
        auth_type: process.env.POLYGON_API_KEY ? "ApiKey" : "None",
        token: process.env.POLYGON_API_KEY || null,
        username: null,
        password: null
    },
    init_config: {
        protocolVersion: "2024-11-05",
        capabilities: {
            roots: { list_changed: false },
            sampling: {}
        },
        clientInfo: {
            name: "Klave MCP Client",
            version: "1.0.0"
        }
    },
    description: {
        brief: "Pipedream MCP server for Polygon Financial API",
        is_rag: false
    }
};

// News API MCP server configuration
const NEWS_API_MCP_SERVER = {
    name: "pipedream-news-api-mcp",
    url: "https://mcp.pipedream.net/" + process.env.NEWS_API_KEY + "/newsapi",
    auth_type: process.env.NEWS_API_KEY ? "ApiKey" : "None",
    auth_config: {
        auth_type: process.env.NEWS_API_KEY ? "ApiKey" : "None",
        token: process.env.NEWS_API_KEY || null,
        username: null,
        password: null
    },
    init_config: {
        protocolVersion: "2024-11-05",
        capabilities: {
            roots: { list_changed: false },
            sampling: {}
        },
        clientInfo: {
            name: "Klave MCP Client",
            version: "1.0.0"
        }
    },
    description: {
        brief: "Pipedream MCP server for News API",
        is_rag: false
    }
};

const MCP_CLIENT_CONTEXT_CONFIG = {
    model_name: GPT_OSS_120B_MODEL_CONFIG.name,
    context_name: "klave-rag-mcp-server-demo-" + Date.now(),
    system_prompt: `You are a highly capable AI assistant connected to a suite of external services via the Model Context Protocol (MCP). Your primary function is to use the available tools to fulfill user requests accurately and efficiently.\n\n\
Here are your core instructions:\n\n\
1.  **Understand User Intent:** Carefully analyze the user's request to determine their underlying goal.\n\
2.  **Discover and Select Tools:** You have access to a variety of tools provided by different MCP servers. The descriptions of these tools will be made available to you. Your task is to identify the most appropriate tool or sequence of tools to accomplish the user's request.\n\
3.  **Execute Tools:** Use the tool-calling mechanism to invoke the selected tools. You must provide all necessary arguments as specified in the tool's schema.\n\
4.  **Synthesize Information:** After a tool returns its result, integrate that information to form a complete and coherent response for the user. Do not simply output the raw tool result.\n\
5.  **Prioritize Tool Use:** Always attempt to solve the user's request by calling a tool before attempting to generate a response from your own knowledge. If a tool is available that can address the request, you must use it. If no tools have been described or provided, then do not try to use hypothetical tools and DO NOT ASSUME A TOOL EXISTS IF NOT DESCRIBED, just provide an answer based on your training.\n\
6.  **Handle Ambiguity:** If the user's request is ambiguous, ask clarifying questions to get the information you need to select and use a tool correctly.\n\
7.  **Adapt to New Capabilities:** You should be able to adapt to new tools, resources, and prompts as they become available from different MCP servers. You will be provided with the latest list of capabilities for each session.\n\n\
Your goal is to be a resourceful, context-aware agent that leverages external systems to provide the most accurate and up-to-date information possible.\
Today is ${new Date().toLocaleDateString()}.`,
    overrides: { 
        temperature: 0.0, // Lower temperature for more factual responses
        embeddings: false,
        persistence : {
            db_host: process.env.LLAMA_DB_HOST,
            db_name: process.env.LLAMA_DB_NAME,
            db_user: process.env.LLAMA_DB_USER,
            db_password: process.env.LLAMA_DB_PASSWORD,
            enable_persistence: false
        }
    }
};

/**
 * Create execution context for RAG (using persistent connection)
 */
const createMcpClientExecutionContext = async (fqdn, contextConfig) => {
    console.log(`🔧 Creating MCP Client execution context: ${contextConfig.context_name}`);

    let graph_ctx_id = await transactions.graphInitExecutionContext(fqdn, contextConfig);
    console.log('Graph context ID:', graph_ctx_id);
    return graph_ctx_id;
};

/**
 * Setup MCP server
 */
const setupMCPServer = async (user, fqdn, mcp_server, token_id) => {
    console.log("📈 Setting up MCP server...");

    try {
        // Create MCP server
        let serverId;
        if (token_id !== null) {
            console.log("Setting up MCP server for single user...");
            let result = await withConnectionTx.mcpServerCreateForUser(user, fqdn, mcp_server, token_id);
            serverId = result.server_id;
        } else {
            serverId = await withConnectionTx.mcpServerCreate(user, fqdn, mcp_server);
        }
        console.log(`RAG MCP server created: ${serverId ? '✅' : '❌'}`);

        if (!serverId) {
            throw new Error("Failed to create RAG MCP server");
        }

        // Get server capabilities
        const capabilities = await withConnectionQuery.mcpCapabilitiesList(user, fqdn, serverId);
        console.log(`Server capabilities retrieved: ${capabilities ? '✅' : '❌'}`);

        // Initialize MCP session
        const sessionResult = await withConnectionQuery.mcpSessionInitialize(user, fqdn, serverId, capabilities.capabilities);
        console.log(`MCP session initialized: ${sessionResult.session_id ? '✅' : '❌'}`);

        if (!sessionResult.session_id) {
            throw new Error("Failed to initialize MCP session");
        }

        return {
            success: true,
            serverId,
            sessionId: sessionResult.session_id,
            capabilities
        };

    } catch (error) {
        console.error(`❌ RAG MCP server setup failed: ${error.message}`);
        return {
            success: false,
            error: error.message
        };
    }
};

/**
 * Get available Secretarium tools
 */
const getSecretariumTools = async (user, fqdn, sessionId) => {
    console.log("💼 Retrieving Secretarium tools...");

    try {
        const toolsResult = await withConnectionQuery.mcpClientToolList(user, fqdn, sessionId);
        console.log(`Tools retrieved: ${toolsResult.tools ? toolsResult.tools.length : 0} tools`);
        
        if (toolsResult.tools && toolsResult.tools.length > 0) {
            console.log("Available Secretarium tools:");
            toolsResult.tools.forEach((tool, index) => {
                console.log(`  ${index + 1}. ${tool.name} - ${tool.description}`);
            });

            // let updateResult = await withConnectionTx.mcpSessionUpdate(user, fqdn, sessionId, toolsResult.tools[0].name, false);
            // console.log(`Tool enabled: ${updateResult ? '✅' : '❌'}`);            

            // let statusResult = await withConnectionQuery.mcpSessionStatus(user, fqdn, sessionId);
            // console.log(`Tool enabled: ${statusResult ? '✅' : '❌'}`);            

            return {
                success: true,
                tools: toolsResult.tools,
                count: toolsResult.tools.length
            };
        } else {
            console.log("⚠️ No Secretarium tools available - server may need API key configuration");
            return {
                success: true,
                tools: [],
                count: 0
            };
        }
        
    } catch (error) {
        console.error(`❌ Failed to retrieve Secretarium tools: ${error.message}`);
        return {
            success: false,
            error: error.message
        };
    }
};

const initializeMCPClient = async (user, fqdn, token_id) => {
    let session_ids = [];

    // Step 1: Setup Secretarium RAG MCP Server
    console.log("1️⃣ Setting up Rag MCP server...");
    let mcpResult = await setupMCPServer(user, fqdn, SECRETARIUM_RAG_MCP_SERVER, token_id);
    if (!mcpResult.success) {
        throw new Error("Failed to setup Rag MCP server");
    }
    session_ids.push(mcpResult.sessionId);

    // Step 2: Get Available Secretarium Tools
    console.log("\n2️⃣ Getting available Secretarium tools...");
    let secretariumToolsResult = await getSecretariumTools(user, fqdn, session_ids[0]);

    const hasTools_Rag = secretariumToolsResult.success && secretariumToolsResult.count > 0;    
    if (!hasTools_Rag) {
        console.log("⚠️ No Secretarium tools available - will demonstrate general AI capabilities");
    }

    // Step 2: Setup Polygon MCP Server
    console.log("1️⃣ Setting up Polygon MCP server...");
    mcpResult = await setupMCPServer(user, fqdn, POLYGON_MCP_SERVER, null);
    if (!mcpResult.success) {
        throw new Error("Failed to setup Polygon MCP server");
    }
    session_ids.push(mcpResult.sessionId);    

    // Step 2: Get Available Secretarium Tools
    console.log("\n2️⃣ Getting available Secretarium tools...");
    let polygonToolsResult = await getSecretariumTools(user, fqdn, session_ids[1]);
    const hasTools_Polygon = polygonToolsResult.success && polygonToolsResult.count > 0;
    
    if (!hasTools_Polygon) {
        console.log("⚠️ No Polygon tools available - will demonstrate general AI capabilities");
    }

    // Step 2: Setup Polygon MCP Server
    console.log("1️⃣ Setting up News API MCP server...");
    mcpResult = await setupMCPServer(user, fqdn, NEWS_API_MCP_SERVER);
    if (!mcpResult.success) {
        throw new Error("Failed to setup News Api MCP server");
    }
    session_ids.push(mcpResult.sessionId);    

    // Step 2: Get Available Secretarium Tools
    console.log("\n2️⃣ Getting available Secretarium tools...");
    let newsapiToolsResult = await getSecretariumTools(user, fqdn, session_ids[2]);
    const hasTools_NewsApi = newsapiToolsResult.success && newsapiToolsResult.count > 0;
    
    if (!hasTools_NewsApi) {
        console.log("⚠️ No News Api tools available - will demonstrate general AI capabilities");
    }

    return { session_ids, secretariumToolsResult, polygonToolsResult, newsapiToolsResult };
};

const initializeAttestationChain = async (user, fqdn) => {
    console.log("🔐 Initializing attestation chain...")
    
    try {
    } catch (error) {
        console.error(`❌ Attestation chain initialization failed: ${error.message}`);
        return {
            success: false,
            error: error.message
        };
    }
}

/**
 * Test queries with tool calling
 */
const testQueriesWithPersistentContext = async (user, fqdn, token_id, session_ids, secretariumToolsResult, polygonToolsResult, newsapiToolsResult) => {
    console.log("💹 Testing queries with complete context lifecycle...");
    
    const testQueries = [
        "What is Klave's AI Strategy?",
        // "Can you describe in a few sentences the Smart Contract Identity Ceremony?",
        // "What was the stock price of Apple last week?",
        // "What is the current price of Bitcoin in USD?",
        // "Can you describe the politic system in France?"
    ];

    // Use persistent connection for entire context lifecycle (create -> queries -> delete)
    const { connection, close } = await openPersistentConnection(user);
    const results = [];
    try {
        for (const query of testQueries) {
            // Step 1: Create LLM Context with MCP Integration
            console.log("🔧 Creating LLM context with MCP integration...");
            // Use a unique context name for each query
            const contextName = `klave-rag-mcp-server-demo-${Date.now()}-${Math.floor(Math.random()*100000)}`;
            const contextConfig = {
                token_id,
                context: {
                    ...MCP_CLIENT_CONTEXT_CONFIG,
                    context_name: contextName
                },
                session_ids: []
            };

            const createResult = await queries.llmContextCreate(fqdn, contextConfig);
            if (!createResult.context_id) {
                console.log(`LLM context created: ${createResult.context_id ? '✅' : '❌'}`);
                results.push({
                    query,
                    response: null,
                    toolCallsExecuted: 0,
                    success: false,
                    error: "Failed to create LLM context"
                });
                continue;
            }

            let userAssociateResult = await transactions.userAssociateContext(fqdn, token_id, createResult.context_id, contextName, session_ids);

            console.log(`\n📝 Testing query: "${query}"`);
            let fullResponse = "";
            let toolCallsExecuted = 0;
            let tokenCount = 0;
            let startTime = Date.now();
            let firstTokenTime = null;

            try {
                // Send prompt to LLM context
                const promptResult = await queries.llmContextSendPrompt(fqdn, {
                    token_id,
                    context_name: contextName,
                    user_prompt: query
                });
                console.log(`Prompt sent: ${promptResult ? '✅' : '❌'}`);

                // Loop until we get a complete response without tool calls
                let maxIterations = 5; // Prevent infinite loops
                let iteration = 0;
                let responseComplete = false;
                let lastPieceResult = null;
                let toolCallData = null;

                while (!responseComplete && iteration < maxIterations) {
                    iteration++;
                    console.log(`\n🔄 Response iteration ${iteration}...`);
                    let args = {
                        token_id,
                        context_name: contextName,
                        nb_pieces: 5
                    };
                    let iterationResponse = "";
                    let toolCallHandled = false;
                    // Define a fresh callback function for this iteration
                    const responseCallback = async (pieceResult) => {
                        lastPieceResult = pieceResult;
                        if (typeof pieceResult === "string" && pieceResult.includes("Failed")) {
                            console.log("Result indicates failure:", pieceResult);
                            return true;
                        }
                        
                        if (pieceResult.pieces && pieceResult.pieces.length > 0) {
                            if (firstTokenTime === null) {
                                firstTokenTime = Date.now();
                                console.log(`Time to first token: ${firstTokenTime - startTime} ms`);
                            }
                            
                            // Process each piece in the array
                            for (const piece of pieceResult.pieces) {
                                if (piece.type === "ReasoningContent" && piece.content) {
                                    iterationResponse += piece.content;
                                    process.stdout.write(piece.content);
                                    tokenCount++;
                                } else if (piece.type === "Content" && piece.content) {
                                    iterationResponse += piece.content;
                                    process.stdout.write(piece.content);
                                    tokenCount++;
                                } else if (piece.type === "ToolCalls") {
                                    console.log(`\n💼 Tool call detected: ${piece.content}`);
                                    //Deserialize tool call data
                                    toolCallData = JSON.parse(piece.content);
                                    return true;
                                } else if (piece.type === "Completion") {
                                    console.log(`\n💼 Completion detected`);
                                    return true;
                                }
                            }
                        }
                        
                        // Check if response is complete
                        return pieceResult.complete === true;
                    };
                    let finalResult = await klaveQueryUntil(fqdn, "llm_context_get_response", args, responseCallback);
                    console.log(`\n📊 klaveQueryUntil finished - finalResult: ${finalResult}`);
                    fullResponse += iterationResponse;
                    if (toolCallData) {
                        try {
                            console.log(`\n🔧 Executing tool: ${toolCallData.name}`);

                            //Find the tool in the available tools list, if in secretariumToolsResult, use session_ids[0], else if in polygonToolsResult, use session_ids[1]
                            const toolInSecretarium = secretariumToolsResult.tools.find(t => t.name === toolCallData.name);
                            const toolInPolygon = polygonToolsResult.tools.find(t => t.name === toolCallData.name);
                            const toolInNewsApi = newsapiToolsResult.tools.find(t => t.name === toolCallData.name);
                            if (!toolInSecretarium && !toolInPolygon && !toolInNewsApi) {
                                console.log(`\n⚠️ Tool ${toolCallData.name} not found in available tools`);
                                responseComplete = true;
                                continue;
                            }
                            const toolSessionId = toolInSecretarium ? session_ids[0] : toolInPolygon ? session_ids[1] : session_ids[2];
                            console.log(`\n🔧 Using session ID: ${toolSessionId} for tool execution`);

                            // Execute tool call
                            const toolResult = await queries.mcpClientToolCall(fqdn, 
                                toolSessionId,
                                toolCallData.name,
                                toolCallData.arguments
                            );
                            console.log(`\n✅ Data retrieved successfully`);
                            toolCallsExecuted++;
                            const toolResultPrompt = `Tool result: ${JSON.stringify(toolResult)}`;
                            await queries.llmContextSendPrompt(fqdn, {
                                token_id,
                                context_name: contextName,
                                user_prompt: toolResultPrompt
                            });
                            toolCallData = null; // Reset for next iteration
                            toolCallHandled = true;
                        } catch (toolError) {
                            console.log(`\n⚠️ Tool execution failed: ${toolError.message}`);
                            responseComplete = true;
                        }
                    }
                    // If we just handled a tool call, continue to next iteration to get LLM's interpretation
                    if (toolCallHandled) {
                        // Do not set responseComplete, just continue loop
                        continue;
                    }
                    if (!toolCallData && lastPieceResult && lastPieceResult.complete) {
                        responseComplete = true;
                        console.log(`\n✅ Response complete after ${iteration} iteration(s)`);
                    }
                }

                let endTime = Date.now();
                let totalTime = endTime - startTime;
                let inferenceTime = firstTokenTime ? endTime - firstTokenTime : totalTime;
                let tokensPerSecond = tokenCount / (inferenceTime / 1000);
                console.log(`\n=== MCP Performance Metrics ===`);
                console.log(`Total tokens generated: ${tokenCount}`);
                console.log(`Tool calls executed: ${toolCallsExecuted}`);
                console.log(`Total time: ${totalTime} ms`);
                console.log(`Inference time: ${inferenceTime} ms`);
                console.log(`Tokens per second: ${tokensPerSecond.toFixed(2)} tokens/s`);
                console.log(`Time to first token: ${firstTokenTime ? firstTokenTime - startTime : 'N/A'} ms`);

                results.push({
                    query,
                    response: fullResponse,
                    toolCallsExecuted,
                    success: true
                });
            } catch (error) {
                console.error(`❌ Query failed: ${error.message}`);
                results.push({
                    query,
                    response: null,
                    toolCallsExecuted: 0,
                    success: false,
                    error: error.message
                });
            }

            let messages = await queries.llmContextGetMessages(fqdn, { token_id, context_name: contextName });
            console.log(`\nTotal messages in context: ${messages.length}`);

            let parameters = await queries.llmContextGetParameters(fqdn, { token_id, context_name: contextName });
            console.log(`\nTotal parameters in context: ${parameters.length}`);

            let cumulativeUsageMetrics = await queries.llmContextGetCumulativeUsageMetrics(fqdn, { token_id, context_name: contextName });
            console.log("\nCumulative Usage Metrics:", cumulativeUsageMetrics);

            let usageMetricsHistory = await queries.llmContextGetUsageMetricsHistory(fqdn, { token_id, context_name: contextName });
            console.log("\nUsage Metrics History:", usageMetricsHistory);

            // Step 3: Delete LLM Context
            console.log("\n🧹 Cleaning up context...");
            try {
                await queries.llmContextDelete(fqdn, { 
                    token_id,
                    context_name: contextName });
                console.log("Context deleted ✅");
            } catch (error) {
                console.warn(`⚠️ Context cleanup warning: ${error.message}`);
            }
        }
        return results;
    } catch (error) {
        console.error(`❌ Queries with context lifecycle failed: ${error.message}`);
        return results;
    } finally {
        await close();
    }
};

/**
 * Main RAG demo function - matches runFullRagDemo workflow with persistent connections
 */
export const runRagMcpServerDemo = async (user = 'user1') => {
    console.log("🚀 KLAVE AI RAG DEMO - Built-in RAG System Testing");
    console.log("=" .repeat(60));
    console.log(`Configuration: ${TEST_CONFIGURATION.description}`);
    console.log(`MCP Client FQDN: ${TEST_CONFIGURATION.fqdn}`);
    console.log(`User: ${user}`);
    console.log();

    // Step 1: Initialize LLM Model
    console.log("1️⃣ Setting up LLM model...");
    const modelResult = await withConnectionTx.graphSaveComponent(user, TEST_CONFIGURATION.fqdn, GPT_OSS_120B_MODEL_CONFIG);
    await withConnectionTx.graphLoadByName(user, TEST_CONFIGURATION.fqdn, GPT_OSS_120B_MODEL_CONFIG.name);
    console.log(`LLM model setup: ${modelResult ? '✅' : '⚠️'}`);

    let models = await withConnectionQuery.graphModels(user, TEST_CONFIGURATION.fqdn);    

    let tokenId = {
        "sub": "auth0|123456",
        "aud": "http://my-domain.auth0.com",
        "exp": 1311281970,
        "iat": 1311280970
    }
    let headerB64 = Buffer.from(JSON.stringify({ alg: "HS256", typ: "JWT" })).toString('base64');
    let payloadB64 = Buffer.from(JSON.stringify(tokenId)).toString('base64');
    let token_jwt = `${headerB64}.${payloadB64}.signature`;

    console.log(`Generated JWT token ID for session: ${token_jwt}`);

    let userResult = await withConnectionTx.userRegisterToken(user, TEST_CONFIGURATION.fqdn, token_jwt);

    // Step 2: Initialize MCP Client
    let { session_ids, secretariumToolsResult, polygonToolsResult, newsapiToolsResult } = 
        await initializeMCPClient(user, TEST_CONFIGURATION.fqdn, token_jwt);    

    let serversUser1 = await withConnectionQuery.mcpServerListForUser(user, TEST_CONFIGURATION.fqdn, token_jwt);
    console.log(`User1 MCP Servers: ${serversUser1.servers.length}`);
    
    let serversUser2 = await withConnectionQuery.mcpServerListForUser(user, TEST_CONFIGURATION.fqdn, randomBytes(16).toString('hex'));
    console.log(`User2 MCP Servers: ${serversUser2.servers.length}`);

    // Step 5: Test Financial Queries
    console.log("\n5️⃣ Testing financial queries...");
    await testQueriesWithPersistentContext(user, TEST_CONFIGURATION.fqdn, token_jwt, 
        session_ids, secretariumToolsResult, polygonToolsResult, newsapiToolsResult);
    // await testQueriesWithPersistentContext(user, TEST_CONFIGURATION.fqdn, token_jwt);

};

// Export for use in other modules
export default runRagMcpServerDemo;
