# Common Klave AI Testing Suite

This folder contains shared functionality used across all test modes in the Klave AI testing suite. It eliminates code duplication and provides a centralized location for common operations.

## 📁 Structure

```
tests/common/
├── index.js              # Main export hub - import everything from here
├── config.js             # Configuration management for all test modes
├── sdk/
│   └── klave_ai_sdk.js   # Core Klave AI SDK functions
├── models/
│   └── model_manager.js  # AI model management and loading
└── utils/
    ├── deployment.js     # App deployment and file operations  
    └── rag_utils.js      # RAG (Retrieval-Augmented Generation) utilities
```

## 🚀 Usage

### Import Everything (Recommended)
```javascript
import { 
  getConfigInfo, 
  testLlamaCppQwen, 
  runFullRagDemo, 
  initializeNode 
} from './tests/common/index.js';
```

### Import Specific Modules
```javascript
import { getConfigInfo } from './tests/common/config.js';
import { testLlamaCppQwen } from './tests/common/models/model_manager.js';
import { runFullRagDemo } from './tests/common/utils/rag_utils.js';
```

## 🔧 Configuration Management

The common configuration system supports multiple test modes:

- **`models`**: Local demo cache installation
- **`mcp`**: MCP client testing  
- **`debug`**: Remote server debugging (requires env vars)
- **`quick`**: Quick validation tests

### Environment Variables

For **debug mode**, these are **required**:
```bash
export KLAVE_ENDPOINT=gandalf4.secretivecomputing.org:7777
export FQDN=your_base_fqdn
export WASM_TEST_APP=config/wasm/klave_ai_rag_demo.b64
```

For other modes, these are **optional** (with defaults):
```bash
export KLAVE_ENDPOINT=your_endpoint
export WASM_TEST_APP=./config/wasm/klave_ai_rag_demo.b64
```

## 📚 Available Functions

### Configuration
- `getConfigInfo()` - Display current configuration
- `TEST_CONFIGURATION` - Access current config object

### Model Management  
- `testLlamaCppMetaLlama()` - Load Meta Llama 3.2 1B
- `testLlamaCppMicrosoftPhi()` - Load Microsoft Phi 3.5 Mini
- `testLlamaCppQwen()` - Load Qwen 2.5 0.5B
- `testLlamaCppSmolVlm()` - Load SmolVLM vision model
- `testLlamaCppWhisperLarge()` - Load Whisper Large audio model
- `loadMistralForRag()` - Load Mistral 7B for RAG operations

### Core AI Operations
- `getModels()` - Get available models
- `graphInitExecutionContext()` - Initialize inference context
- `inferenceAddPrompt()` - Add prompt for inference
- `inferenceRagAddPrompt()` - Add RAG-enhanced prompt

### Deployment
- `initializeNode()` - Initialize and deploy app
- `generateKreditPk()` - Generate Kredit private key
- `deployApp()` - Deploy application

### RAG Operations
- `runFullRagDemo()` - Complete RAG demo workflow
- `createRagDatabase()` - Create new RAG database
- `buildRagFromFolder()` - Build RAG from document folder
- `performRagInference()` - Execute RAG-enhanced inference

## 🔄 Migration Guide

### Before (Old Structure)
```javascript
// Multiple imports from different folders
import { testLlamaCppQwen } from './tests/klave-ai-demo/llama_cpp.js';
import { getModels } from './tests/klave-ai-rag-demo/klave_ai_sdk.js';
import { testKlaveAIRagDemo } from './tests/klave-ai-rag-demo/rag_demo.js';
import { generateKreditPk } from './tests/klave-ai-rag-demo/wasm_manager.js';
```

### After (New Structure)
```javascript
// Single import from common
import { 
  testLlamaCppQwen, 
  getModels, 
  runFullRagDemo, 
  generateKreditPk 
} from './tests/common/index.js';
```

## 🎯 Benefits

1. **Elimination of Code Duplication**: Common functions are defined once
2. **Centralized Configuration**: All test modes use the same config system
3. **Easier Maintenance**: Changes only need to be made in one place
4. **Better Organization**: Related functionality is grouped together
5. **Simplified Imports**: Import everything from one location
6. **Environment-Driven**: Configuration is externalized to environment variables

## 🚨 Breaking Changes

- **Debug mode now requires environment variables** (no hardcoded defaults)
- **Import paths have changed** for functions that were moved to common
- **Some function names have been updated** for consistency

## 📋 Test Modes

Each test mode automatically configures itself based on the `TEST_MODE` environment variable:

```bash
# Models mode (demo cache installation)
export TEST_MODE=models
node index.js models

# MCP mode (client testing)  
export TEST_MODE=mcp
node index.js mcp

# Debug mode (remote server testing)
export TEST_MODE=debug
export KLAVE_ENDPOINT=gandalf4.secretivecomputing.org:7777
export FQDN=test_app
export WASM_TEST_APP=config/wasm/klave_ai_rag_demo.b64
node index.js debug

# Quick mode (validation)
export TEST_MODE=quick  
node index.js quick
```

## 🔍 Debug Mode Features

- **Randomized FQDN**: Automatically appends timestamp + random string to avoid conflicts
- **Strict Environment Validation**: Throws errors if required variables are missing
- **Enhanced Logging**: Detailed status reporting for remote debugging
- **User Role Separation**: Uses 'user1' for testing, 'klave1' for deployment
