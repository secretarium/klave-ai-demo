/**
 * GPT-OSS Response Parser
 * 
 * Parses GPT-OSS responses to extract tool calls with function_name and arguments
 * compatible with the existing toolCallData format used in the MCP system.
 * 
 * Example input format:
 * `<|channel|>analysis<|message|>User asks: "Can you describe in a few sentences the goal of the Secretarium Identity Protocol?" Need to fetch from Secretarium technical docs. Use search-secretarium_tech_docs with query about goal of Identity Protocol. Return maybe 3-5 sentences. Use tool.<|end|><|start|>assistant<|channel|>commentary to=search-secretarium_tech_docs <|constrain|>json<|message|>{
 *   "query": "goal of Secretarium Identity Protocol",
 *   "nChunks": 5
 * }`
 */

/**
 * Parse GPT-OSS response to extract tool calls
 * @param {string} response - The raw GPT-OSS response
 * @returns {Object|null} Tool call data with function_name and arguments, or null if no tool call found
 */
export function parseGptOssToolCall(response) {
    try {
        // Look for the pattern: <|channel|>commentary to=FUNCTION_NAME <|constrain|>json<|message|>{...}
        const toolCallPattern = /<\|channel\|>commentary\s+to=([^\s<]+)\s*<\|constrain\|>json<\|message\|>(\{[^}]*\})/;
        const match = response.match(toolCallPattern);
        
        if (!match) {
            return null;
        }
        
        const functionName = match[1];
        const argumentsJson = match[2];
        
        // Parse the JSON arguments
        let parsedArguments;
        try {
            parsedArguments = JSON.parse(argumentsJson);
        } catch (jsonError) {
            console.warn(`⚠️ Failed to parse tool call arguments as JSON: ${jsonError.message}`);
            console.warn(`Raw arguments: ${argumentsJson}`);
            return null;
        }
        
        return {
            function_name: functionName,
            arguments: parsedArguments
        };
    } catch (error) {
        console.warn(`⚠️ Error parsing GPT-OSS tool call: ${error.message}`);
        return null;
    }
}

/**
 * Parse GPT-OSS response to extract multiple tool calls
 * @param {string} response - The raw GPT-OSS response
 * @returns {Array} Array of tool call data objects
 */
export function parseGptOssToolCalls(response) {
    try {
        const toolCalls = [];
        const toolCallPattern = /<\|channel\|>commentary\s+to=([^\s<]+)\s*<\|constrain\|>json<\|message\|>(\{[^}]*\})/g;
        
        let match;
        while ((match = toolCallPattern.exec(response)) !== null) {
            const functionName = match[1];
            const argumentsJson = match[2];
            
            try {
                const parsedArguments = JSON.parse(argumentsJson);
                toolCalls.push({
                    function_name: functionName,
                    arguments: parsedArguments
                });
            } catch (jsonError) {
                console.warn(`⚠️ Failed to parse tool call arguments as JSON: ${jsonError.message}`);
                console.warn(`Raw arguments: ${argumentsJson}`);
            }
        }
        
        return toolCalls;
    } catch (error) {
        console.warn(`⚠️ Error parsing GPT-OSS tool calls: ${error.message}`);
        return [];
    }
}

/**
 * Extract analysis message from GPT-OSS response
 * @param {string} response - The raw GPT-OSS response
 * @returns {string|null} The analysis message or null if not found
 */
export function parseGptOssAnalysis(response) {
    try {
        const analysisPattern = /<\|channel\|>analysis<\|message\|>([^<]+)<\|end\|>/;
        const match = response.match(analysisPattern);
        
        if (match) {
            return match[1].trim();
        }
        
        return null;
    } catch (error) {
        console.warn(`⚠️ Error parsing GPT-OSS analysis: ${error.message}`);
        return null;
    }
}

/**
 * Comprehensive parser that extracts all components from GPT-OSS response
 * @param {string} response - The raw GPT-OSS response
 * @returns {Object} Parsed response with analysis, toolCalls, and raw components
 */
export function parseGptOssResponse(response) {
    return {
        analysis: parseGptOssAnalysis(response),
        toolCalls: parseGptOssToolCalls(response),
        toolCall: parseGptOssToolCall(response), // Single tool call (backward compatibility)
        raw: response
    };
}

/**
 * Check if response contains tool calls
 * @param {string} response - The raw GPT-OSS response
 * @returns {boolean} True if response contains tool calls
 */
export function hasToolCalls(response) {
    const toolCallPattern = /<\|channel\|>commentary\s+to=([^\s<]+)\s*<\|constrain\|>json<\|message\|>/;
    return toolCallPattern.test(response);
}

// Example usage and testing
if (import.meta.url === `file://${process.argv[1]}`) {
    // Test with the example from the user request
    const testResponse = `<|channel|>analysis<|message|>User asks: "Can you describe in a few sentences the goal of the Secretarium Identity Protocol?" Need to fetch from Secretarium technical docs. Use search-secretarium_tech_docs with query about goal of Identity Protocol. Return maybe 3-5 sentences. Use tool.<|end|><|start|>assistant<|channel|>commentary to=search-secretarium_tech_docs <|constrain|>json<|message|>{
  "query": "goal of Secretarium Identity Protocol",
  "nChunks": 5
}`;

    console.log('🧪 Testing GPT-OSS Parser');
    console.log('=' * 50);
    
    const parsed = parseGptOssResponse(testResponse);
    console.log('📋 Full parsed response:', JSON.stringify(parsed, null, 2));
    
    const toolCall = parseGptOssToolCall(testResponse);
    console.log('🔧 Single tool call:', JSON.stringify(toolCall, null, 2));
    
    const hasTools = hasToolCalls(testResponse);
    console.log('🔍 Has tool calls:', hasTools);
    
    const analysis = parseGptOssAnalysis(testResponse);
    console.log('📊 Analysis:', analysis);
}