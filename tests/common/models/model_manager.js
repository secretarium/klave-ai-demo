/**
 * Common Model Management
 * 
 * Shared functions for AI model operations:
 * - Component saving and loading
 * - Model management (load, unload, save)
 * - Model definitions and configurations
 */

import { TEST_CONFIGURATION } from "../config.js";
import { openPersistentConnection, withConnectionQuery, withConnectionTx } from "../platform/sdk.js";

// ========================
// MODEL COMPONENT OPERATIONS
// ========================

export const saveComponent = async (user, url, name, description, type, engine_type, multimodal, dependencies = "", parent = "") => {    
    // Component object
    const component = {
        name: name,
        metadata: {
            type: type,
            local_path: url.split('/').pop(),
            url: url,
            description: description,
            format: "Gguf",
            engine_type: engine_type,
            engine_config: {
                "multimodal": multimodal,
            },
            tensor_type: "Fp32",
            dependencies: [ dependencies ],
            parent_component: parent,
        },
        encryption_type: "None",
        encryption_key: [],
        hash_type: "None",
        hash: [],
        is_loaded: false,
        access: "Public",
        inactivity_timeout: 30000
    };

    return await withConnectionTx.graphSaveComponent(user, TEST_CONFIGURATION.fqdn, component);
};

export const loadModel = async (user, name) => {    
    // Graph load input object
    const model_load_input = {
        model_name: name,
    };

    return await withConnectionTx.graphLoadByName(user, TEST_CONFIGURATION.fqdn, model_load_input);
};

export const unloadModel = async (user, fqdn, name) => {
    const model_unload_input = {
        model_name: name,
    };

    return await withConnectionTx.graphUnloadByName(user, fqdn, model_unload_input);
};

// ========================
// PREDEFINED MODEL CONFIGURATIONS
// ========================

// Language Models
export const MODEL_CONFIGS = {
    // Core Language Models
    META_LLAMA: {
        url: "Meta-Llama-3-8B-Instruct.Q4_K_M.gguf",
        name: "Meta-Llama-3-8B-Instruct.Q4_K_M.gguf",
        description: {
            brief: "Lightweight, efficient 8 billion parameter model for chat and text generation.",
            task: "text-generation"
        },
        type: "Model"
    },
    MICROSOFT_PHI: {
        url: "Phi-3-mini-4k-instruct-q4.gguf",
        name: "Phi-3-mini-4k-instruct-q4.gguf",
        description: {
            brief: "Compact, high-performance 4k parameter model optimized for instruction following.",
            task: "text-generation"
        },
        type: "Model"
    },
    QWEN: {
        url: "qwen2-7b-instruct-q4_k_m.gguf",
        name: "Qwen2-7b-instruct-q4_k_m.gguf",
        description: {
            brief: "Ultra-compact 0.5 billion parameter model for fast inference and chat applications.",
            task: "text-generation"
        },
        type: "Model"
    },
    
    // Multimodal Models
    SMOL_VLM_LANGUAGE: {
        url: "ggml-org_SmolVLM-500M-Instruct-GGUF_SmolVLM-500M-Instruct-Q8_0.gguf",
        name: "SmolVLM-500M-Language",
        description: {
            brief: "Compact vision-language model for image analysis and visual question answering.",
            task: "image-to-text"
        },
        type: "Model"
    },
    
    SMOL_VLM_PROJECTOR: {
        url: "ggml-org_SmolVLM-500M-Instruct-GGUF_mmproj-SmolVLM-500M-Instruct-Q8_0.gguf",
        name: "SmolVLM-500M-Projector",
        description: {
            brief: "Compact vision-language model for image analysis and visual question answering.",
            task: "image-to-text"
        },
        type: "Projector"
    }
};

// ========================
// CONVENIENT MODEL LOADING FUNCTIONS
// ========================

export const testLlamaCppMetaLlama = async (user = 'user1') => {
    console.log("🧠 Loading Meta Llama 3.2 1B Instruct...");
    const config = MODEL_CONFIGS.META_LLAMA;
    await saveComponent(user, config.url, config.name, config.description, config.type, "SgxLlamaCpp", false, "", "");
    await loadModel(user, config.name);
    console.log("✅ Meta Llama model loaded successfully!");
};

export const testLlamaCppMicrosoftPhi = async (user = 'user1') => {
    console.log("🧠 Loading Microsoft Phi 3.5 Mini Instruct...");
    const config = MODEL_CONFIGS.MICROSOFT_PHI;
    await saveComponent(user, config.url, config.name, config.description, config.type, "SgxLlamaCpp", false, "", "");
    await loadModel(user, config.name);
    console.log("✅ Microsoft Phi model loaded successfully!");
};

export const testLlamaCppQwen = async (user = 'user1') => {
    console.log("🧠 Loading Qwen 2.5 0.5B Instruct...");
    const config = MODEL_CONFIGS.QWEN;
    await saveComponent(user, config.url, config.name, config.description, config.type, "SgxLlamaCpp", false, "", "");
    await loadModel(user, config.name);
    console.log("✅ Qwen model loaded successfully!");
};

export const testLlamaCppSmolVlm = async (user = 'user1') => {
    console.log("👁️ Loading SmolVLM Vision Model...");

    const languageCfg = MODEL_CONFIGS.SMOL_VLM_LANGUAGE;
    await saveComponent(user, languageCfg.url, 
        languageCfg.name, languageCfg.description, languageCfg.type, "SgxLlamaCpp", true, "SmolVLM-500M-Projector", "");

    const projectorCfg = MODEL_CONFIGS.SMOL_VLM_PROJECTOR;
    await saveComponent(user, projectorCfg.url, 
        projectorCfg.name, projectorCfg.description, projectorCfg.type, "SgxLlamaCpp", true, "", "SmolVLM-500M-Language");
    await loadModel(user, projectorCfg.name);

    console.log("✅ SmolVLM vision model loaded successfully!");
};
