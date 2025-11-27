/**
 * Common Configuration Manager for Klave AI Testing Suite
 * 
 * This module provides centralized configuration management for all test modes:
 * - models: Demo cache installation (local testing)
 * - mcp: MCP client testing
 * - debug: Remote server debugging on gandalf4
 * - quick: Quick validation tests
 */

// Import base network functions
import { 
  klaveTransaction, 
  klaveQuery, 
  klaveCloseConnection, 
  klaveOpenConnection, 
  klaveAddKredits, 
  klaveAddKreditsForTransaction,
  klaveAddKreditsForQuery,
  klaveGenerateKreditPk, 
  klaveQueryUntil, 
  KLAVE_DCAPP_WASM_MANAGER 
} from '../../klave_network.js';

// Test mode from environment or arguments
const TEST_MODE = process.env.TEST_MODE || 'models';

// Available configurations
const CONFIGURATIONS = {
  'ai-demo': {
    endpoint: process.env.KLAVE_ENDPOINT || 'wss://gandalf4.node.secretarium.org:5042/',
    fqdn: process.env.FQDN || 'rag_jeremie_contract_0_0_1_remote',
    wasmApp: process.env.WASM_TEST_APP || './config/wasm/klave_ai_rag_jeremie.b64',
    description: 'Basic AI functionality demo',
    mode: 'debug'
  },
  'ai-rag-demo': {
    endpoint: process.env.KLAVE_ENDPOINT || 'wss://gandalf4.node.secretarium.org:5042/',
    fqdn: process.env.FQDN || 'rag_jeremie_contract_0_0_1_remote',
    wasmApp: process.env.WASM_TEST_APP || './config/wasm/klave_ai_rag_jeremie.b64',
    description: 'RAG with documents demo',
    mode: 'debug'
  },
  'mcp-weather': {
    endpoint: process.env.KLAVE_ENDPOINT || 'wss://gandalf4.node.secretarium.org:5042/',
    fqdn: process.env.FQDN || 'klave_ai_mcp_client',
    wasmApp: process.env.WASM_TEST_APP || './config/wasm/klave_ai_mcp_client.b64',
    description: 'Weather MCP demo',
    mode: 'debug'
  },
  'mcp-polygon': {
    endpoint: process.env.KLAVE_ENDPOINT || 'wss://gandalf4.node.secretarium.org:5042/',
    fqdn: process.env.FQDN || 'klave_ai_mcp_client',
    wasmApp: process.env.WASM_TEST_APP || './config/wasm/klave_ai_mcp_client.b64',
    description: 'Polygon MCP demo',
    mode: 'debug'
  },
  'rag-mcp-server': {
    endpoint: process.env.KLAVE_ENDPOINT || 'wss://gandalf4.node.secretarium.org:5043/',
    fqdn: process.env.FQDN || 'klave_ai_mcp_client',
    wasmApp: process.env.WASM_TEST_APP || './config/wasm/klave_ai_mcp_client.b64',
    description: 'Rag MCP Server demo',
    mode: 'debug'
  },
  'deploy-multimodal': {
    endpoint: process.env.KLAVE_ENDPOINT || 'wss://thranduil1.node.secretarium.org:5035/',
    fqdn: process.env.FQDN || 'klave_ai_multimodal',
    wasmApp: process.env.WASM_TEST_APP || './config/wasm/klave_ai_rag_jeremie.b64',
    description: 'Deploy Multimodal app to Klave',
    mode: 'debug'
  },
  'deploy-mcp': {
    endpoint: process.env.KLAVE_ENDPOINT || 'wss://gandalf4.node.secretarium.org:5042/',
    fqdn: process.env.FQDN || 'klave_ai_mcp_client',
    wasmApp: process.env.WASM_TEST_APP || './config/wasm/klave_ai_mcp_client.b64',
    description: 'Deploy MCP app to Klave',
    mode: 'debug'
  },
  'deploy-rag-mcp-server': {
    endpoint: process.env.KLAVE_ENDPOINT || 'wss://gandalf4.node.secretarium.org:5042/',
    fqdn: process.env.FQDN || 'klave_ai_rag_mcp_server',
    wasmApp: process.env.WASM_TEST_APP || './config/wasm/klave_ai_rag_mcp_server.b64',
    description: 'Deploy Rag MCP Server app to Klave',
    mode: 'debug'
  },
  'models': {
    endpoint: process.env.KLAVE_ENDPOINT || 'wss://thranduil1.node.secretarium.org:5035/',
    fqdn: process.env.FQDN || 'klave_ai_multimodal',
    wasmApp: process.env.WASM_TEST_APP || './config/wasm/klave_ai_rag_jeremie.b64',
    description: 'Load models into Klave',
    mode: 'debug'
  },
  'https-to-scp': {
    endpoint: process.env.KLAVE_ENDPOINT,
    fqdn: process.env.FQDN || 'klave_ai_rag_mcp_server',
    mode: 'debug'
  },
  'init-mcp-server': {
    endpoint: process.env.KLAVE_ENDPOINT,
    fqdn: process.env.FQDN || 'klave_ai_rag_mcp_server',
    mode: 'debug'
  }  

};

// Validate required environment variables for debug mode
const validateEnvironment = (config) => {
  if (config.mode === 'debug') {
    if (!config.endpoint) {
      throw new Error('KLAVE_ENDPOINT environment variable must be set for debug mode');
    }
    if (!config.fqdn) {
      throw new Error('FQDN environment variable must be set for debug mode');
    }
  }
};

// Get current configuration
const getCurrentConfig = () => {
  const config = CONFIGURATIONS[TEST_MODE];
  if (!config) {
    console.warn(`⚠️  Unknown test mode '${TEST_MODE}', falling back to 'models' configuration`);
    return CONFIGURATIONS.models;
  }
  
  validateEnvironment(config);
  return config;
};

// Get current configuration
const config = getCurrentConfig();

// Use the FQDN as configured
const finalFqdn = config.fqdn;

// Export configuration values
export const TEST_CONFIGURATION = {
  mode: TEST_MODE,
  ...config,
  fqdn: finalFqdn
};

// Legacy exports for backward compatibility
export const app_id = process.env.APP_ID || 'test_app_0_0_1';
export const fqdn = finalFqdn;
export const WASM_TEST_APP = config.wasmApp;
export const KLAVE_ENDPOINT = config.endpoint;

// Configuration info display
export const getConfigInfo = () => {
  console.log(`🔧 Test Mode: ${TEST_CONFIGURATION.mode}`);
  console.log(`   Endpoint: ${TEST_CONFIGURATION.endpoint || 'Not set'}`);
  console.log(`   FQDN: ${TEST_CONFIGURATION.fqdn}`);
  console.log(`   WASM App: ${TEST_CONFIGURATION.wasmApp || 'Not set'}`);
  console.log(`   Description: ${TEST_CONFIGURATION.description}`);
  return TEST_CONFIGURATION;
};

// Re-export network functions for convenience
export {
  klaveTransaction,
  klaveQuery,
  klaveCloseConnection,
  klaveOpenConnection,
  klaveAddKredits,
  klaveAddKreditsForTransaction,
  klaveAddKreditsForQuery,
  klaveGenerateKreditPk,
  klaveQueryUntil,
  KLAVE_DCAPP_WASM_MANAGER
};
