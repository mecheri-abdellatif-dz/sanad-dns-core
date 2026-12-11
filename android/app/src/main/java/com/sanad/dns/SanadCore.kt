package com.sanad.dns

import android.content.Context
import android.util.Log
import kotlin.jvm.JvmName
import java.io.File
import java.io.FileOutputStream
import java.io.InputStream

/**
 * SANAD-DNS JNI Core Wrapper
 * 
 * Kotlin wrapper for native JNI functions implemented in Rust (sanad-android crate).
 * All methods are backed by native implementations in the sanad_android library.
 */
class SanadCore {
    private val TAG = "SanadCore"
    
    companion object {
        // Load native library on class initialization
        init {
            try {
                System.loadLibrary("sanad_android")
                System.loadLibrary("sanad_jni_bridge")
                Log.i("SanadCore", "Native libraries loaded successfully")
            } catch (e: UnsatisfiedLinkError) {
                Log.e("SanadCore", "Failed to load native library: ${e.message}")
            }
        }
    }
    
    // Native method declarations (implemented in Rust)
    // NOTE: JNI function names must match Rust #[no_mangle] exports exactly
    
    /**
     * Initialize the SANAD-DNS engine from config file
     * @param configPath Absolute path to config file
     * @return Engine handle (native pointer) as Long, or 0 if failed
     */
    @JvmName("initEngine")
    external fun init(configPath: String): Long
    
    /**
     * Initialize the SANAD-DNS engine from config file
     * Handles copying config from assets if needed
     * @param context Android context for asset/file access
     * @param configPath Path to config file (relative to app files dir, assets, or absolute)
     * @return Engine handle as Long, or 0 if failed
     */
    fun init(context: Context, configPath: String): Long {
        // Resolve config path
        val resolvedPath = when {
            configPath.startsWith("/") -> configPath // Absolute path
            configPath.startsWith("assets/") -> {
                // Copy from assets to files dir
                val fileName = configPath.substringAfterLast("/")
                val destFile = File(context.filesDir, fileName)
                if (!destFile.exists()) {
                    context.assets.open(configPath).use { input ->
                        FileOutputStream(destFile).use { output ->
                            input.copyTo(output)
                        }
                    }
                }
                destFile.absolutePath
            }
            else -> {
                // Relative to files dir
                File(context.filesDir, configPath).absolutePath
            }
        }
        
        Log.i(TAG, "Initializing SANAD-DNS with config: $resolvedPath")
        init(resolvedPath)
    }
    
    /**
     * Shutdown the DNS engine and cleanup resources
     * @param handle Engine handle returned by init()
     */
    @JvmName("shutdownEngine")
    external fun shutdown(handle: Long)
    
    /**
     * Process a DNS query
     * @param handle Engine handle returned by init()
     * @param queryBytes Raw DNS query bytes
     * @param clientIp Client IP address
     * @param protocol Protocol: 0=UDP, 1=TCP, 2=DoH, 3=DoT, 4=DoQ
     * @return Raw DNS response bytes
     */
    @JvmName("processQuery")
    external fun processQuery(handle: Long, queryBytes: ByteArray, clientIp: String, protocol: Int): ByteArray
    
    /**
     * Get engine statistics as JSON string
     * @param handle Engine handle returned by init()
     */
    @JvmName("getStats")
    external fun getStatsJson(handle: Long): String
    
    /**
     * Get cache statistics as JSON string
     * @param handle Engine handle returned by init()
     */
    @JvmName("getCacheStats")
    external fun getCacheStatsJson(handle: Long): String
    
    /**
     * Get filter statistics as JSON string
     * @param handle Engine handle returned by init()
     */
    @JvmName("getFilterStats")
    external fun getFilterStatsJson(handle: Long): String
    
    /**
     * Reload configuration from file
     * @param handle Engine handle returned by init()
     * @param configPath Path to config file
     * @return true if reload succeeded
     */
    @JvmName("reloadConfig")
    external fun reloadConfig(handle: Long, configPath: String): Boolean
    
    /**
     * Clear DNS cache
     * @param handle Engine handle returned by init()
     * @return true if cleared
     */
    @JvmName("clearCache")
    external fun clearCache(handle: Long): Boolean
    
    /**
     * Prefetch domains into cache
     * @param handle Engine handle returned by init()
     * @param domains Array of domain names
     * @return true if prefetch initiated
     */
    @JvmName("prefetchDomains")
    external fun prefetchDomains(handle: Long, domains: Array<String>): Boolean
    
    /**
     * Query log search
     * @param handle Engine handle returned by init()
     * @param limit Maximum entries to return
     * @param offset Pagination offset
     * @param clientIp Optional client IP filter
     * @param domain Optional domain filter
     * @return JSON array of query log entries
     */
    @JvmName("queryLog")
    external fun queryLog(handle: Long, limit: Int, offset: Int, clientIp: String, domain: String): String
    
    /**
     * Get query log statistics as JSON string
     * @param handle Engine handle returned by init()
     */
    @JvmName("getQueryLogStats")
    external fun getQueryLogStatsJson(handle: Long): String
    
    /**
     * Export query log as CSV
     * @param handle Engine handle returned by init()
     * @param limit Maximum entries to export
     * @param offset Pagination offset
     * @return CSV string
     */
    @JvmName("exportQueryLogCsv")
    external fun exportQueryLogCsv(handle: Long, limit: Int, offset: Int): String
    
    /**
     * Add custom filter rule
     * @param handle Engine handle returned by init()
     * @param pattern Domain pattern
     * @param action Action: "block", "allow", "redirect"
     * @param comment Optional comment
     * @return true if added
     */
    @JvmName("addCustomRule")
    external fun addCustomRule(handle: Long, pattern: String, action: String, comment: String): Boolean
    
    /**
     * Remove custom filter rule by index
     * @param handle Engine handle returned by init()
     * @param index Rule index
     * @return true if removed
     */
    @JvmName("removeCustomRule")
    external fun removeCustomRule(handle: Long, index: Int): Boolean
    
    /**
     * Get custom rules as JSON array
     * @param handle Engine handle returned by init()
     */
    @JvmName("getCustomRules")
    external fun getCustomRulesJson(handle: Long): String
    
    /**
     * Update filter list from source
     * @param handle Engine handle returned by init()
     * @param listName Filter list name
     * @return true if update initiated
     */
    @JvmName("updateFilterList")
    external fun updateFilterList(handle: Long, listName: String): Boolean
    
    /**
     * Get filter lists as JSON array
     * @param handle Engine handle returned by init()
     */
    @JvmName("getFilterLists")
    external fun getFilterListsJson(handle: Long): String
    
    // === Diagnostic Methods ===
    
    /**
     * Get diagnostic system status
     * @param handle Engine handle returned by init()
     * @return JSON string with SystemStatus
     */
    @JvmName("getDiagnosticsStatus")
    external fun getDiagnosticsStatus(handle: Long): String
    
    /**
     * Run a full diagnostic scan
     * @param handle Engine handle returned by init()
     * @return JSON string with diagnostic run result
     */
    @JvmName("runDiagnostics")
    external fun runDiagnostics(handle: Long): String
    
    /**
     * List diagnostic findings
     * @param handle Engine handle returned by init()
     * @return JSON array of findings
     */
    @JvmName("listDiagnosticsFindings")
    external fun listDiagnosticsFindings(handle: Long): String
    
    /**
     * Get diagnostic hotspots
     * @param handle Engine handle returned by init()
     * @return JSON array of hotspot findings
     */
    @JvmName("getDiagnosticsHotspots")
    external fun getDiagnosticsHotspots(handle: Long): String
}