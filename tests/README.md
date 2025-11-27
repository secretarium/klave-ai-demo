# Klave AI & MCP Demo Suite

A comprehensive demonstration suite showcasing Klave's AI and Model Context Protocol (MCP) capabilities through 4 focused demos.

## 🏗️ Architecture Overview

```
tests/
├── common/                          # Shared infrastructure
│   ├── platform/                    # Unified Platform SDK (105 functions + AI operations)
│   │   ├── connection.js           # Connection management
│   │   ├── transactional.js        # Write operations  
│   │   ├── query.js                # Read operations
│   │   └── sdk.js                  # Complete unified interface
│   ├── models/                     # Model management
│   └── utils/                      # Utilities
├── demos/                          # 4 main demo files
│   ├── klave-ai-demo.js           # Basic AI functionality
│   ├── klave-ai-rag-demo.js       # RAG with documents
│   ├── klave-mcp-weather-demo.js  # Weather data integration
│   └── klave-mcp-polygon-demo.js  # Financial data integration
└── legacy/                        # Preserved old structure
    ├── klave-ai-debug/
    └── klave-ai-rag-demo/
```

## 🚀 Quick Start

### Install Dependencies
```bash
npm install
```

### Run Individual Demos
```bash
# Basic AI functionality
node index.js ai-demo

# RAG with document retrieval
node index.js ai-rag-demo

# Weather data integration via MCP
node index.js mcp-weather

# Financial data integration via MCP
node index.js mcp-polygon

# Install AI models cache
node index.js models

# Run all demos sequentially
node index.js all-demos
```

## 📚 Demo Descriptions

### 1. Basic AI Demo (`klave-ai-demo.js`)
**Purpose**: Demonstrates core AI capabilities
- ✅ Model loading and management
- ✅ Basic text generation and inference
- ✅ Context management
- ✅ Simple prompt/response workflow

**Features**:
- Meta Llama 3.1 8B Instruct model
- Chat-based conversation interface
- Streaming response generation
- Automatic resource cleanup

### 2. RAG Demo (`klave-ai-rag-demo.js`)  
**Purpose**: Retrieval Augmented Generation with documents
- ✅ Document ingestion and embeddings
- ✅ PostgreSQL vector database integration
- ✅ Context-aware retrieval and generation
- ✅ RAG workflow with real documents

**Features**:
- Microsoft Phi-3.5 Mini model optimized for RAG
- Vector embeddings generation
- PostgreSQL with pgvector extension
- Document similarity search
- Context-enhanced responses

### 3. Weather MCP Demo (`klave-mcp-weather-demo.js`)
**Purpose**: Real-time weather data integration
- ✅ OpenWeather API via Pipedream MCP server
- ✅ MCP server setup and session management
- ✅ Tool calling and response handling
- ✅ AI model integration with external data

**Features**:
- Mistral 24B model for tool calling
- Real-time weather queries
- Multi-step tool execution workflow
- Error handling and recovery

### 4. Polygon MCP Demo (`klave-mcp-polygon-demo.js`)
**Purpose**: Financial data integration
- ✅ Stock prices and financial data from Polygon API
- ✅ MCP server setup and session management  
- ✅ Financial tool calling and response handling
- ✅ AI model integration with financial data sources

**Features**:
- Mistral 24B model for financial analysis
- Real-time stock data queries
- Company financials and historical data
- Investment disclaimers and risk warnings

## 🔧 Configuration

### Environment Variables
```bash
# API Keys (optional - demos work without them)
export OPENWEATHER_API_KEY="your_openweather_key"
export POLYGON_API_KEY="your_polygon_key"

# Klave Configuration
export KLAVE_ENDPOINT="your_klave_endpoint"
export FQDN="your_fqdn"
export WASM_TEST_APP="path_to_wasm_app"
```

### Test Modes
The suite supports multiple configuration modes via `TEST_CONFIGURATION`:

- **models**: Local demo cache installation
- **mcp**: MCP client testing
- **debug**: Remote server debugging
- **quick**: Quick validation tests

## 🏛️ Platform SDK Integration

### Complete SDK Coverage
The platform SDK wrapper provides access to all 105 functions from `platform/crates/klave/wit/sdk/sdk.wit`:

#### Connection Management
- `withConnection(user, callback)` - Wraps operations with proper connection handling
- `testConnection(user)` - Tests connection status

#### High-Level AI Operations (`ai.js`)
- `getModels()`, `getTokenizers()` - Model and tokenizer queries with connection management
- `graphSaveComponent()`, `graphLoadByName()`, `graphUnloadByName()` - Component management
- `graphInitExecutionContext()`, `graphDeleteExecutionContext()` - Context management
- `inferenceAddPrompt()`, `inferenceGetResponse()` - Inference with streaming and metrics
- `ragCreate()`, `ragAddDocument()`, `ragList()` - RAG system management
- `pgsqlCreate()`, `pgsqlList()` - PostgreSQL connection management

#### Transaction Operations (Write)
- Graph operations: `graphSaveComponent`, `graphLoadByName`, `graphUnloadByName`
- Inference operations: `inferenceAddPrompt`, `inferenceAddFrame`
- Crypto operations: `generateKey`, `importKey`, `saveKey`
- PostgreSQL: `sqlExec`
- MCP: `mcpUpdateTools`, `mcpInstallNode`

#### Query Operations (Read)  
- Graph operations: `graphModels`, `graphTokenizers`, `graphModelNEmbd`
- Inference operations: `inferenceGetPieces`, `inferenceEncode`, `inferenceDecode`
- Crypto operations: `keyExists`, `exportKey`, `getPublicKey`
- PostgreSQL: `connectionOpen`, `sqlQuery`
- MCP: `mcpServerCreate`, `mcpToolList`, `mcpToolCall`
- LLM: `llmContextCreate`, `llmContextSendPrompt`, `llmContextGetResponse`

### Usage Patterns

#### With Connection Management
```javascript
import { withConnectionQuery, withConnectionTx } from '../common/platform/sdk.js';

// Automatic connection handling
const result = await withConnectionQuery.graphModels('user1');
await withConnectionTx.graphSaveComponent('user1', componentJson);
```

#### Direct Access
```javascript
import { withConnection, graphModels, graphSaveComponent } from '../common/platform/sdk.js';

// Manual connection management
await withConnection('user1', async () => {
    const models = await graphModels();
    await graphSaveComponent(componentJson);
});
```

## 🔍 Development Guidelines

### Adding New Demos
1. Create new demo file in `tests/demos/`
2. Import platform SDK: `import { withConnection, withConnectionQuery, withConnectionTx } from '../common/platform/sdk.js';`
3. Follow the demo pattern: setup → execute → cleanup
4. Add demo to `index.js` switch statement
5. Update help text

### Platform SDK Extensions
1. Add new operations to appropriate file:
   - `transactional.js` for write operations
   - `query.js` for read operations
2. Add wrapped versions to `sdk.js`
3. Export from `common/index.js`

### Best Practices
- ✅ Always use connection wrappers for reliability
- ✅ Implement proper error handling and cleanup
- ✅ Provide clear console output and progress indication
- ✅ Test both success and failure scenarios
- ✅ Document configuration requirements

## 🧪 Testing & Validation

### Manual Testing
```bash
# Test individual components
node index.js models       # Verify model loading
node index.js ai-demo      # Test basic AI
node index.js ai-rag-demo  # Test RAG functionality

# Test MCP integration
node index.js mcp-weather  # Test weather API
node index.js mcp-polygon  # Test financial API

# Full validation
node index.js all-demos    # Run complete suite
```

### Automated Validation
Each demo returns a structured result object for automated testing:
```javascript
{
    success: boolean,
    modelName: string,
    contextName: string,
    testsRun: number,
    testsSuccessful: number,
    toolCallsExecuted: number,
    duration: number,
    results: array
}
```

## 📈 Performance & Monitoring

### Resource Management
- Automatic connection cleanup in all demos
- Context deletion after demo completion
- Model management with inactivity timeouts
- Memory-efficient streaming responses

### Monitoring Points
- Connection success/failure rates
- Model loading times
- Inference response times
- Tool call execution success
- MCP session health

## 🔒 Security Considerations

### API Keys
- All API keys are optional
- Demos gracefully handle missing credentials
- No hardcoded secrets in codebase

### Connection Security
- Proper connection lifecycle management
- Error handling prevents connection leaks
- Secure credential handling

## 🤝 Contributing

1. Follow the established platform SDK patterns
2. Add comprehensive error handling
3. Include progress logging and user feedback
4. Test with and without API credentials
5. Update documentation for new features

## 📝 Migration Notes

### From Legacy Structure
The old test structure has been preserved in `tests/legacy/` for reference. Key changes:

- **Centralized Platform SDK**: All 105 wit functions available through common interface
- **Connection Management**: Automatic connection handling across all operations  
- **Focused Demos**: Single-purpose demo files replacing complex test suites
- **Clean Separation**: Platform SDK, application logic, and demos clearly separated

### Breaking Changes
- Import paths changed from legacy modules to new structure
- Connection management now handled automatically
- Some function signatures updated for consistency

This refactoring provides a clean, maintainable, and extensible foundation for Klave AI and MCP demonstrations.
