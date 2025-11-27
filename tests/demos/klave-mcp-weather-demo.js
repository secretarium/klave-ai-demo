/**
 * Klave MCP Weather Demo - Model Context Protocol Integration
 * 
 * Demonstrates MCP integration with weather APIs:
 * - Real-time weather data from OpenWeather API via Pipedream
 * - MCP server setup and session management
 * - Tool calling and response handling
 * - AI model integration with external data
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

// Mistral 24B model configuration for MCP (proven to work well with tool calling)
const MCP_MODEL_CONFIG = {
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

// Weather MCP server configuration
const WEATHER_MCP_SERVER = {
    name: "pipedream-weather-mcp",
    url: "https://mcp.pipedream.net/490ca435-3236-4c8f-9168-1a23adc29556/openweather_api",
    auth_type: process.env.OPENWEATHER_API_KEY ? "ApiKey" : "None",
    auth_config: {
        auth_type: process.env.OPENWEATHER_API_KEY ? "ApiKey" : "None",
        token: process.env.OPENWEATHER_API_KEY || null,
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
            name: "Klave Weather MCP Client",
            version: "1.0.0"
        }
    },
    description: "Pipedream MCP server for OpenWeather API"
};

const WEATHER_CONTEXT_CONFIG = {
    model_name: MCP_MODEL_CONFIG.name,
    context_name: "klave-weather-mcp-demo-" + Date.now(),
    mode: "chat",
    system_prompt: `You are a helpful weather assistant with access to real-time weather data via the OpenWeather API.
You can provide current weather conditions, forecasts, and weather-related information for any location worldwide.
When users ask about weather, always use the available weather tools to fetch the most up-to-date information.
Provide clear, informative responses with specific weather details including temperature, conditions, humidity, and wind.`,
    temperature: 0.7,
    topp: 0.9,
    steps: 512,
    sliding_window: true,
    embeddings: false
};

/**
 * Setup MCP weather server
 */
const setupWeatherMCPServer = async (user) => {
    console.log("🌤️ Setting up Weather MCP server...");
    
    try {
        // Create MCP server
        const serverId = await withConnectionQuery.mcpServerCreate(user, WEATHER_MCP_SERVER);
        console.log(`Weather MCP server created: ${serverId ? '✅' : '❌'}`);
        
        if (!serverId) {
            throw new Error("Failed to create weather MCP server");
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
        console.error(`❌ Weather MCP server setup failed: ${error.message}`);
        return {
            success: false,
            error: error.message
        };
    }
};

/**
 * Get available weather tools
 */
const getWeatherTools = async (user, sessionId) => {
    console.log("🔧 Retrieving weather tools...");
    
    try {
        const toolsResult = await withConnectionQuery.mcpToolList(user, sessionId);
        console.log(`Tools retrieved: ${toolsResult.tools ? toolsResult.tools.length : 0} tools`);
        
        if (toolsResult.tools && toolsResult.tools.length > 0) {
            console.log("Available weather tools:");
            toolsResult.tools.forEach((tool, index) => {
                console.log(`  ${index + 1}. ${tool.name} - ${tool.description}`);
            });
            
            return {
                success: true,
                tools: toolsResult.tools,
                count: toolsResult.tools.length
            };
        } else {
            throw new Error("No weather tools available");
        }
        
    } catch (error) {
        console.error(`❌ Failed to retrieve weather tools: ${error.message}`);
        return {
            success: false,
            error: error.message
        };
    }
};

/**
 * Setup AI model for weather MCP integration
 */
const setupWeatherAIModel = async (user) => {
    console.log("🧠 Setting up AI model for weather MCP...");
    
    try {
        // Save model component
        const saveResult = await withConnectionTx.graphSaveComponent(user, JSON.stringify(MCP_MODEL_CONFIG));
        console.log(`Model component saved: ${saveResult ? '✅' : '⚠️'}`);
        
        // Load the model
        const loadResult = await withConnectionTx.graphLoadByName(user, MCP_MODEL_CONFIG.name);
        console.log(`Model loaded: ${loadResult ? '✅' : '⚠️'}`);
        
        return { success: true, modelName: MCP_MODEL_CONFIG.name };
        
    } catch (error) {
        console.warn(`⚠️ Model setup warning: ${error.message}`);
        return { success: false, error: error.message, modelName: MCP_MODEL_CONFIG.name };
    }
};

/**
 * Test weather queries with tool calling - includes complete context lifecycle
 */
const testWeatherQueriesWithPersistentContext = async (user, sessionId) => {
    console.log("🌍 Testing weather queries with complete context lifecycle...");
    
    const testQueries = [
        "What's the current weather in Paris, France?",
        "Can you get me the weather forecast for New York City for the weekend?",
        "What are the weather conditions in Tokyo, Japan right now?"
    ];
    
    // Use persistent connection for entire context lifecycle (create -> queries -> delete)
    const { connection, close } = await openPersistentConnection(user);
    
    try {
        // Step 1: Create LLM Context with MCP Integration
        console.log("🔧 Creating LLM context with weather MCP integration...");
        const contextConfig = {
            context: WEATHER_CONTEXT_CONFIG,
            session_ids: [sessionId] // Link MCP session to LLM context
        };
        
        const result = await queries.llmContextCreate(contextConfig);
        console.log(`Weather LLM context created: ${result.context_id ? '✅' : '❌'}`);
        
        if (!result.context_id) {
            throw new Error("Failed to create weather LLM context");
        }
        
        const contextName = WEATHER_CONTEXT_CONFIG.context_name;
        const results = [];
        
        // Step 2: Run weather queries
        for (const query of testQueries) {
            console.log(`\n📝 Testing query: "${query}"`);
            
            try {
                // Send prompt to LLM context
                const promptResult = await queries.llmContextSendPrompt({
                    context_name: contextName,
                    user_prompt: query
                });
                console.log(`Prompt sent: ${promptResult ? '✅' : '❌'}`);
                
                // Get response with tool execution using klaveQueryUntil pattern
                let fullResponse = "";
                let toolCallsExecuted = 0;
                let tokenCount = 0;
                let startTime = Date.now();
                let firstTokenTime = null;
                
                console.log("🤖 Generating weather response...");
                
                let args = {
                    context_name: contextName,
                    nb_pieces: 5
                };

                let result = await klaveQueryUntil(fqdn, "llm_context_get_response", args, async (result) => {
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
                        fullResponse += pieceText;
                        process.stdout.write(pieceText);
                        
                        tokenCount += args.nb_pieces;
                    }
                    
                    // Handle tool calls
                    if (result.has_tool_call && result.tool_call) {
                        console.log(`\n🔧 Tool call detected: ${result.tool_call.function_name}`);
                        
                        try {
                            // Execute the weather tool
                            const toolResult = await queries.mcpToolCall(
                                sessionId,
                                result.tool_call.function_name,
                                result.tool_call.arguments
                            );
                            
                            console.log(`\n✅ Weather data retrieved successfully`);
                            toolCallsExecuted++;
                            
                            // Send tool result back to LLM
                            const toolResultPrompt = `Weather tool result: ${JSON.stringify(toolResult)}`;
                            await queries.llmContextSendPrompt({
                                context_name: contextName,
                                user_prompt: toolResultPrompt
                            });
                            
                            fullResponse = ""; // Reset to collect final response
                            return false; // Continue to get LLM's interpretation
                            
                        } catch (toolError) {
                            console.log(`\n⚠️ Tool execution failed: ${toolError.message}`);
                            return true; // Stop on tool error
                        }
                    }
                    
                    return result.complete == true;
                });
                
                let endTime = Date.now();
                let totalTime = endTime - startTime;
                let inferenceTime = firstTokenTime ? endTime - firstTokenTime : totalTime;
                
                // Calculate tokens per second
                let tokensPerSecond = tokenCount / (inferenceTime / 1000);
                
                console.log(`\n=== Weather MCP Performance Metrics ===`);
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
                console.error(`❌ Weather query failed: ${error.message}`);
                results.push({
                    query,
                    response: null,
                    toolCallsExecuted: 0,
                    success: false,
                    error: error.message
                });
            }
        }
        
        // Step 3: Delete LLM Context
        console.log("\n🧹 Cleaning up weather context...");
        try {
            await queries.llmContextDelete({ context_name: contextName });
            console.log("Weather context deleted ✅");
        } catch (error) {
            console.warn(`⚠️ Context cleanup warning: ${error.message}`);
        }
        
        return {
            success: true,
            contextName,
            results,
            totalQueries: results.length,
            successfulQueries: results.filter(r => r.success).length,
            totalToolCalls: results.reduce((sum, r) => sum + r.toolCallsExecuted, 0)
        };
        
    } catch (error) {
        console.error(`❌ Weather queries with context lifecycle failed: ${error.message}`);
        return {
            success: false,
            error: error.message
        };
    } finally {
        // Always close the persistent connection
        await close();
    }
};

/**
 * Main weather MCP demo function
 */
export const runWeatherMCPDemo = async (user = 'user1') => {
    console.log("🚀 KLAVE MCP WEATHER DEMO - Real Weather Data Integration");
    console.log("=" .repeat(65));
    console.log(`Configuration: ${TEST_CONFIGURATION.description}`);
    console.log(`FQDN: ${TEST_CONFIGURATION.fqdn}`);
    console.log(`User: ${user}`);
    console.log(`OpenWeather API: ${process.env.OPENWEATHER_API_KEY ? 'Configured ✅' : 'Using demo mode ⚠️'}`);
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
        // Step 1: Setup Weather MCP Server
        console.log("1️⃣ Setting up Weather MCP server...");
        const mcpResult = await setupWeatherMCPServer(user);
        if (!mcpResult.success) {
            throw new Error("Failed to setup Weather MCP server");
        }
        sessionId = mcpResult.sessionId;
        
        // Step 2: Get Available Weather Tools
        console.log("\n2️⃣ Getting available weather tools...");
        const toolsResult = await getWeatherTools(user, sessionId);
        if (!toolsResult.success) {
            throw new Error("Failed to retrieve weather tools");
        }
        
        // Step 3: Setup AI Model
        console.log("\n3️⃣ Setting up AI model...");
        const modelResult = await setupWeatherAIModel(user);
        if (!modelResult.success) {
            console.log("⚠️ Continuing with existing model...");
        }
        
        // Step 4: Test Weather Queries with Complete Context Lifecycle
        console.log("\n4️⃣ Running weather queries with complete context lifecycle...");
        const queryResults = await testWeatherQueriesWithPersistentContext(user, sessionId);
        if (!queryResults.success) {
            throw new Error("Failed to run weather queries");
        }
        contextName = queryResults.contextName;
        
        // Step 5: Display Results
        console.log("\n5️⃣ Weather MCP Demo Results:");
        console.log("-" .repeat(45));
        
        console.log(`✅ Successful weather queries: ${queryResults.successfulQueries}/${queryResults.totalQueries}`);
        console.log(`🔧 Weather tools available: ${toolsResult.count}`);
        console.log(`📞 Tool calls executed: ${queryResults.totalToolCalls}`);
        console.log(`🌤️ MCP server: ${WEATHER_MCP_SERVER.name}`);
        console.log(`🤖 AI model: ${MCP_MODEL_CONFIG.name.substring(0, 40)}...`);
        
        if (queryResults.results && queryResults.successfulQueries > 0) {
            console.log("\n📊 Sample weather responses:");
            queryResults.results.filter(r => r.success).slice(0, 2).forEach((result, index) => {
                console.log(`\n${index + 1}. Q: ${result.query}`);
                console.log(`   A: ${result.response.substring(0, 200)}${result.response.length > 200 ? '...' : ''}`);
                console.log(`   Tool calls: ${result.toolCallsExecuted}`);
            });
        }
        
        const duration = ((Date.now() - startTime) / 1000).toFixed(1);
        console.log(`\n🏁 Weather MCP Demo completed in ${duration}s`);
        
        return {
            success: true,
            mcpServerName: WEATHER_MCP_SERVER.name,
            modelName: MCP_MODEL_CONFIG.name,
            contextName,
            sessionId,
            toolsAvailable: toolsResult.count,
            queriesRun: queryResults.totalQueries,
            queriesSuccessful: queryResults.successfulQueries,
            toolCallsExecuted: queryResults.totalToolCalls,
            results: queryResults.results,
            duration: parseFloat(duration)
        };
        
    } catch (error) {
        console.error(`❌ Weather MCP Demo failed: ${error.message}`);
        return {
            success: false,
            error: error.message,
            contextName,
            sessionId
        };
        
    } finally {
        // Context cleanup is now handled within the persistent connection
        // No additional cleanup needed here since context is deleted within the workflow
    }
};

// Export for use in other modules
export default runWeatherMCPDemo;
