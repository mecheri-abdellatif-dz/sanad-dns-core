package com.sanad.dns;

import android.content.Context;
import android.util.Log;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Paths;

/**
 * SANAD-DNS Core Engine JNI Interface
 * 
 * This class provides the Java/Kotlin bridge to the native Rust engine.
 * All native methods are implemented in the sanad-android Rust crate.
 */
public class SanadCore {
    private static final String TAG = "SanadCore";
    
    // Native library name
    static {
        System.loadLibrary("sanad_android");
        System.loadLibrary("sanad_jni_bridge");
    }
    
    // Engine handle
    private long nativeHandle = 0;
    private boolean initialized = false;
    
    // Protocol constants
    public static final int PROTOCOL_UDP = 0;
    public static final int PROTOCOL_TCP = 1;
    public static final int PROTOCOL_DOH = 2;
    public static final int PROTOCOL_DOT = 3;
    public static final int PROTOCOL_DOQ = 4;
    
    // Filter actions
    public static final int ACTION_BLOCK = 0;
    public static final int ACTION_ALLOW = 1;
    public static final int ACTION_REDIRECT = 2;
    
    /**
     * Initialize the SANAD-DNS engine
     * 
     * @param context Android context
     * @param configPath Path to configuration file (YAML)
     * @return true if initialization successful
     */
    public synchronized boolean init(Context context, String configPath) {
        if (initialized) {
            Log.w(TAG, "Engine already initialized");
            return true;
        }
        
        try {
            // If config path is relative, copy from assets
            File configFile = new File(configPath);
            if (!configFile.isAbsolute()) {
                configFile = new File(context.getFilesDir(), configPath);
                if (!configFile.exists()) {
                    copyAssetConfig(context, configPath, configFile);
                }
                configPath = configFile.getAbsolutePath();
            }
            
            nativeHandle = initEngine(configPath);
            if (nativeHandle == 0) {
                Log.e(TAG, "Failed to initialize native engine");
                return false;
            }
            
            initialized = true;
            Log.i(TAG, "SANAD-DNS engine initialized successfully");
            return true;
            
        } catch (Exception e) {
            Log.e(TAG, "Initialization failed", e);
            return false;
        }
    }
    
    /**
     * Copy config from assets to internal storage
     */
    private void copyAssetConfig(Context context, String assetPath, File destFile) throws Exception {
        try (InputStream is = context.getAssets().open(assetPath);
             FileOutputStream fos = new FileOutputStream(destFile)) {
            byte[] buffer = new byte[8192];
            int len;
            while ((len = is.read(buffer)) > 0) {
                fos.write(buffer, 0, len);
            }
        }
    }
    
    /**
     * Shutdown the engine and release resources
     */
    public synchronized void shutdown() {
        if (!initialized || nativeHandle == 0) {
            return;
        }
        
        shutdownEngine(nativeHandle);
        nativeHandle = 0;
        initialized = false;
        Log.i(TAG, "SANAD-DNS engine shutdown");
    }
    
    /**
     * Process a DNS query
     * 
     * @param queryBytes Raw DNS query packet
     * @param clientIp Client IP address string
     * @param protocol Protocol type (PROTOCOL_UDP, PROTOCOL_TCP, etc.)
     * @return Raw DNS response packet, or empty array on error
     */
    public byte[] processQuery(byte[] queryBytes, String clientIp, int protocol) {
        if (!initialized || nativeHandle == 0) {
            Log.e(TAG, "Engine not initialized");
            return new byte[0];
        }
        
        return processQuery(nativeHandle, queryBytes, clientIp, protocol);
    }
    
    /**
     * Get engine statistics as JSON string
     */
    public String getStatsJson() {
        if (!initialized || nativeHandle == 0) {
            return "{}";
        }
        return getStats(nativeHandle);
    }
    
    /**
     * Get cache statistics as JSON string
     */
    public String getCacheStatsJson() {
        if (!initialized || nativeHandle == 0) {
            return "{}";
        }
        return getCacheStats(nativeHandle);
    }
    
    /**
     * Get filter statistics as JSON string
     */
    public String getFilterStatsJson() {
        if (!initialized || nativeHandle == 0) {
            return "{}";
        }
        return getFilterStats(nativeHandle);
    }
    
    /**
     * Reload configuration from file
     */
    public boolean reloadConfig(String configPath) {
        if (!initialized || nativeHandle == 0) {
            return false;
        }
        return reloadConfig(nativeHandle, configPath);
    }
    
    /**
     * Clear DNS cache
     */
    public boolean clearCache() {
        if (!initialized || nativeHandle == 0) {
            return false;
        }
        return clearCache(nativeHandle);
    }
    
    /**
     * Prefetch domains into cache
     */
    public boolean prefetchDomains(String[] domains) {
        if (!initialized || nativeHandle == 0) {
            return false;
        }
        return prefetchDomains(nativeHandle, domains);
    }
    
    /**
     * Query log search
     */
    public String queryLog(int limit, int offset, String clientIp, String domain) {
        if (!initialized || nativeHandle == 0) {
            return "[]";
        }
        return queryLog(nativeHandle, limit, offset, clientIp, domain);
    }
    
    /**
     * Get query log statistics
     */
    public String getQueryLogStatsJson() {
        if (!initialized || nativeHandle == 0) {
            return "{}";
        }
        return getQueryLogStats(nativeHandle);
    }
    
    /**
     * Export query log as CSV
     */
    public String exportQueryLogCsv(int limit, int offset) {
        if (!initialized || nativeHandle == 0) {
            return "";
        }
        return exportQueryLogCsv(nativeHandle, limit, offset);
    }
    
    /**
     * Add custom filter rule
     */
    public boolean addCustomRule(String pattern, String action, String comment) {
        if (!initialized || nativeHandle == 0) {
            return false;
        }
        return addCustomRule(nativeHandle, pattern, action, comment);
    }
    
    /**
     * Remove custom filter rule by index
     */
    public boolean removeCustomRule(int index) {
        if (!initialized || nativeHandle == 0) {
            return false;
        }
        return removeCustomRule(nativeHandle, index);
    }
    
    /**
     * Get custom rules list as JSON
     */
    public String getCustomRulesJson() {
        if (!initialized || nativeHandle == 0) {
            return "[]";
        }
        return getCustomRules(nativeHandle);
    }
    
    /**
     * Update filter list
     */
    public boolean updateFilterList(String listName) {
        if (!initialized || nativeHandle == 0) {
            return false;
        }
        return updateFilterList(nativeHandle, listName);
    }
    
    /**
     * Get filter lists as JSON
     */
    public String getFilterListsJson() {
        if (!initialized || nativeHandle == 0) {
            return "[]";
        }
        return getFilterLists(nativeHandle);
    }
    
    /**
     * Check if engine is initialized
     */
    public boolean isInitialized() {
        return initialized && nativeHandle != 0;
    }
    
    // Native method declarations
    private native long initEngine(String configPath);
    private native void shutdownEngine(long handle);
    private native byte[] processQuery(long handle, byte[] queryBytes, String clientIp, int protocol);
    private native String getStats(long handle);
    private native String getCacheStats(long handle);
    private native String getFilterStats(long handle);
    private native boolean reloadConfig(long handle, String configPath);
    private native boolean clearCache(long handle);
    private native boolean prefetchDomains(long handle, String[] domains);
    private native String queryLog(long handle, int limit, int offset, String clientIp, String domain);
    private native String getQueryLogStats(long handle);
    private native String exportQueryLogCsv(long handle, int limit, int offset);
    private native boolean addCustomRule(long handle, String pattern, String action, String comment);
    private native boolean removeCustomRule(long handle, int index);
    private native String getCustomRules(long handle);
    private native boolean updateFilterList(long handle, String listName);
    private native String getFilterLists(long handle);
}