import dotenv from 'dotenv';
import fs from 'fs';
import https from 'https';
import express from 'express';
import bodyParser from 'body-parser';
import path from 'path';
import { fileURLToPath } from 'url';
import multer from 'multer';
import { klaveCloseConnection, klaveOpenConnection, TEST_CONFIGURATION } from '../common/config.js';

const upload = multer({ dest: '/tmp/uploads' });
const __dirname = path.dirname(fileURLToPath(import.meta.url));
dotenv.config({ path: path.join(__dirname, '.env') });

// Polygon MCP server configuration
const SECRETARIUM_RAG_MCP_SERVER = {
    name: process.env.HTTPS_SERVER_NAME + "-mcp",
    url: "https://" + process.env.HTTPS_SERVER_NAME + ":" + process.env.HTTPS_SERVER_PORT + "/https-to-scp/",
    auth_type: "None",
    auth_config: {
        auth_type: "None",
        token: null,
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
            name: "Klave MCP Client",
            version: "1.0.0"
        }
    },
    description: "Klave MCP server for Secretarium Rag API"
};

/**
 * Main HTTPS to SCP demo function
 */
export const runHttpsToScp = async (user = 'user2') => {
    console.log("🚀 KLAVE MCP HTTPS TO SCP DEMO");
    console.log("=" .repeat(65));
    console.log(`Configuration: ${TEST_CONFIGURATION.description}`);
    console.log(`FQDN: ${TEST_CONFIGURATION.fqdn}`);
    console.log(`User: ${user}`);
    console.log();
    
    let scpConnection = null;
    let server = null;
    try {

        // Start HTTP server to receive REST API requests and forward to SCP
        console.log("\uD83C\uDF10 Starting HTTPS to SCP proxy server...");

        // Open SCP connection before starting server
        scpConnection = await klaveOpenConnection(user);
        if (!scpConnection) {
            throw new Error('Failed to open SCP connection');
        }

        // Load certs
        const cert = fs.readFileSync(process.env.CERT_FILE);
        const key = fs.readFileSync(process.env.KEY_FILE);

        // Import JSON-RPC method handlers (assume exported from jsonrpc.js)
        let methodHandlers = {};
        try {
            const mod = await import('./jsonrpc.js');
            methodHandlers = mod.methodHandlers;
        } catch (e) {
            methodHandlers = {};
        }

        // Create Express app
        const app = express();
        app.use(bodyParser.json());

        // JSON-RPC endpoint
        app.post('/https-to-scp/', async (req, res) => {
            const { method, params, id } = req.body;
            if (!methodHandlers[method]) {
                return res.json({ jsonrpc: "2.0", id, error: { code: -32601, message: "Method not found" } });
            }
            try {
                const result = await methodHandlers[method](params, req);
                res.json({ jsonrpc: "2.0", id, result });
            } catch (err) {
                res.json({ jsonrpc: "2.0", id, error: { code: -32000, message: err.message } });
            }
        });

        // Example additional endpoints (REST style)
        app.get('/health', (req, res) => res.json({ status: 'ok' }));
        app.get('/info', (req, res) => res.json({ name: SECRETARIUM_RAG_MCP_SERVER.name, description: SECRETARIUM_RAG_MCP_SERVER.description }));

        app.post('/upload', upload.single('file'), (req, res) => {
            // req.file contains uploaded file info
            // req.body contains other form fields
            res.json({ status: 'ok', file: req.file });
        });

        // Start HTTPS server
        server = https.createServer({ key, cert }, app);
        await new Promise((resolve, reject) => {
            server.listen(process.env.HTTPS_SERVER_PORT, (err) => {
                if (err) reject(err);
                else resolve();
            });
        });
        console.log('✅ HTTPS MCP server running at ' + "https://" + process.env.HTTPS_SERVER_NAME + ":" + process.env.HTTPS_SERVER_PORT + "/" + process.env.TEST_MODE + "/");

        // Close SCP connection when server closes
        server.on('close', async () => {
            if (scpConnection) {
                await klaveCloseConnection(scpConnection);
                scpConnection = null;
            }
        });

        return { success: true };

    } catch (error) {
        console.error(`❌ HTTPS to SCP Demo failed: ${error.message}`);
        // Ensure SCP connection is closed on error
        if (scpConnection) {
            await klaveCloseConnection(scpConnection);
            scpConnection = null;
        }
        return {
            error: error.message
        };

    } finally {
        // Context cleanup is now handled within the persistent connection
        // No additional cleanup needed here since context is deleted within the workflow
    }
}

// Export for use in other modules
export default runHttpsToScp;

