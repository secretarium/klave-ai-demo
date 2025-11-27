/**
 * GPT-OSS Tool Call Utilities
 * 
 * Simple utilities to integrate GPT-OSS tool call parsing into existing MCP workflows.
 * These functions can be easily added to your existing demo files.
 */

import { parseGptOssResponse, hasToolCalls } from './gpt_oss_parser.js';

/**
 * Enhanced tool call detector that works with both native and GPT-OSS formats
 * Drop-in replacement for existing tool call detection logic
 * 
 * @param {Object} pieceResult - The piece result from LLM response  
 * @param {string} accumulatedText - The full response text accumulated so far
 * @returns {Object|null} Tool call data in the standard format, or null
 */
export function detectToolCall(pieceResult, accumulatedText) {
    // Check for native tool calls first (existing behavior)
    if (pieceResult.has_tool_call && pieceResult.tool_call) {
        console.log(`\n💼 Native tool call detected: ${pieceResult.tool_call.function_name}`);
        return {
            ...pieceResult.tool_call,
            source: 'native'
        };
    }
    
    // Check for GPT-OSS formatted tool calls
    if (accumulatedText && hasToolCalls(accumulatedText)) {
        const parsed = parseGptOssResponse(accumulatedText);
        if (parsed.toolCall) {
            console.log(`\n🔧 GPT-OSS tool call detected: ${parsed.toolCall.function_name}`);
            console.log(`📊 Analysis: ${parsed.analysis || 'N/A'}`);
            return {
                ...parsed.toolCall,
                source: 'gpt-oss',
                analysis: parsed.analysis
            };
        }
    }
    
    return null;
}

/**
 * Simple wrapper around your existing response callback to add GPT-OSS support
 * 
 * @param {Function} originalCallback - Your existing response callback
 * @param {string} accumulatedText - The full response text so far  
 * @returns {Function} Enhanced callback function
 */
export function enhanceResponseCallback(originalCallback, accumulatedText) {
    return async (pieceResult) => {
        // Call original callback first
        const originalResult = await originalCallback(pieceResult);
        
        // If original callback didn't detect a tool call, check for GPT-OSS format
        if (!pieceResult.has_tool_call && accumulatedText) {
            const toolCall = detectToolCall(pieceResult, accumulatedText);
            if (toolCall && toolCall.source === 'gpt-oss') {
                // Modify pieceResult to include the detected tool call
                pieceResult.has_tool_call = true;
                pieceResult.tool_call = {
                    function_name: toolCall.function_name,
                    arguments: toolCall.arguments
                };
                return true; // Signal that a tool call was detected
            }
        }
        
        return originalResult;
    };
}

/**
 * Quick integration helper - just replace your tool call detection with this
 * 
 * Example usage in your existing code:
 * 
 * // OLD:
 * if (pieceResult.has_tool_call && pieceResult.tool_call) {
 *     toolCallData = pieceResult.tool_call;
 * }
 * 
 * // NEW:
 * const detectedToolCall = detectToolCall(pieceResult, fullResponse + iterationResponse);
 * if (detectedToolCall) {
 *     toolCallData = detectedToolCall;
 * }
 */

/**
 * Extract just the core tool call info (function_name and arguments) for compatibility
 * @param {Object} toolCallData - Tool call data from detectToolCall
 * @returns {Object} Core tool call data compatible with existing code
 */
export function extractCoreToolCall(toolCallData) {
    if (!toolCallData) return null;
    
    return {
        function_name: toolCallData.function_name,
        arguments: toolCallData.arguments
    };
}

/**
 * Example of minimal integration into existing code
 */
export function exampleMinimalIntegration() {
    console.log(`
🔧 Minimal Integration Example:

// 1. Import the utility
import { detectToolCall, extractCoreToolCall } from './gpt_oss_utils.js';

// 2. In your response callback, replace this:
if (pieceResult.has_tool_call && pieceResult.tool_call) {
    console.log(\`💼 Tool call detected: \${pieceResult.tool_call.function_name}\`);
    toolCallData = pieceResult.tool_call;
    return true;
}

// With this:
const detectedToolCall = detectToolCall(pieceResult, fullResponse + iterationResponse);
if (detectedToolCall) {
    console.log(\`💼 Tool call detected: \${detectedToolCall.function_name}\`);
    toolCallData = extractCoreToolCall(detectedToolCall);
    return true;
}

// 3. That's it! Your existing tool execution code will work unchanged.
`);
}

// Show example if run directly
if (import.meta.url === `file://${process.argv[1]}`) {
    exampleMinimalIntegration();
}