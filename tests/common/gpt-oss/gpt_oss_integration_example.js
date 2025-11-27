/**
 * GPT-OSS Tool Call Integration Example
 * 
 * This example shows how to integrate the GPT-OSS parser into the existing
 * MCP client workflow to handle tool calls from GPT-OSS responses.
 */

import { parseGptOssResponse, hasToolCalls } from './gpt_oss_parser.js';
import { 
    withConnectionTx, 
    withConnectionQuery,
} from '../platform/sdk.js';
import * as queries from '../platform/query.js';
import { TEST_CONFIGURATION, fqdn, klaveQueryUntil } from '../config.js';

/**
 * Enhanced response callback that handles both native tool calls and GPT-OSS formatted tool calls
 * @param {Object} pieceResult - The piece result from the LLM
 * @param {string} fullResponseText - The accumulated response text so far
 * @returns {Object} Enhanced result with parsed tool calls
 */
function enhancedResponseCallback(pieceResult, fullResponseText) {
    // Check for native tool calls first (existing logic)
    if (pieceResult.has_tool_call && pieceResult.tool_call) {
        console.log(`\n💼 Native tool call detected: ${pieceResult.tool_call.function_name}`);
        return {
            hasToolCall: true,
            toolCallData: pieceResult.tool_call,
            isNative: true,
            complete: pieceResult.complete
        };
    }
    
    // Check for GPT-OSS formatted tool calls in the response text
    if (hasToolCalls(fullResponseText)) {
        console.log(`\n🔧 GPT-OSS tool call detected in response`);
        const parsed = parseGptOssResponse(fullResponseText);
        
        if (parsed.toolCall) {
            return {
                hasToolCall: true,
                toolCallData: parsed.toolCall,
                isNative: false,
                analysis: parsed.analysis,
                complete: pieceResult.complete
            };
        }
    }
    
    return {
        hasToolCall: false,
        toolCallData: null,
        complete: pieceResult.complete
    };
}

/**
 * Modified query execution with GPT-OSS tool call support
 * @param {string} contextName - The LLM context name
 * @param {number} maxIterations - Maximum number of iterations
 * @returns {Object} Query results with tool call execution info
 */
async function executeQueryWithGptOssToolCalls(contextName, maxIterations = 10) {
    let responseComplete = false;
    let iteration = 0;
    let fullResponse = "";
    let toolCallsExecuted = 0;
    let startTime = Date.now();
    let firstTokenTime = null;
    let tokenCount = 0;

    console.log(`\n🚀 Starting query execution with GPT-OSS tool call support...`);

    while (!responseComplete && iteration < maxIterations) {
        iteration++;
        console.log(`\n🔄 Response iteration ${iteration}...`);
        
        let args = {
            context_name: contextName,
            nb_pieces: 5
        };
        
        let iterationResponse = "";
        let toolCallHandled = false;
        let lastPieceResult = null;
        let toolCallData = null;

        // Define the enhanced response callback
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
            
            // Use the enhanced callback to check for tool calls
            const enhancedResult = enhancedResponseCallback(pieceResult, fullResponse + iterationResponse);
            
            if (enhancedResult.hasToolCall) {
                const toolType = enhancedResult.isNative ? "Native" : "GPT-OSS";
                console.log(`\n💼 ${toolType} tool call detected: ${enhancedResult.toolCallData.function_name}`);
                
                if (enhancedResult.analysis) {
                    console.log(`\n📊 Analysis: ${enhancedResult.analysis}`);
                }
                
                toolCallData = enhancedResult.toolCallData;
                return true;
            }
            
            return pieceResult.complete === true;
        };

        // Execute the LLM query
        let finalResult = await klaveQueryUntil(fqdn, "llm_context_get_response", args, responseCallback);
        console.log(`\n📊 klaveQueryUntil finished - finalResult: ${finalResult}`);
        
        fullResponse += iterationResponse;

        // Handle tool call execution
        if (toolCallData) {
            try {
                console.log(`\n🔧 Executing tool: ${toolCallData.function_name}`);
                console.log(`📝 Arguments: ${JSON.stringify(toolCallData.arguments, null, 2)}`);
                
                const toolResult = await queries.mcpClientToolCall(
                    fqdn, 
                    session_ids[0],  // Assuming session_ids is available in scope
                    toolCallData.function_name,
                    toolCallData.arguments
                );
                
                console.log(`\n✅ Tool executed successfully`);
                toolCallsExecuted++;
                
                // Send tool result back to the LLM context
                const toolResultPrompt = `Tool result: ${JSON.stringify(toolResult)}`;
                await queries.llmContextSendPrompt(fqdn, {
                    context_name: contextName,
                    user_prompt: toolResultPrompt
                });
                
                toolCallData = null;
                toolCallHandled = true;
                
            } catch (toolError) {
                console.log(`\n⚠️ Tool execution failed: ${toolError.message}`);
                responseComplete = true;
            }
        }

        // Continue loop if tool was handled
        if (toolCallHandled) {
            continue;
        }

        // Check if response is complete
        if (!toolCallData && lastPieceResult && lastPieceResult.complete) {
            responseComplete = true;
            console.log(`\n✅ Response complete after ${iteration} iteration(s)`);
        }
    }

    const endTime = Date.now();
    const totalTime = endTime - startTime;

    return {
        success: true,
        response: fullResponse,
        stats: {
            iterations: iteration,
            toolCallsExecuted: toolCallsExecuted,
            tokenCount: tokenCount,
            totalTime: totalTime,
            firstTokenTime: firstTokenTime ? firstTokenTime - startTime : null
        }
    };
}

/**
 * Example usage function
 */
async function exampleUsage() {
    console.log('🧪 GPT-OSS Tool Call Integration Example');
    console.log('=' * 50);
    
    try {
        // Example: Query that might trigger a tool call
        const contextName = "gpt_oss_demo";
        
        // First, send a prompt that might trigger a tool call
        await queries.llmContextSendPrompt(fqdn, {
            context_name: contextName,
            user_prompt: "Can you describe in a few sentences the goal of the Secretarium Identity Protocol?"
        });
        
        // Execute the query with tool call support
        const result = await executeQueryWithGptOssToolCalls(contextName, 10);
        
        console.log('\n📊 Final Results:');
        console.log(`✅ Success: ${result.success}`);
        console.log(`📝 Response length: ${result.response.length} characters`);
        console.log(`🔧 Tool calls executed: ${result.stats.toolCallsExecuted}`);
        console.log(`🔄 Iterations: ${result.stats.iterations}`);
        console.log(`⏱️ Total time: ${result.stats.totalTime} ms`);
        
    } catch (error) {
        console.error(`❌ Error in example usage: ${error.message}`);
    }
}

// Export the functions for use in other modules
export {
    enhancedResponseCallback,
    executeQueryWithGptOssToolCalls,
    exampleUsage
};

// Run example if this file is executed directly
if (import.meta.url === `file://${process.argv[1]}`) {
    exampleUsage();
}