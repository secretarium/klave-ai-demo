import { klaveQuery } from '../../klave_network.js';
import { TEST_CONFIGURATION } from '../common/config.js';

const user = `user2`;

// Basic JSON-RPC method handlers for MCP server
export const methodHandlers = {
    // JSON-RPC: initialize
    'initialize': async (params) => {
        let result = await klaveQuery(TEST_CONFIGURATION.mcp_server_fqdn, "mcp_initialize", params);
        return result;
    },

    // JSON-RPC: notifications/initialized
    'notifications/initialized': async () => {
        let result = await klaveQuery(TEST_CONFIGURATION.mcp_server_fqdn, "mcp_initialized", "");
        return result;
    },

    // JSON-RPC: tools/list
    'tools/list': async (params) => {
        let result = await klaveQuery(TEST_CONFIGURATION.mcp_server_fqdn, "mcp_tool_list", "");
        return result;
    },

    // JSON-RPC: tools/call
    'tools/call': async (params) => {
        let result = await klaveQuery(TEST_CONFIGURATION.mcp_server_fqdn, "mcp_tool_call", params);
        return result;
    }
};
