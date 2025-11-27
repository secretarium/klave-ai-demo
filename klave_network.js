//Klave connection

import { openSCP, closeSCP, applyTransaction, applyQuery, applyQueryUntil } from "./scp-utils.js";

// Endpoint must be configured via environment variable - no defaults
const KLAVE_ENDPOINT = process.env.KLAVE_ENDPOINT;

if (!KLAVE_ENDPOINT) {
    throw new Error('KLAVE_ENDPOINT environment variable must be set. No default endpoint provided.');
}

export const KLAVE_DCAPP_WASM_MANAGER = 'wasm-manager';

export const KLAVE_CONNECTION_KEYPAIR = './config/connectionKeys/klave1.secretarium';
//key password provided below just for test purpose !!!!!!!!!!!!!!!!
export const KLAVE_CONNECTION_KEYPAIR_PWD = 'klave';
export const SOFTMETAL_CONNECTION_KEYPAIR_PWD = 'tutu@';


export const klaveOpenConnection = async (user) => {

    let connection_key_pair = KLAVE_CONNECTION_KEYPAIR;
    let connection_pwd = KLAVE_CONNECTION_KEYPAIR_PWD;
    switch(user) {
        case `klave1`:
        case ``: {
            break;
        };
        default: {
            connection_key_pair = './config/connectionKeys/' + user + ".secretarium";
            connection_pwd = SOFTMETAL_CONNECTION_KEYPAIR_PWD;
            break;
        }        
    }

    let connection = await openSCP(
        KLAVE_ENDPOINT, 
        connection_key_pair, 
        connection_pwd);
    return connection;
}

export const klaveCloseConnection = async () => {
    closeSCP();
}
  
export const klaveAddKredits = async (app_id, kredits) => {
    return klaveTransaction(
        KLAVE_DCAPP_WASM_MANAGER, 
        "add_kredit", 
        {
            "app_id":app_id,
            "kredit":kredits
        }
    );        
}

export const klaveAddKreditsForTransaction = async (app_id, kredits) => {
    return klaveTransaction(
        KLAVE_DCAPP_WASM_MANAGER, 
        "set_allowed_kredit_per_transaction", 
        {
            "app_id":app_id,
            "kredit":kredits
        }
    );        
}

export const klaveAddKreditsForQuery = async (app_id, kredits) => {
    return klaveTransaction(
        KLAVE_DCAPP_WASM_MANAGER, 
        "set_allowed_kredit_per_query", 
        {
            "app_id":app_id,
            "kredit":kredits
        }
    );        
}

export const klaveTransaction = async (dcapp,func,args) => {
    let request = {
        "dcapp":dcapp,
        "function":func,
        "args":args
    };
    let serviceInfoResult = await applyTransaction(request);
    return serviceInfoResult;
}

export const klaveQuery = async (dcapp,func,args) => {
    let request = {
        "dcapp":dcapp,
        "function":func,
        "args":args
    };
    let serviceInfoResult = await applyQuery(request);
    return serviceInfoResult;
}

export const klaveQueryUntil = async (dcapp,func,args,callback) => {
    let request = {
        "dcapp":dcapp,
        "function":func,
        "args":args
    };
    await applyQueryUntil(request, callback);
    return true; // Indicates that applyQueryUntil completed (callback returned true)
}

export const klaveGenerateKreditPk = async () => {
    let request = {
        "dcapp":KLAVE_DCAPP_WASM_MANAGER,
        "function":"generate_kredit_pk",
        "args":""
    };
    let serviceInfoResult = await applyTransaction(request);
    return serviceInfoResult;
}
