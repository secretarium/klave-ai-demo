/**
 * Platform SDK - Connection Management
 * 
 * Provides connection wrapper for all platform SDK calls.
 * Ensures proper connection open/close for every operation.
 */

import { klaveOpenConnection, klaveCloseConnection } from '../../../klave_network.js';

/**
 * Wraps any SDK operation with proper connection management
 * @param {string} user - User identifier for connection
 * @param {Function} callback - Async function to execute within the connection
 * @returns {Promise<any>} Result of the callback function
 */
export const withConnection = async (user, callback) => {
    let connection = null;
    try {
        connection = await klaveOpenConnection(user);
        if (!connection) {
            throw new Error(`Failed to open connection for user: ${user}`);
        }
        console.log(`🔗 Connection opened for user: ${user}`);
        
        return await callback();
        
    } catch (error) {
        console.error(`❌ Error in connection for user ${user}:`, error.message);
        throw error;
    } finally {
        if (connection) {
            await klaveCloseConnection();
            console.log(`🔒 Connection closed for user: ${user}`);
        }
    }
};

/**
 * Manages a persistent connection for inference sessions
 * Opens connection once and keeps it open for multiple operations
 * Caller is responsible for manually closing the connection
 * @param {string} user - User identifier for connection
 * @returns {Promise<{connection: any, close: Function}>} Connection object with close function
 */
export const openPersistentConnection = async (user) => {
    const connection = await klaveOpenConnection(user);
    if (!connection) {
        throw new Error(`Failed to open persistent connection for user: ${user}`);
    }
    console.log(`🔗 Persistent connection opened for user: ${user}`);
    
    return {
        connection,
        close: async () => {
            await klaveCloseConnection();
            console.log(`🔒 Persistent connection closed for user: ${user}`);
        }
    };
};

/**
 * Helper for operations that need connection status
 * @param {string} user - User identifier
 * @returns {Promise<boolean>} Connection status
 */
export const testConnection = async (user) => {
    try {
        const connection = await klaveOpenConnection(user);
        if (connection) {
            await klaveCloseConnection();
            return true;
        }
        return false;
    } catch (error) {
        console.error(`Connection test failed for ${user}:`, error.message);
        return false;
    }
};
