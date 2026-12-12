package com.sanad.dns

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * SANAD-DNS Core - Kotlin wrapper around the Rust JNI native library.
 * All methods delegate to the Rust implementation via JNI.
 */
class SanadCore {
    
    private var nativeHandle: Long = 0
    
    companion object {
        // Load the native library
        init {
            System.loadLibrary("sanad_android")
        }
        
        // Native method declarations matching the Rust JNI exports
        @Suppress("UNUSED_PARAMETER")
        private external fun initEngine(configPath: String): Long
        
        @Suppress("UNUSED_PARAMETER")
        private external fun shutdownEngine(handle: Long)
        
        @Suppress("UNUSED_PARAMETER")
        private external fun processQuery(handle: Long, queryBytes: ByteArray, clientIp: String, protocol: Int): ByteArray
        
        @Suppress("UNUSED_PARAMETER")
        private external fun getStats(handle: Long): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun getCacheStats(handle: Long): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun getFilterStats(handle: Long): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun reloadConfig(handle: Long, configPath: String): Boolean
        
        @Suppress("UNUSED_PARAMETER")
        private external fun clearCache(handle: Long): Boolean
        
        @Suppress("UNUSED_PARAMETER")
        private external fun prefetchDomains(handle: Long, domains: Array<String>): Boolean
        
        @Suppress("UNUSED_PARAMETER")
        private external fun queryLog(handle: Long, limit: Int, offset: Int, clientIp: String, domain: String): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun getQueryLogStats(handle: Long): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun exportQueryLogCsv(handle: Long, limit: Int, offset: Int): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun addCustomRule(handle: Long, pattern: String, action: String, comment: String): Boolean
        
        @Suppress("UNUSED_PARAMETER")
        private external fun removeCustomRule(handle: Long, index: Int): Boolean
        
        @Suppress("UNUSED_PARAMETER")
        private external fun getCustomRules(handle: Long): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun updateFilterList(handle: Long, listName: String): Boolean
        
        @Suppress("UNUSED_PARAMETER")
        private external fun getFilterLists(handle: Long): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun getDiagnosticsStatus(handle: Long): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun runDiagnostics(handle: Long): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun listDiagnosticsFindings(handle: Long): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun getDiagnosticsHotspots(handle: Long): String
        
        @Suppress("UNUSED_PARAMETER")
        private external fun startMcpServer(handle: Long, socketPath: String): Boolean
        
        @Suppress("UNUSED_PARAMETER")
        private external fun stopMcpServer(handle: Long): Boolean
        
        @Suppress("UNUSED_PARAMETER")
        private external fun isMcpServerRunning(handle: Long): Boolean
    }
    
    /**
     * Initialize the DNS engine with a configuration file.
     * @param context Android context
     * @param configPath Path to the YAML configuration file
     * @return true if initialization succeeded
     */
    fun init(context: android.content.Context, configPath: String): Boolean {
        if (nativeHandle != 0L) {
            shutdownEngine(nativeHandle)
        }
        nativeHandle = initEngine(configPath)
        return nativeHandle != 0L
    }
    
    /**
     * Shutdown the DNS engine.
     */
    fun shutdown() {
        if (nativeHandle != 0L) {
            shutdownEngine(nativeHandle)
            nativeHandle = 0L
        }
    }
    
    /**
     * Process a DNS query.
     */
    suspend fun processQuery(queryBytes: ByteArray, clientIp: String, protocol: Int): ByteArray? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            try {
                processQuery(nativeHandle, queryBytes, clientIp, protocol)
            } catch (e: Exception) {
                null
            }
        }
    }
    
    /**
     * Get engine statistics as JSON.
     */
    suspend fun getStatsJson(): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            getStats(nativeHandle)
        }
    }
    
    /**
     * Get cache statistics as JSON.
     */
    suspend fun getCacheStatsJson(): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            getCacheStats(nativeHandle)
        }
    }
    
    /**
     * Get filter statistics as JSON.
     */
    suspend fun getFilterStatsJson(): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            getFilterStats(nativeHandle)
        }
    }
    
    /**
     * Reload configuration.
     */
    suspend fun reloadConfig(configPath: String): Boolean {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            nativeHandle != 0L && reloadConfig(nativeHandle, configPath)
        }
    }
    
    /**
     * Clear DNS cache.
     */
    suspend fun clearCache(): Boolean {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            nativeHandle != 0L && clearCache(nativeHandle)
        }
    }
    
    /**
     * Prefetch domains.
     */
    suspend fun prefetchDomains(domains: Array<String>): Boolean {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            nativeHandle != 0L && prefetchDomains(nativeHandle, domains)
        }
    }
    
    /**
     * Get query log as JSON.
     */
    suspend fun queryLog(limit: Int, offset: Int, clientIp: String, domain: String): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            queryLog(nativeHandle, limit, offset, clientIp, domain)
        }
    }
    
    /**
     * Get query log statistics as JSON.
     */
    suspend fun getQueryLogStatsJson(): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            getQueryLogStats(nativeHandle)
        }
    }
    
    /**
     * Export query log as CSV.
     */
    suspend fun exportQueryLogCsv(limit: Int, offset: Int): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            exportQueryLogCsv(nativeHandle, limit, offset)
        }
    }
    
    /**
     * Add custom filter rule.
     */
    suspend fun addCustomRule(pattern: String, action: String, comment: String): Boolean {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            nativeHandle != 0L && addCustomRule(nativeHandle, pattern, action, comment)
        }
    }
    
    /**
     * Remove custom filter rule by index.
     */
    suspend fun removeCustomRule(index: Int): Boolean {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            nativeHandle != 0L && removeCustomRule(nativeHandle, index)
        }
    }
    
    /**
     * Get custom rules as JSON.
     */
    suspend fun getCustomRulesJson(): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            getCustomRules(nativeHandle)
        }
    }
    
    /**
     * Update filter list.
     */
    suspend fun updateFilterList(listName: String): Boolean {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            nativeHandle != 0L && updateFilterList(nativeHandle, listName)
        }
    }
    
    /**
     * Get filter lists as JSON.
     */
    suspend fun getFilterListsJson(): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            getFilterLists(nativeHandle)
        }
    }
    
    /**
     * Get diagnostics status.
     */
    suspend fun getDiagnosticsStatusJson(): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            getDiagnosticsStatus(nativeHandle)
        }
    }
    
    /**
     * Run diagnostics.
     */
    suspend fun runDiagnosticsJson(): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            runDiagnostics(nativeHandle)
        }
    }
    
    /**
     * List diagnostics findings.
     */
    suspend fun listDiagnosticsFindingsJson(): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            listDiagnosticsFindings(nativeHandle)
        }
    }
    
    /**
     * Get diagnostics hotspots.
     */
    suspend fun getDiagnosticsHotspotsJson(): String? {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            if (nativeHandle == 0L) return@withContext null
            getDiagnosticsHotspots(nativeHandle)
        }
    }
    
    /**
     * Start MCP server.
     */
    suspend fun startMcpServer(socketPath: String): Boolean {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            nativeHandle != 0L && startMcpServer(nativeHandle, socketPath)
        }
    }
    
    /**
     * Stop MCP server.
     */
    suspend fun stopMcpServer(): Boolean {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            nativeHandle != 0L && stopMcpServer(nativeHandle)
        }
    }
    
    /**
     * Check if MCP server is running.
     */
    suspend fun isMcpServerRunning(): Boolean {
        return withContext(kotlinx.coroutines.Dispatchers.IO) {
            nativeHandle != 0L && isMcpServerRunning(nativeHandle)
        }
    }
}
