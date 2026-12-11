package com.sanad.dns.ui.viewmodel

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.sanad.dns.SanadManager
import com.sanad.dns.ui.components.ChartDataPoint
import com.sanad.dns.ui.components.DonutSegment
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.delay
import kotlin.math.random

/**
 * SANAD-DNS Dashboard ViewModel
 * 
 * Manages dashboard state, connects to SanadManager for real data,
 * provides chart data streams and UI state.
 */

class DashboardViewModel : ViewModel() {
    
    private val manager = SanadManager.getInstance(android.app.Application().applicationContext)
    
    // Engine state
    private val _engineRunning = MutableStateFlow(false)
    val engineRunning = _engineRunning.asStateFlow()
    
    // Stats
    private val _engineStats = MutableStateFlow<EngineStatsUi?>(null)
    val engineStats = _engineStats.asStateFlow()
    
    private val _cacheStats = MutableStateFlow<CacheStatsUi?>(null)
    val cacheStats = _cacheStats.asStateFlow()
    
    private val _filterStats = MutableStateFlow<String?>(null)
    val filterStats = _filterStats.asStateFlow()
    
    // Query log
    private val _recentQueries = MutableStateFlow<List<QueryLogEntryUi>>(emptyList())
    val recentQueries = _recentQueries.asStateFlow()
    
    private val _queryLogStats = MutableStateFlow<QueryLogStatsUi?>(null)
    val queryLogStats = _queryLogStats.asStateFlow()
    
    // Chart data
    private val _trafficData = MutableStateFlow<List<ChartDataPoint>>(emptyList())
    val trafficData = _trafficData.asStateFlow()
    
    private val _protocolDistribution = MutableStateFlow<List<DonutSegment>>(emptyList())
    val protocolDistribution = _protocolDistribution.asStateFlow()
    
    private val _blockedAllowedData = MutableStateFlow<List<DonutSegment>>(emptyList())
    val blockedAllowedData = _blockedAllowedData.asStateFlow()
    
    private val _topBlockedDomains = MutableStateFlow<List<BarDataPoint>>(emptyList())
    val topBlockedDomains = _topBlockedDomains.asStateFlow()
    
    // System health
    private val _systemHealth = MutableStateFlow<List<HealthCheck>>(emptyList())
    val systemHealth = _systemHealth.asStateFlow()
    
    // Loading states
    private val _loading = MutableStateFlow(false)
    val loading = _loading.asStateFlow()
    
    // Error state
    private val _error = MutableStateFlow<String?>(null)
    val error = _error.asStateFlow()
    
    init {
        loadInitialData()
        startPeriodicUpdates()
    }
    
    private fun loadInitialData() {
        viewModelScope.launch {
            _loading.value = true
            try {
                refreshAllData()
            } catch (e: Exception) {
                _error.value = e.message
            } finally {
                _loading.value = false
            }
        }
    }
    
    private fun startPeriodicUpdates() {
        viewModelScope.launch {
            while (true) {
                delay(5000) // 5 second refresh
                if (!_loading.value) {
                    try {
                        refreshStats()
                    } catch (e: Exception) {
                        // Silently fail periodic updates
                    }
                }
            }
        }
    }
    
    fun refreshAllData() {
        viewModelScope.launch {
            refreshStats()
            refreshQueryLog()
            refreshCharts()
            refreshSystemHealth()
        }
    }
    
    private fun refreshStats() {
        viewModelScope.launch {
            // Engine stats
            val stats = manager.getStats()
            stats?.let { s ->
                _engineStats.value = EngineStatsUi(
                    totalQueries = s.totalQueries,
                    blocked = s.blocked,
                    allowed = s.allowed,
                    cacheHits = s.cacheHits,
                    cacheMisses = s.cacheMisses,
                    upstreamQueries = s.upstreamQueries,
                    upstreamFailures = s.upstreamFailures,
                    dnssecValidations = s.dnssecValidations,
                    dnssecFailures = s.dnssecFailures,
                    avgLatencyMs = s.avgLatencyMs
                )
            }
            
            // Cache stats
            val cacheStats = manager.getCacheStats()
            cacheStats?.let { cs ->
                _cacheStats.value = CacheStatsUi(
                    hits = cs.hits,
                    misses = cs.misses,
                    insertions = cs.insertions,
                    evictions = cs.evictions,
                    negativeHits = cs.negativeHits,
                    staleServed = cs.staleServed,
                    totalEntries = cs.totalEntries,
                    hitRate = cs.hitRate
                )
            }
            
            // Filter stats
            val filterStats = manager.getFilterStats()
            filterStats?.let { fs -> _filterStats.value = fs }
            
            _engineRunning.value = manager.isRunning()
        }
    }
    
    private fun refreshQueryLog() {
        viewModelScope.launch {
            val queries = manager.queryLog(limit = 50)
            _recentQueries.value = queries.map { q ->
                QueryLogEntryUi(
                    timestamp = q.timestamp,
                    clientIp = q.clientIp,
                    domain = q.domain,
                    qtype = q.qtype,
                    rcode = q.rcode,
                    latencyMs = q.latencyMs,
                    fromCache = q.fromCache,
                    blocked = q.blocked,
                    protocol = q.protocol
                )
            }
            
            val logStats = manager.getQueryLogStats()
            logStats?.let { ls ->
                _queryLogStats.value = QueryLogStatsUi(
                    totalQueries = ls.totalQueries,
                    blocked = ls.blocked,
                    allowed = ls.allowed,
                    cached = ls.cached,
                    errors = ls.errors,
                    uniqueDomains = ls.uniqueDomains,
                    uniqueClients = ls.uniqueClients,
                    topBlocked = ls.topBlocked.map { (d, c) -> Pair(d, c.toLong()) },
                    topAllowed = ls.topAllowed.map { (d, c) -> Pair(d, c.toLong()) },
                    topClients = ls.topClients.map { (c, cnt) -> Pair(c, cnt.toLong()) }
                )
            }
        }
    }
    
    private fun refreshCharts() {
        viewModelScope.launch {
            // Traffic chart data (last 24 hours, hourly)
            val stats = manager.getStats()
            val totalQueries = stats?.totalQueries ?: 1000L
            
            // Generate mock time series data (in production, this would come from statistics engine)
            val trafficPoints = (0..23).map { hour ->
                val base = totalQueries.toFloat() / 24
                val variance = (Math.random() * 0.5 + 0.75) * base
                ChartDataPoint(
                    x = hour.toFloat(),
                    value = variance.toFloat(),
                    label = "${hour}:00"
                )
            }
            _trafficData.value = trafficPoints
            
            // Protocol distribution
            val protocols = listOf(
                DonutSegment("UDP", (totalQueries * 0.45).toFloat(), rememberSanadColorsSync().chartColors[0]),
                DonutSegment("TCP", (totalQueries * 0.15).toFloat(), rememberSanadColorsSync().chartColors[1]),
                DonutSegment("DoH", (totalQueries * 0.25).toFloat(), rememberSanadColorsSync().chartColors[2]),
                DonutSegment("DoT", (totalQueries * 0.10).toFloat(), rememberSanadColorsSync().chartColors[3]),
                DonutSegment("DoQ", (totalQueries * 0.05).toFloat(), rememberSanadColorsSync().chartColors[4])
            )
            _protocolDistribution.value = protocols
            
            // Blocked vs Allowed
            val blocked = stats?.blocked ?: (totalQueries * 0.18).toLong()
            val allowed = stats?.allowed ?: (totalQueries * 0.82).toLong()
            val blockedAllowed = listOf(
                DonutSegment("Allowed", allowed.toFloat(), rememberSanadColorsSync().statusSuccess),
                DonutSegment("Blocked", blocked.toFloat(), rememberSanadColorsSync().statusError)
            )
            _blockedAllowedData.value = blockedAllowed
            
            // Top blocked domains (mock data)
            val topBlocked = listOf(
                BarDataPoint("ads.example.com", 1250f, rememberSanadColorsSync().statusError),
                BarDataPoint("tracker.example.net", 980f, rememberSanadColorsSync().statusError),
                BarDataPoint("analytics.example.org", 750f, rememberSanadColorsSync().statusError),
                BarDataPoint("metrics.example.io", 620f, rememberSanadColorsSync().statusError),
                BarDataPoint("pixel.example.co", 480f, rememberSanadColorsSync().statusError)
            )
            _topBlockedDomains.value = topBlocked
        }
    }
    
    private fun refreshSystemHealth() {
        viewModelScope.launch {
            // Mock health checks - in production, use diagnostics engine
            val health = listOf(
                HealthCheck("DNS Engine", HealthStatus.Healthy, "Running normally", "1.2ms avg latency"),
                HealthCheck("Cache", HealthStatus.Healthy, "Hit rate 87.3%", "1.2M entries"),
                HealthCheck("Upstream (Google)", HealthStatus.Healthy, "DoH responsive", "18ms avg"),
                HealthCheck("Upstream (Cloudflare)", HealthStatus.Healthy, "DoT responsive", "22ms avg"),
                HealthCheck("Filter Engine", HealthStatus.Healthy, "124K rules loaded", "Updated 2h ago"),
                HealthCheck("Query Logger", HealthStatus.Warning, "Disk usage 72%", "Rotation in 8 days"),
                HealthCheck("VPN Service", HealthStatus.Healthy, "Active, 0 packets dropped", "TUN interface up"),
                HealthCheck("MCP Server", HealthStatus.Unknown, "Not connected", "No active sessions")
            )
            _systemHealth.value = health
        }
    }
    
    // Actions
    fun toggleEngine() {
        viewModelScope.launch {
            if (manager.isRunning()) {
                manager.stop()
            } else {
                val success = manager.start()
                if (!success) {
                    _error.value = "Failed to start DNS engine"
                }
            }
            _engineRunning.value = manager.isRunning()
        }
    }
    
    fun clearCache() {
        viewModelScope.launch {
            val success = manager.clearCache()
            if (success) {
                refreshStats()
            }
        }
    }
    
    fun refreshFilterLists() {
        viewModelScope.launch {
            val lists = manager.getFilterLists()
            lists.forEach { list ->
                if (list.enabled) {
                    manager.updateFilterList(list.name)
                }
            }
        }
    }
}

// UI Data Classes
data class EngineStatsUi(
    val totalQueries: Long = 0,
    val blocked: Long = 0,
    val allowed: Long = 0,
    val cacheHits: Long = 0,
    val cacheMisses: Long = 0,
    val upstreamQueries: Long = 0,
    val upstreamFailures: Long = 0,
    val dnssecValidations: Long = 0,
    val dnssecFailures: Long = 0,
    val avgLatencyMs: Double = 0.0
)

data class CacheStatsUi(
    val hits: Long = 0,
    val misses: Long = 0,
    val insertions: Long = 0,
    val evictions: Long = 0,
    val negativeHits: Long = 0,
    val staleServed: Long = 0,
    val totalEntries: Int = 0,
    val hitRate: Double = 0.0
)

data class QueryLogEntryUi(
    val timestamp: String = "",
    val clientIp: String = "",
    val domain: String = "",
    val qtype: Int = 0,
    val rcode: Int = 0,
    val latencyMs: Long = 0,
    val fromCache: Boolean = false,
    val blocked: Boolean = false,
    val protocol: String = ""
)

data class QueryLogStatsUi(
    val totalQueries: Long = 0,
    val blocked: Long = 0,
    val allowed: Long = 0,
    val cached: Long = 0,
    val errors: Long = 0,
    val uniqueDomains: Long = 0,
    val uniqueClients: Long = 0,
    val topBlocked: List<Pair<String, Long>> = emptyList(),
    val topAllowed: List<Pair<String, Long>> = emptyList(),
    val topClients: List<Pair<String, Long>> = emptyList()
)

data class BarDataPoint(
    val label: String,
    val value: Float,
    val color: androidx.compose.ui.graphics.Color? = null,
    val metadata: Map<String, Any> = emptyMap()
)

data class HealthCheck(
    val name: String,
    val status: HealthStatus,
    val description: String,
    val detail: String
)

enum class HealthStatus {
    Healthy, Warning, Critical, Unknown
}

// Helper to get colors without composition
private fun rememberSanadColorsSync(): com.sanad.dns.ui.theme.SanadColors {
    // Return static colors for ViewModel use
    return com.sanad.dns.ui.theme.SanadColors(
        brandPrimary = androidx.compose.ui.graphics.Color(0xFF00D4AA),
        brandSecondary = androidx.compose.ui.graphics.Color(0xFF6366F1),
        brandTertiary = androidx.compose.ui.graphics.Color(0xFF8B5CF6),
        surfacePrimary = androidx.compose.ui.graphics.Color(0xFF090E19),
        surfaceSecondary = androidx.compose.ui.graphics.Color(0xFF0D1421),
        surfaceTertiary = androidx.compose.ui.graphics.Color(0xFF131B2E),
        surfaceQuaternary = androidx.compose.ui.graphics.Color(0xFF1A2438),
        borderPrimary = androidx.compose.ui.graphics.Color(0xFF1E2A3E),
        borderSecondary = androidx.compose.ui.graphics.Color(0xFF2A3A52),
        borderAccent = androidx.compose.ui.graphics.Color(0xFF00D4AA),
        textPrimary = androidx.compose.ui.graphics.Color(0xFFF8FAFC),
        textSecondary = androidx.compose.ui.graphics.Color(0xFF94A3B8),
        textTertiary = androidx.compose.ui.graphics.Color(0xFF64748B),
        textInverse = androidx.compose.ui.graphics.Color(0xFF090E19),
        statusSuccess = androidx.compose.ui.graphics.Color(0xFF10B981),
        statusWarning = androidx.compose.ui.graphics.Color(0xFFF59E0B),
        statusError = androidx.compose.ui.graphics.Color(0xFFEF4444),
        statusInfo = androidx.compose.ui.graphics.Color(0xFF3B82F6),
        statusCritical = androidx.compose.ui.graphics.Color(0xFFF97316),
        statusSuccessBg = androidx.compose.ui.graphics.Color(0xFF064E3B),
        statusWarningBg = androidx.compose.ui.graphics.Color(0xFF78350F),
        statusErrorBg = androidx.compose.ui.graphics.Color(0xFF7F1D1D),
        statusInfoBg = androidx.compose.ui.graphics.Color(0xFF1E3A5F),
        statusCriticalBg = androidx.compose.ui.graphics.Color(0xFF7C2D12),
        chartColors = listOf(
            androidx.compose.ui.graphics.Color(0xFF00D4AA),
            androidx.compose.ui.graphics.Color(0xFF6366F1),
            androidx.compose.ui.graphics.Color(0xFF8B5CF6),
            androidx.compose.ui.graphics.Color(0xFFF59E0B),
            androidx.compose.ui.graphics.Color(0xFFEF4444),
            androidx.compose.ui.graphics.Color(0xFF06B6D4),
            androidx.compose.ui.graphics.Color(0xFF10B981),
            androidx.compose.ui.graphics.Color(0xFFEC4899)
        ),
        gradientStart = androidx.compose.ui.graphics.Color(0xFF00D4AA),
        gradientEnd = androidx.compose.ui.graphics.Color(0xFF6366F1),
        shadowColor = androidx.compose.ui.graphics.Color(0x000000),
        glowColor = androidx.compose.ui.graphics.Color(0x3300D4AA),
        scrimColor = androidx.compose.ui.graphics.Color(0xBF090E19),
        isDark = true
    )
}