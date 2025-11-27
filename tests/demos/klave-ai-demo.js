/**
 * Klave AI Demo - Basic AI Functionality
 * 
 * Demonstrates core AI capabilities:
 * - Model loading and management
 * - Basic text generation and inference
 * - Context management
 * - Simple prompt/response workflow
 */

import { 
    withConnectionTx, 
    withConnectionQuery,
    openPersistentConnection,
} from '../common/platform/sdk.js';
import { checkFqdnAvailability } from '../common/utils/deployment.js';
import { TEST_CONFIGURATION, fqdn, klaveQueryUntil } from '../common/config.js';
import * as transactions from '../common/platform/transactional.js';
import * as queries from '../common/platform/query.js';
// Import model management utilities (all exported via common index)
import { 
    testLlamaCppMetaLlama,
    testLlamaCppMicrosoftPhi,
    testLlamaCppQwen,
    testLlamaCppSmolVlm,
    saveComponent,
    loadModel,
    MODEL_CONFIGS
} from '../common/index.js';

// Lazy getter to avoid TDZ if imports are not yet initialized
const getModelSelectorMap = () => ({
    meta: MODEL_CONFIGS.META_LLAMA,
    qwen: MODEL_CONFIGS.QWEN,
    'microsoft-phi': MODEL_CONFIGS.MICROSOFT_PHI,
});

const makeDemoContextConfig = (modelName) => ({
    model_name: modelName,
    context_name: "klave-ai-demo-" + Date.now(),
    mode: "chat",
    system_prompt: `You are a helpful AI assistant running on the Klave platform. 
You can help users with questions, provide information, and engage in conversation.
Keep your responses clear, helpful, and concise.`,
    temperature: 0.7,
    topp: 0.9,
    steps: 256,
    sliding_window: true,
    embeddings: false
});

/**
 * Setup AI model for the demo
 */
const setupAIModel = async (user, cfg) => {
    console.log(`🧠 Setting up AI model: ${cfg.name}`);
    try {
        // Check if any models exist (informational)
        const models = await withConnectionQuery.graphModels(user, TEST_CONFIGURATION.fqdn);
        console.log(`Current models available: ${models && Array.isArray(models) ? models.length : 0}`);

        // Save component and load model via shared utilities to avoid duplication
        let resultSave = await saveComponent(user, cfg.url, cfg.name, cfg.description, cfg.type, "SgxLlamaCpp", false, "", "");
        let resultLoad = await loadModel(user, cfg.name);
        console.log("Model loaded: ✅");
        return { success: true, modelName: cfg.name };
    } catch (error) {
        console.warn(`⚠️ Model setup warning: ${error.message}`);
        return { success: false, error: error.message, modelName: cfg.name };
    }
};

/**
 * Setup AI model for the demo
 **/
export const runLoadModels = async (user = 'user1') => {
    console.log("🧠 Loading AI models...");

    // Sequentially load models (errors are caught individually so one failure doesn't abort whole flow)
    const loaders = [
        { fn: testLlamaCppMetaLlama, label: 'Meta Llama 3.2 1B' },
        { fn: testLlamaCppMicrosoftPhi, label: 'Microsoft Phi 3.5 Mini' },
        { fn: testLlamaCppQwen, label: 'Qwen 2.5 0.5B' },
        { fn: testLlamaCppSmolVlm, label: 'SmolVLM Vision/Language' },
    ];

    for (const { fn, label } of loaders) {
        try {
            await fn(user);
        } catch (e) {
            console.error(`❌ Failed loading ${label}: ${e.message}`);
        }
    }

    try {
        const models = await withConnectionQuery.graphModels(user, TEST_CONFIGURATION.fqdn);
        if (models && Array.isArray(models)) {
            console.log(`Currently registered models: ${models.length}`);
            models.forEach(m => console.log(` - ${m.name || JSON.stringify(m)}`));
        } else {
            console.log('No models currently registered.');
        }
    } catch (error) {
        console.error("❌ Error querying existing models:", error.message);
    }
};


/**
 * Run the full demo workflow for a single model config
 */
const runSingleModelDemo = async (user, cfg) => {
    console.log("🚀 KLAVE AI DEMO - Basic AI Functionality");
    console.log("=" .repeat(50));
    console.log(`Configuration: ${TEST_CONFIGURATION.description}`);
    console.log(`FQDN: ${TEST_CONFIGURATION.fqdn}`);
    console.log(`User: ${user}`);
    console.log(`Model: ${cfg.name}`);
    console.log();
    
    // Check FQDN availability before proceeding
    const isAvailable = await checkFqdnAvailability(TEST_CONFIGURATION.fqdn);
    if (!isAvailable) {
        throw new Error(`FQDN '${TEST_CONFIGURATION.fqdn}' is not deployed. Please deploy the app first.`);
    }
    
    const startTime = Date.now();
    let contextName = null;
    let modelName = cfg.name;
    
    try {
        // Step 1: Setup AI model (can use separate connection for setup)
        console.log("1️⃣ Setting up AI model...");
        const modelResult = await setupAIModel(user, cfg);
        modelName = modelResult.modelName || cfg.name;
        
        if (!modelResult.success) {
            console.log("⚠️ Continuing with existing model...");
        }
        
        // Step 2-4: Use persistent connection for entire context lifecycle
        console.log("\n2️⃣ Running complete AI workflow with persistent connection...");
        
        // Use persistent connection for entire context lifecycle (create -> inference -> delete)
        const { connection, close } = await openPersistentConnection(user);
        // Check if connection is established
        if (!connection) {
            throw new Error(`Failed to open persistent connection for user: ${user}`);
        }

        let inferenceResults = [];
        
        try {
            // Create execution context
            console.log("🔧 Creating execution context...");
            const demoCtx = makeDemoContextConfig(modelName);

            const contextConfig = {
                context: demoCtx,
                session_ids: []
            };

            const createResult = await queries.llmContextCreate(fqdn, contextConfig);
            console.log(`LLM context created: ${createResult.context_id ? '✅' : '❌'}`);
            if (!createResult.context_id) {
                results.push({
                    query,
                    response: null,
                    toolCallsExecuted: 0,
                    success: false,
                    error: "Failed to create LLM context"
                });
                return;
            }
            
            contextName = demoCtx.context_name;
            
            // Run inference tests
            console.log("\n💬 Running basic inference tests...");
            
            const testPrompts = [
                "Hello! Can you introduce yourself?",
                "What is the Klave platform?",
                "Explain artificial intelligence in simple terms."
            ];
            
            for (const prompt of testPrompts) {
                console.log(`\n📝 Testing prompt: "${prompt}"`);
                
                try {
                    // Add prompt
                    // Send prompt to LLM context
                    const promptResult = await queries.llmContextSendPrompt(fqdn, {
                        context_name: contextName,
                        user_prompt: prompt
                    });
                    console.log(`Prompt sent: ${promptResult ? '✅' : '❌'}`);
                    
                    // Get response using klaveQueryUntil for robust streaming
                    let fullResponse = "";
                    let tokenCount = 0;
                    let startTime = Date.now();
                    let firstTokenTime = null;
                    // Loop until we get a complete response without tool calls
                    let lastPieceResult = null;
                    let toolCallData = null;
                    
                    console.log("🤖 Generating response...");
                    
                    let args = {
                        context_name: contextName,
                        nb_pieces: 10, // Get more pieces at once
                    };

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
                    
                    let endTime = Date.now();
                    let totalTime = endTime - startTime;
                    let inferenceTime = firstTokenTime ? endTime - firstTokenTime : totalTime;
                    
                    // Calculate tokens per second
                    let tokensPerSecond = tokenCount / (inferenceTime / 1000);
                    
                    console.log(`\n=== Performance Metrics ===`);
                    console.log(`Total tokens generated: ${tokenCount}`);
                    console.log(`Total time: ${totalTime} ms`);
                    console.log(`Inference time: ${inferenceTime} ms`);
                    console.log(`Tokens per second: ${tokensPerSecond.toFixed(2)} tokens/s`);
                    console.log(`Time to first token: ${firstTokenTime ? firstTokenTime - startTime : 'N/A'} ms`);
                    
                    console.log(`\n📏 Full response length: ${fullResponse.length} characters`);
                    
                    inferenceResults.push({
                        prompt,
                        response: fullResponse.trim(), // Store the complete accumulated response
                        success: true,
                        responseLength: fullResponse.length
                    });
                    
                } catch (error) {
                    console.error(`❌ Inference failed: ${error.message}`);
                    inferenceResults.push({
                        prompt,
                        response: null,
                        success: false,
                        error: error.message
                    });
                }
            }
            
            // Delete execution context
            console.log("\n🧹 Cleaning up execution context...");
            try {
                await transactions.graphDeleteExecutionContext(TEST_CONFIGURATION.fqdn, contextName);
                console.log("Execution context deleted ✅");
            } catch (error) {
                console.warn(`⚠️ Context cleanup warning: ${error.message}`);
            }
            
        } finally {
            // Always close the persistent connection
            await close();
        }
        
        // Step 3: Display results
        console.log("\n3️⃣ Demo Results:");
        console.log("-" .repeat(30));
        
        const successfulTests = inferenceResults.filter(r => r.success);
        console.log(`✅ Successful tests: ${successfulTests.length}/${inferenceResults.length}`);
        
        if (successfulTests.length > 0) {
            console.log("\n📊 Complete responses:");
            successfulTests.forEach((result, index) => {
                console.log(`\n${index + 1}. Q: ${result.prompt}`);
                console.log(`   A: ${result.response || '[No response generated]'}`);
                console.log(`   📏 Length: ${result.responseLength || 0} characters`);
                console.log("-" .repeat(60));
            });
            
            // Also show truncated version for summary
            console.log("\n📄 Summary (first 200 chars):");
            successfulTests.slice(0, 3).forEach((result, index) => {
                const truncated = result.response ? 
                    (result.response.length > 200 ? result.response.substring(0, 200) + "..." : result.response) :
                    '[No response]';
                console.log(`${index + 1}. ${result.prompt} → ${truncated}`);
            });
        }
        
        const duration = ((Date.now() - startTime) / 1000).toFixed(1);
        console.log(`\n🏁 Demo completed in ${duration}s`);
        
        return {
            success: true,
            modelName,
            contextName,
            testsRun: inferenceResults.length,
            testsSuccessful: successfulTests.length,
            results: inferenceResults,
            duration: parseFloat(duration)
        };
        
    } catch (error) {
        console.error(`❌ Demo failed: ${error.message}`);
        return {
            success: false,
            error: error.message,
            modelName,
            contextName
        };
        
    }
};

/**
 * Main demo function
 * Accepts either (user: string) or (opts: { model?: string, user?: string })
 * Model selector values: 'all' | 'meta' | 'qwen' | 'microsoft-phi'
 */
export const runKlaveAIDemo = async (optsOrUser = 'user1') => {
    let user = 'user1';
    let selector = 'all';

    if (typeof optsOrUser === 'string') {
        user = optsOrUser;
        selector = (process.env.AI_DEMO_MODEL || 'all').toLowerCase();
    } else if (typeof optsOrUser === 'object' && optsOrUser !== null) {
        user = optsOrUser.user || 'user1';
        selector = String(optsOrUser.model || process.env.AI_DEMO_MODEL || 'all').toLowerCase();
    }

    // If 'all', run sequentially for each supported model
    if (selector === 'all') {
        const order = ['meta', 'microsoft-phi', 'qwen'];
        let lastResult = null;
        for (const key of order) {
            const cfg = getModelSelectorMap()[key];
            if (!cfg) continue;
            console.log(`\n=== Running AI Demo for model: ${key} ===`);
            lastResult = await runSingleModelDemo(user, cfg);
        }
        return lastResult;
    }

    const cfg = getModelSelectorMap()[selector];
    if (!cfg) {
        throw new Error(`Unknown AI_DEMO_MODEL: ${selector}. Use one of: all, meta, qwen, microsoft-phi`);
    }
    return await runSingleModelDemo(user, cfg);
};

// Default export remains for backward compatibility
export default runKlaveAIDemo;
