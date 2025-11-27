import { 
  testLlamaCppMetaLlama, 
  testLlamaCppMicrosoftPhi, 
  testLlamaCppQwen, 
  testLlamaCppSmolVlm, 
  getConfigInfo
} from './tests/common/index.js';

// Import deployment utilities
import { deployApp, generateKreditPk } from './tests/common/utils/deployment.js';

// Import the 4 main demo functions
// import { runKlaveAIDemo, runLoadModels } from './tests/demos/klave-ai-demo.js';
import { runKlaveAIRagDemo } from './tests/demos/klave-ai-rag-demo.js';
import { runWeatherMCPDemo } from './tests/demos/klave-mcp-weather-demo.js';
import { runPolygonMCPDemo } from './tests/demos/klave-mcp-polygon-demo.js';
import { runRagMcpServerDemo } from './tests/demos/klave-ai-rag-demo-mcp-server.js';
import { runHttpsToScp } from './tests/https_server/https_server.js';
import { runInitMcpServer } from './tests/demos/init-mcp-server.js';
import runKlaveAIDemo from './tests/demos/klave-ai-demo.js';

// Get test mode from command line arguments or environment
const TEST_MODE = process.argv[2] || process.env.TEST_MODE || 'help';

// Set TEST_MODE in environment for other modules
process.env.TEST_MODE = TEST_MODE;

console.log("🚀 KLAVE AI & MCP DEMO SUITE");
console.log("=" .repeat(50));

// Show current configuration
console.log("📊 Configuration Info:");
getConfigInfo();
console.log();

/**
 * Show help and available modes
 */
const showHelp = () => {
    console.log("📖 AVAILABLE DEMO MODES:");
    console.log("-" .repeat(50));
    console.log("1. models         - Install demo cache (load all AI models)");
    console.log("2. ai-demo        - Basic AI functionality demo (all or selected via AI_DEMO_MODEL)");
    console.log("   ai-demo-meta           - AI demo with Meta Llama only");
    console.log("   ai-demo-qwen           - AI demo with Qwen only");
    console.log("   ai-demo-microsoft-phi  - AI demo with Microsoft Phi only");
    console.log("3. ai-rag-demo    - RAG (Retrieval Augmented Generation) demo");
    console.log("4. mcp-weather    - MCP Weather API integration demo");
    console.log("5. mcp-polygon    - MCP Financial data integration demo");
    console.log("6. all-demos      - Run all 4 demos sequentially");
    console.log("");
    console.log("🏗️ DEPLOYMENT MODES:");
    console.log("-" .repeat(50));
    console.log("7. deploy-multimodal - Deploy Multimodal app to Klave (generateKreditPk + deployApp)");
    console.log("8. deploy-mcp        - Deploy MCP app to Klave (generateKreditPk + deployApp)");
    console.log("");
    console.log("💡 USAGE:");
    console.log("   node index.js [mode]");
    console.log("   npm run demo:ai");
    console.log("   npm run demo:rag");
    console.log("   npm run demo:weather");
    console.log("   npm run demo:polygon");
    console.log("");
    console.log("🔧 EXAMPLES:");
    console.log("   node index.js models        # Load all AI models");
    console.log("   node index.js ai-demo       # Basic AI functionality");
    console.log("   node index.js ai-rag-demo   # RAG with documents");
    console.log("   node index.js mcp-weather   # Weather data integration");
    console.log("   node index.js mcp-polygon   # Financial data integration");
};

/**
 * Mode 1: Install models cache
 */
const runModelCacheInstall = async () => {
    console.log("🧠 INSTALLING MODELS CACHE");
    console.log("-" .repeat(50));
    
    try {
        // Import and run the model cache installation from common tests
        console.log("Loading AI models for demo cache...");
          
        // Test all 4 language models + multimodal
        await testLlamaCppMetaLlama();
        await testLlamaCppMicrosoftPhi();
        await testLlamaCppQwen();
        await testLlamaCppSmolVlm();
        // await testLlamaCppWhisperLarge();
        
        console.log("✅ All models loaded successfully!");
        
        return { success: true };
        
    } catch (error) {
        console.error("❌ Error during model cache installation:", error);
        throw error;
    }
};

/**
 * Deploy RAG app to Klave
 */
const runDeployRAG = async () => {
    console.log("🏗️ DEPLOYING RAG APP TO KLAVE");
    console.log("=" .repeat(50));
    
    try {
        console.log("1️⃣ Generating Kredit Private Key...");
        await generateKreditPk();
        
        console.log("\n2️⃣ Deploying RAG App...");
        console.log(`📦 WASM File: ${process.env.WASM_TEST_APP}`);
        console.log(`🎯 FQDN: ${process.env.FQDN}`);
        await deployApp(true);
        
        console.log("\n✅ RAG App deployment completed successfully!");
        return { success: true, type: 'rag-deployment' };
        
    } catch (error) {
        console.error("❌ RAG deployment failed:", error);
        return { success: false, error: error.message, type: 'rag-deployment' };
    }
};

/**
 * Deploy MCP app to Klave
 */
const runDeployMCP = async () => {
    console.log("🌐 DEPLOYING MCP APP TO KLAVE");
    console.log("=" .repeat(50));
    
    try {
        console.log("1️⃣ Generating Kredit Private Key...");
        await generateKreditPk();
        
        console.log("\n2️⃣ Deploying MCP App...");
        console.log(`📦 WASM File: ${process.env.WASM_TEST_APP}`);
        console.log(`🎯 FQDN: ${process.env.FQDN}`);
        await deployApp(true);
        
        console.log("\n✅ MCP App deployment completed successfully!");
        return { success: true, type: 'mcp-deployment' };
        
    } catch (error) {
        console.error("❌ MCP deployment failed:", error);
        return { success: false, error: error.message, type: 'mcp-deployment' };
    }
};

/**
 * Deploy RAG MCP Server app to Klave
 */
const runDeployRAGMCPServer = async () => {
    console.log("\uD83D\uDEE0 DEPLOYING RAG MCP SERVER APP TO KLAVE");
    console.log("=" .repeat(50));
    try {
        console.log("1\uFE0F\u20E3 Generating Kredit Private Key...");
        await generateKreditPk();

        // Set WASM and FQDN for RAG MCP Server
        console.log(`📦 WASM File: ${process.env.WASM_TEST_APP}`);
        console.log(`🎯 FQDN: ${process.env.FQDN}`);
        await deployApp(true);

        console.log("\n✅ RAG MCP Server App deployment completed successfully!");
        return { success: true, type: 'rag-mcp-server-deployment' };
    } catch (error) {
        console.error("❌ RAG MCP Server deployment failed:", error);
        return { success: false, error: error.message, type: 'rag-mcp-server-deployment' };
    }
};

/**
 * Main demo runner
 */
const runTests = async () => {
    const startTime = Date.now();
    
    try {
        switch (TEST_MODE.toLowerCase()) {
            case 'models':
            case 'install':
            case 'cache':
                await runModelCacheInstall();
                break;

            case 'ai-demo-meta':
                process.env.AI_DEMO_MODEL = 'meta';
                await runKlaveAIDemo({ model: 'meta' });
                break;

            case 'ai-demo-qwen':
                process.env.AI_DEMO_MODEL = 'qwen';
                await runKlaveAIDemo({ model: 'qwen' });
                break;

            case 'ai-demo-microsoft-phi':
            case 'ai-demo-phi':
                process.env.AI_DEMO_MODEL = 'microsoft-phi';
                await runKlaveAIDemo({ model: 'microsoft-phi' });
                break;

            case 'ai-rag-demo':
            case 'rag':
            case 'rag-demo':
                await runKlaveAIRagDemo();
                break;

            case 'mcp-weather':
            case 'weather':
            case 'weather-demo':
                await runWeatherMCPDemo();
                break;

            case 'mcp-polygon':
            case 'polygon':
            case 'financial':
            case 'polygon-demo':
                await runPolygonMCPDemo();
                break;

            case 'rag-mcp-server':
                await runRagMcpServerDemo();
                break;

            // Deployment modes
            case 'deploy-multimodal':
                await runDeployRAG();
                break;

            case 'deploy-rag-mcp-server':
                await runDeployRAGMCPServer();
                break;

            case 'deploy-mcp':
                await runDeployMCP();
                break;

            case 'https-to-scp':
            case 'https_to_scp':
                await runHttpsToScp();
                break;

            case 'init-mcp-server':
                await runInitMcpServer();
                break;

            case 'help':
            case '--help':
            case '-h':
            default:
                showHelp();
                return;
        }
        
        const duration = ((Date.now() - startTime) / 1000).toFixed(1);
        console.log(`\n🏁 Demo completed in ${duration}s`);
        
    } catch (error) {
        console.error("💥 Demo execution failed:", error);
        process.exit(1);
    }
};

runTests();
