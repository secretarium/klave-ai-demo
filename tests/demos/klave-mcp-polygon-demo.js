/**
 * Klave MCP Polygon Demo - Financial Data Integration
 * 
 * Demonstrates MCP integration with financial APIs:
 * - Real-time stock prices and financial data from Polygon API via Pipedream
 * - MCP server setup and session management
 * - Financial tool calling and response handling
 * - AI model integration with financial data sources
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

// Mistral 24B model configuration for financial MCP (proven to work well with tool calling)
const FINANCIAL_MODEL_CONFIG = {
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
            name: "Klave Financial MCP Client",
            version: "1.0.0"
        }
    },
    description: "Pipedream MCP server for Polygon Financial API"
};

const FINANCIAL_CONTEXT_CONFIG = {
    model_name: FINANCIAL_MODEL_CONFIG.name,
    context_name: "klave-polygon-mcp-demo-" + Date.now(),
    mode: "chat",
    system_prompt: `You are a knowledgeable financial assistant with access to real-time financial market data via the Polygon API.
You can provide current stock prices, historical data, company financials, and market analysis for publicly traded companies.
When users ask about stocks, markets, or financial data, always use the available financial tools to fetch the most up-to-date information.
Provide clear, accurate financial information with specific details including prices, volumes, and relevant financial metrics.
Always include appropriate disclaimers about investment decisions and market risks. Today is ${new Date().toLocaleDateString()}.`,
    temperature: 0.3, // Lower temperature for more factual financial responses
    topp: 0.9,
    steps: 512,
    sliding_window: true,
    embeddings: false
};

/**
 * Setup MCP Polygon financial server
 */
const setupPolygonMCPServer = async (user) => {
    console.log("📈 Setting up Polygon MCP server...");
    
    try {
        // Create MCP server
        const serverId = await withConnectionQuery.mcpServerCreate(user, POLYGON_MCP_SERVER);
        console.log(`Polygon MCP server created: ${serverId ? '✅' : '❌'}`);
        
        if (!serverId) {
            throw new Error("Failed to create Polygon MCP server");
        }
        
        // Get server capabilities
        const capabilities = await withConnectionQuery.mcpCapabilitiesList(user, serverId);
        console.log(`Server capabilities retrieved: ${capabilities ? '✅' : '❌'}`);
        
        // Initialize MCP session
        const sessionResult = await withConnectionQuery.mcpSessionInitialize(user, serverId, capabilities.capabilities);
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
        console.error(`❌ Polygon MCP server setup failed: ${error.message}`);
        return {
            success: false,
            error: error.message
        };
    }
};

/**
 * Get available financial tools
 */
const getFinancialTools = async (user, sessionId) => {
    console.log("💼 Retrieving financial tools...");
    
    try {
        const toolsResult = await withConnectionQuery.mcpToolList(user, sessionId);
        console.log(`Tools retrieved: ${toolsResult.tools ? toolsResult.tools.length : 0} tools`);
        
        if (toolsResult.tools && toolsResult.tools.length > 0) {
            console.log("Available financial tools:");
            toolsResult.tools.forEach((tool, index) => {
                console.log(`  ${index + 1}. ${tool.name} - ${tool.description}`);
            });
            
            return {
                success: true,
                tools: toolsResult.tools,
                count: toolsResult.tools.length
            };
        } else {
            console.log("⚠️ No financial tools available - server may need API key configuration");
            return {
                success: true,
                tools: [],
                count: 0
            };
        }
        
    } catch (error) {
        console.error(`❌ Failed to retrieve financial tools: ${error.message}`);
        return {
            success: false,
            error: error.message
        };
    }
};

/**
 * Setup AI model for financial MCP integration
 */
const setupFinancialAIModel = async (user) => {
    console.log("🧠 Setting up AI model for financial MCP...");
    
    try {
        // Save model component
        const saveResult = await withConnectionTx.graphSaveComponent(user, FINANCIAL_MODEL_CONFIG);
        console.log(`Model component saved: ${saveResult ? '✅' : '⚠️'}`);
        
        // Load the model
        const loadResult = await withConnectionTx.graphLoadByName(user, FINANCIAL_MODEL_CONFIG.name);
        console.log(`Model loaded: ${loadResult ? '✅' : '⚠️'}`);
        
        return { success: true, modelName: FINANCIAL_MODEL_CONFIG.name };
        
    } catch (error) {
        console.warn(`⚠️ Model setup warning: ${error.message}`);
        return { success: false, error: error.message, modelName: FINANCIAL_MODEL_CONFIG.name };
    }
};

/**
 * Test financial queries with tool calling
 */
const testFinancialQueriesWithPersistentContext = async (user, sessionId, hasTools) => {
    console.log("💹 Testing financial queries with complete context lifecycle...");
    
    const testQueries = hasTools ? [
        "What's yesterday's stock price of Apple (AAPL)?",
        // "Can you get me the latest financial information for Microsoft Corporation?",
        // "What are the historical prices for Tesla stock over the past month?"
    ] : [
        "Can you explain what stock market analysis involves?",
        "What factors typically influence stock prices?",
        "How do earnings reports affect stock valuations?"
    ];
    

    // Use persistent connection for entire context lifecycle (create -> queries -> delete)
    const { connection, close } = await openPersistentConnection(user);
    const results = [];
    try {
        for (const query of testQueries) {
            // Step 1: Create LLM Context with MCP Integration
            console.log("🔧 Creating LLM context with financial MCP integration...");
            // Use a unique context name for each query
            const contextName = `klave-polygon-mcp-demo-${Date.now()}-${Math.floor(Math.random()*100000)}`;
            const contextConfig = {
                context: {
                    ...FINANCIAL_CONTEXT_CONFIG,
                    context_name: contextName
                },
                session_ids: [sessionId]
            };

            const createResult = await queries.llmContextCreate(contextConfig);
            console.log(`Financial LLM context created: ${createResult.context_id ? '✅' : '❌'}`);
            if (!createResult.context_id) {
                results.push({
                    query,
                    response: null,
                    toolCallsExecuted: 0,
                    success: false,
                    error: "Failed to create financial LLM context"
                });
                continue;
            }

            console.log(`\n📝 Testing query: "${query}"`);
            let fullResponse = "";
            let toolCallsExecuted = 0;
            let tokenCount = 0;
            let startTime = Date.now();
            let firstTokenTime = null;

            try {
                // Send prompt to LLM context
                const promptResult = await queries.llmContextSendPrompt({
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
                        if (pieceResult.piece && pieceResult.piece.length > 0) {
                            if (firstTokenTime === null) {
                                firstTokenTime = Date.now();
                                console.log(`Time to first token: ${firstTokenTime - startTime} ms`);
                            }
                            let pieceText = String.fromCharCode.apply(null, pieceResult.piece);
                            iterationResponse += pieceText;
                            process.stdout.write(pieceText);
                            tokenCount += args.nb_pieces;
                        }
                        if (hasTools && pieceResult.has_tool_call && pieceResult.tool_call) {
                            console.log(`\n💼 Tool call detected: ${pieceResult.tool_call.function_name}`);
                            toolCallData = pieceResult.tool_call;
                            return true;
                        }
                        return pieceResult.complete === true;
                    };
                    let finalResult = await klaveQueryUntil(fqdn, "llm_context_get_response", args, responseCallback);
                    console.log(`\n📊 klaveQueryUntil finished - finalResult: ${finalResult}`);
                    fullResponse += iterationResponse;
                    if (toolCallData) {
                        try {
                            console.log(`\n🔧 Executing tool: ${toolCallData.function_name}`);
                            const toolResult = await queries.mcpToolCall(
                                sessionId,
                                toolCallData.function_name,
                                toolCallData.arguments
                            );
                            console.log(`\n✅ Financial data retrieved successfully`);
                            toolCallsExecuted++;
                            const toolResultPrompt = `Financial tool result: ${JSON.stringify(toolResult)}`;
                            await queries.llmContextSendPrompt({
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
                console.log(`\n=== Polygon MCP Performance Metrics ===`);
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
                console.error(`❌ Financial query failed: ${error.message}`);
                results.push({
                    query,
                    response: null,
                    toolCallsExecuted: 0,
                    success: false,
                    error: error.message
                });
            }

            // Step 3: Delete LLM Context
            console.log("\n🧹 Cleaning up financial context...");
            try {
                await queries.llmContextDelete({ context_name: contextName });
                console.log("Financial context deleted ✅");
            } catch (error) {
                console.warn(`⚠️ Context cleanup warning: ${error.message}`);
            }
        }
        return results;
    } catch (error) {
        console.error(`❌ Financial queries with context lifecycle failed: ${error.message}`);
        return results;
    } finally {
        await close();
    }
};

/**
 * Main Polygon MCP demo function
 */
export const runPolygonMCPDemo = async (user = 'user1') => {
    console.log("🚀 KLAVE MCP POLYGON DEMO - Financial Data Integration");
    console.log("=" .repeat(65));
    console.log(`Configuration: ${TEST_CONFIGURATION.description}`);
    console.log(`FQDN: ${TEST_CONFIGURATION.fqdn}`);
    console.log(`User: ${user}`);
    console.log(`Polygon API: ${process.env.POLYGON_API_KEY ? 'Configured ✅' : 'Using demo mode ⚠️'}`);
    console.log();
    
    // Check FQDN availability before proceeding
    const isAvailable = await checkFqdnAvailability(TEST_CONFIGURATION.fqdn);
    if (!isAvailable) {
        throw new Error(`FQDN '${TEST_CONFIGURATION.fqdn}' is not deployed. Please deploy the app first.`);
    }
    
    const startTime = Date.now();
    let contextName = null;
    let sessionId = null;
    
    try {
        // Step 1: Setup Polygon MCP Server
        console.log("1️⃣ Setting up Polygon MCP server...");
        const mcpResult = await setupPolygonMCPServer(user);
        if (!mcpResult.success) {
            throw new Error("Failed to setup Polygon MCP server");
        }
        sessionId = mcpResult.sessionId;
        
        // Step 2: Get Available Financial Tools
        console.log("\n2️⃣ Getting available financial tools...");
        const toolsResult = await getFinancialTools(user, sessionId);
        const hasTools = toolsResult.success && toolsResult.count > 0;
        
        if (!hasTools) {
            console.log("⚠️ No financial tools available - will demonstrate general financial AI capabilities");
        }
        
        // Step 3: Setup AI Model
        console.log("\n3️⃣ Setting up AI model...");
        const modelResult = await setupFinancialAIModel(user);
        if (!modelResult.success) {
            console.log("⚠️ Continuing with existing model...");
        }
                
        // Step 5: Test Financial Queries
        console.log("\n5️⃣ Testing financial queries...");
        const queryResults = await testFinancialQueriesWithPersistentContext(user, sessionId, hasTools);

        // Step 6: Display Results
        console.log("\n6️⃣ Polygon MCP Demo Results:");
        console.log("-" .repeat(45));

        const successfulQueries = Array.isArray(queryResults) ? queryResults.filter(r => r.success) : [];
        const totalToolCalls = Array.isArray(queryResults) ? queryResults.reduce((sum, r) => sum + r.toolCallsExecuted, 0) : 0;

        console.log(`✅ Successful financial queries: ${successfulQueries.length}/${Array.isArray(queryResults) ? queryResults.length : 0}`);
        console.log(`💼 Financial tools available: ${toolsResult.count || 0}`);
        console.log(`📞 Tool calls executed: ${totalToolCalls}`);
        console.log(`📈 MCP server: ${POLYGON_MCP_SERVER.name}`);
        console.log(`🤖 AI model: ${FINANCIAL_MODEL_CONFIG.name.substring(0, 40)}...`);
        console.log(`🔧 Mode: ${hasTools ? 'Live financial data' : 'General financial AI'}`);

        if (successfulQueries.length > 0) {
            console.log("\n📊 Sample financial responses:");
            successfulQueries.slice(0, 2).forEach((result, index) => {
                console.log(`\n${index + 1}. Q: ${result.query}`);
                console.log(`   A: ${result.response && typeof result.response === 'string' ? result.response.substring(0, 200) : ''}${result.response && typeof result.response === 'string' && result.response.length > 200 ? '...' : ''}`);
                console.log(`   Tool calls: ${result.toolCallsExecuted}`);
            });
        }

        const duration = ((Date.now() - startTime) / 1000).toFixed(1);
        console.log(`\n🏁 Polygon MCP Demo completed in ${duration}s`);

        return {
            success: true,
            mcpServerName: POLYGON_MCP_SERVER.name,
            modelName: FINANCIAL_MODEL_CONFIG.name,
            contextName,
            sessionId,
            toolsAvailable: toolsResult.count || 0,
            hasLiveTools: hasTools,
            queriesRun: Array.isArray(queryResults) ? queryResults.length : 0,
            queriesSuccessful: successfulQueries.length,
            toolCallsExecuted: totalToolCalls,
            results: queryResults,
            duration: parseFloat(duration)
        };
        
    } catch (error) {
        console.error(`❌ Polygon MCP Demo failed: ${error.message}`);
        return {
            success: false,
            error: error.message,
            contextName,
            sessionId
        };
        
    }
};

// Export for use in other modules
export default runPolygonMCPDemo;
