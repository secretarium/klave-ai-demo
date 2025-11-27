/**
 * Common Deployment and File Management
 * 
 * Shared functions for:
 * - App deployment
 * - Kredit management  
 * - File operations (download, remove)
 */

import { 
  klaveGenerateKreditPk, 
  klaveAddKredits, 
  klaveOpenConnection, 
  klaveCloseConnection, 
  klaveTransaction, 
  klaveQuery,
  klaveAddKreditsForTransaction,
  klaveAddKreditsForQuery,
  KLAVE_DCAPP_WASM_MANAGER,
  app_id,
  fqdn,
  WASM_TEST_APP
} from '../config.js';
import fs from 'fs';

// ========================
// CORE DEPLOYMENT FUNCTIONS  
// ========================

export const klaveDeployApp = async (app_id, fqdn, wasm_file, deploy) => {
  if (deploy) {
    // Deploy the app
    let wasm_bytes_b64 = (fs.readFileSync(wasm_file)).toString();
    let result = await klaveTransaction(
      KLAVE_DCAPP_WASM_MANAGER, 
      "deploy_instance", 
      {
        "app_id": app_id,
        "fqdn": fqdn,
        "wasm_bytes_b64": wasm_bytes_b64
      }
    );
    console.log("App deployed: ", result);
  }
  
  // Add some kredits to the app
  let kredits = 1000000000000;
  await klaveAddKredits(app_id, kredits);
  console.log("Kredits added");

  await klaveAddKreditsForTransaction(app_id, kredits);
  console.log("Transaction Kredits added");
  await klaveAddKreditsForQuery(app_id, kredits);
  console.log("Query Kredits added");
};

export const klaveListDeployedApps = async (app_id) => {
  // List apps
  let result = await klaveQuery(
    KLAVE_DCAPP_WASM_MANAGER, 
    "list_instances", 
    {
      "app_id": app_id
    }
  );
  return result;
};

export const klaveCheckFqdnExists = async (app_id, fqdn) => {
  try {
    const deployedApps = await klaveListDeployedApps(app_id);
    
    // Parse the result if it's a string
    let appsList = deployedApps;
    if (typeof deployedApps === 'string') {
      try {
        appsList = JSON.parse(deployedApps);
      } catch (e) {
        console.warn('⚠️  Could not parse deployed apps list:', deployedApps);
        return false;
      }
    }
    
    // Handle the new API format with instances property
    if (appsList && appsList.instances && Array.isArray(appsList.instances)) {
      const found = appsList.instances.some(app => 
        app.fqdn === fqdn || 
        app.name === fqdn || 
        app.instance_name === fqdn ||
        (typeof app === 'string' && app === fqdn)
      );
      
      if (found) {
        console.log(`✅ FQDN '${fqdn}' found in deployed apps`);
        return true;
      } else {
        console.log(`❌ FQDN '${fqdn}' not found in deployed apps`);
        console.log(`📋 Available apps:`, appsList.instances);
        return false;
      }
    }
    
    // Handle legacy array format 
    if (Array.isArray(appsList)) {
      const found = appsList.some(app => 
        app.fqdn === fqdn || 
        app.name === fqdn || 
        app.instance_name === fqdn ||
        (typeof app === 'string' && app === fqdn)
      );
      
      if (found) {
        console.log(`✅ FQDN '${fqdn}' found in deployed apps`);
        return true;
      } else {
        console.log(`❌ FQDN '${fqdn}' not found in deployed apps`);
        console.log(`📋 Available apps:`, appsList);
        return false;
      }
    }
    
    console.warn('⚠️  Unexpected apps list format:', appsList);
    return false;
    
  } catch (error) {
    console.error('❌ Error checking FQDN existence:', error);
    return false;
  }
};

// ========================
// DEPLOYMENT OPERATIONS
// ========================

export const generateKreditPk = async () => {
  let user_connected = await klaveOpenConnection(`klave1`);
  console.log("user_connected: ", user_connected);
  if (user_connected) {
    await klaveGenerateKreditPk();
  }
  klaveCloseConnection();
};

export const deployApp = async (deploy = false) => {
  let user_connected = await klaveOpenConnection(`klave1`);
  console.log("user_connected: ", user_connected);
  if (user_connected) {
    await klaveDeployApp(app_id, fqdn, WASM_TEST_APP, deploy);
    
    // Verify deployment was successful
    if (deploy) {
      console.log("\n🔍 Verifying deployment...");
      const isDeployed = await klaveCheckFqdnExists(app_id, fqdn);
      if (isDeployed) {
        console.log(`✅ Deployment verified: FQDN '${fqdn}' is available`);
      } else {
        console.warn(`⚠️  Warning: FQDN '${fqdn}' not found after deployment`);
      }
    }
  }
  klaveCloseConnection();
};

export const addKredits = async (user, amount = 1000000) => {
  let user_connected = await klaveOpenConnection(`klave1`);
  console.log("user_connected: ", user_connected);
  if (user_connected) {
    await klaveAddKredits(user, amount);
  }
  klaveCloseConnection();
};

// ========================
// FILE OPERATIONS
// ========================

const SECRET_LLAMA_SERVICE_NAME = "secret_llama_app";

export const removeFile = async (user, local_path) => {
  let user_connected = await klaveOpenConnection(user);
  console.log("user_connected: ", user_connected);
  if (user_connected) {
    let args = { 
      "local_path": local_path
    };
    let result = await klaveTransaction(SECRET_LLAMA_SERVICE_NAME, "remove_file", args);
    console.log(result);
    klaveCloseConnection();
    return result;
  }
  klaveCloseConnection();
  return null;
};

export const downloadModel = async (user, url, local_path) => {
  let user_connected = await klaveOpenConnection(user);
  console.log("user_connected: ", user_connected);
  if (user_connected) {
    let args = {
      "url": url,
      "local_path": local_path,
    };
    let result = await klaveTransaction(SECRET_LLAMA_SERVICE_NAME, "download_file", args);
    console.log(result);
    
    // Poll for download completion
    do {
      let args = {
        "local_path": local_path
      };
      result = await klaveQuery(SECRET_LLAMA_SERVICE_NAME, "download_status", args);
      console.log(result);
      await new Promise(resolve => setTimeout(resolve, 5000)); // Wait 5 seconds
    } while (result && result.includes("downloading"));
    
    klaveCloseConnection();
    return result;
  }
  klaveCloseConnection();
  return null;
};

// ========================
// VALIDATION HELPERS
// ========================

export const checkFqdnAvailability = async (targetFqdn = null) => {
  const checkFqdn = targetFqdn || fqdn;
  console.log(`🔍 Checking if FQDN '${checkFqdn}' is deployed...`);
  
  let user_connected = await klaveOpenConnection(`klave1`);
  if (user_connected) {
    const isAvailable = await klaveCheckFqdnExists(app_id, checkFqdn);
    klaveCloseConnection();
    
    if (!isAvailable) {
      console.log(`❌ FQDN '${checkFqdn}' is not available. Please deploy the app first.`);
      return false;
    }
    
    console.log(`✅ FQDN '${checkFqdn}' is ready for use`);
    return true;
  }
  
  klaveCloseConnection();
  console.error(`❌ Could not connect to check FQDN availability`);
  return false;
};

// ========================
// INITIALIZATION HELPERS
// ========================

export const initializeNode = async () => {
  console.log("🔧 Initializing node...");
  await generateKreditPk();
  await deployApp(true);
  console.log("✅ Node initialization completed!");
};

export const initializeDebugNode = async (actualDeploy = false) => {
  console.log("🔍 Initializing debug node...");
  if (actualDeploy) {
    await generateKreditPk();
    await deployApp(true);
    console.log("✅ Debug node initialization with deployment completed!");
  } else {
    console.log("ℹ️ Debug mode - skipping actual deployment");
  }
};
