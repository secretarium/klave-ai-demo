# Klave AI MCP Client

A Rust-based Model Context Protocol (MCP) client for the Klave platform, built with WebAssembly and designed to interact with MCP servers.

## Features

- **MCP Server Management**: Create, delete, and list MCP servers
- **Session Management**: Initialize, manage, and close sessions with MCP servers
- **Tool Operations**: List available tools and call them with parameters
- **Resource Management**: List and read resources from MCP servers
- **Prompt Operations**: List available prompts and get prompt templates
- **Secure Communication**: Built-in encryption and authentication support
- **Ledger Storage**: Persistent storage using Klave's ledger system

## Architecture

The project follows a modular architecture similar to the `klave-ai-rag` project:

```
src/
├── lib.rs              # Main entry point with route registration
├── mcp_types.rs        # Core MCP type definitions
├── mcp_server.rs       # Server management functionality
├── mcp_session.rs      # Session management
├── mcp_tools.rs        # Tool operations
├── mcp_resources.rs    # Resource operations
├── mcp_prompts.rs      # Prompt operations
├── ledger_servers.rs   # Server persistence
├── ledger_sessions.rs  # Session persistence
├── utils.rs            # Utility functions
└── crypto.rs           # Cryptographic operations
```

## MCP Protocol Support

This client implements the Model Context Protocol specification including:

- **Protocol Version**: 2024-11-05
- **Capabilities**: Tools, Resources, Prompts, and Logging
- **JSON-RPC**: Standard JSON-RPC 2.0 communication
- **Authentication**: Support for various auth methods (API Key, Bearer, Basic)

## Usage

### Server Management

```rust
// Create a new MCP server
mcp_server_create({
    "name": "example-server",
    "url": "https://api.example.com/mcp",
    "auth_type": "Bearer",
    "auth_config": {
        "auth_type": "Bearer",
        "token": "your-api-token"
    }
})

// List all servers
mcp_server_list({})

// Delete a server
mcp_server_delete({
    "server_id": "server-uuid"
})
```

### Session Management

```rust
// Connect to a server
mcp_server_connect({
    "server_id": "server-uuid"
})

// Initialize a session with capabilities
mcp_session_initialize({
    "server_id": "server-uuid",
    "capabilities": {
        "tools": { "list_changed": true },
        "resources": { "subscribe": true, "list_changed": true },
        "prompts": { "list_changed": true }
    }
})

// Check session status
mcp_session_status({
    "session_id": "session-uuid"
})

// Close a session
mcp_session_close({
    "session_id": "session-uuid"
})
```

### Tool Operations

```rust
// List available tools
mcp_tool_list({
    "session_id": "session-uuid"
})

// Call a tool
mcp_tool_call({
    "session_id": "session-uuid",
    "tool_name": "search",
    "arguments": {
        "query": "search term",
        "limit": 10
    }
})
```

### Resource Operations

```rust
// List available resources
mcp_resource_list({
    "session_id": "session-uuid"
})

// Read a specific resource
mcp_resource_read({
    "session_id": "session-uuid",
    "resource_uri": "file://path/to/resource"
})
```

### Prompt Operations

```rust
// List available prompts
mcp_prompt_list({
    "session_id": "session-uuid"
})

// Get a prompt template
mcp_prompt_get({
    "session_id": "session-uuid",
    "prompt_name": "code-review",
    "arguments": {
        "language": "rust",
        "file": "src/main.rs"
    }
})
```

## Security Features

- **Encrypted Storage**: Sensitive data is encrypted before storage
- **Key Management**: Secure key generation and management
- **Authentication**: Support for multiple authentication methods
- **Data Integrity**: Hash verification for stored data
- **Secure Communication**: HTTPS-only communication with MCP servers

## Building

This project is designed to be built as part of the Klave platform ecosystem:

```bash
# From the sanctum-app root directory
cargo build --target wasm32-unknown-unknown --release
```

## Integration

The MCP client integrates with the Klave SDK and provides:

- **Ledger Storage**: Persistent storage for servers and sessions
- **HTTP Client**: Secure HTTP communication
- **Cryptographic Operations**: Encryption, signing, and key management
- **Notification System**: Status updates and error reporting

## Error Handling

All operations include comprehensive error handling with descriptive error messages. Errors are returned as JSON responses with appropriate error codes and descriptions.

## Future Enhancements

- **WebSocket Support**: Real-time communication with MCP servers
- **Caching**: Response caching for improved performance
- **Monitoring**: Session monitoring and health checks
- **Bulk Operations**: Batch operations for tools and resources
- **Advanced Authentication**: OAuth and other authentication methods
