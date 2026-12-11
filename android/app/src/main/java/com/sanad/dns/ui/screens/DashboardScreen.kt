package com.sanad.dns.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.sanad.dns.ui.theme.SanadColors
import com.sanad.dns.ui.theme.SanadElevation
import com.sanad.dns.ui.theme.rememberSanadColors
import androidx.compose.animation.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsStateWithLifecycle
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.sanad.dns.ui.components.Badge
import com.sanad.dns.ui.components.BadgeSize
import com.sanad.dns.ui.components.BadgeVariant
import com.sanad.dns.ui.components.SanadBadge
import com.sanad.dns.ui.components.SanadButton
import com.sanad.dns.ui.components.SanadCard
import com.sanad.dns.ui.components.SanadChartCard
import com.sanad.dns.ui.components.SanadDonutChart
import com.sanad.dns.ui.components.SanadLineChart
import com.sanad.dns.ui.components.SanadMetricCard
import com.sanad.dns.ui.components.SanadStatusCard
import com.sanad.dns.ui.components.SanadStatusIndicator
import com.sanad.dns.ui.components.SanadBarChart
import com.sanad.dns.ui.components.ChartDataPoint
import com.sanad.dns.ui.components.DonutSegment
import com.sanad.dns.ui.components.Trend
import com.sanad.dns.ui.theme.SanadColors
import com.sanad.dns.ui.theme.SanadElevation
import com.sanad.dns.ui.theme.SanadMotion
import com.sanad.dns.ui.theme.rememberSanadColors
import com.sanad.dns.ui.viewmodel.DashboardViewModel
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.viewmodel.compose.viewModel
import kotlinx.coroutines.flow.collectAsStateWithLifecycle
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.sanad.dns.ui.theme.SanadColors
import com.sanad.dns.ui.theme.rememberSanadColors

/**
 * SANAD-DNS Dashboard Screen - Adaptive Neo-Industrial Design
 * 
 * Matches web dashboard exactly:
 * - 4 KPI Metric Cards (Total, Blocked, Allowed, Cache Hit Rate)
 * - Traffic Chart (Line/Area) + Protocol Distribution (Donut)
 * - System Health Cards (8 services)
 * - Intelligence/Attention Panel
 * - Quick Actions
 * - RTL/LTR support
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DashboardScreen(
    modifier: Modifier = Modifier,
    viewModel: DashboardViewModel = viewModel()
) {
    val colors = rememberSanadColors()
    
    // Collect state
    val engineRunning by viewModel.engineRunning.collectAsStateWithLifecycle()
    val engineStats by viewModel.engineStats.collectAsStateWithLifecycle()
    val cacheStats by viewModel.cacheStats.collectAsStateWithLifecycle()
    val trafficData by viewModel.trafficData.collectAsStateWithLifecycle()
    val protocolDistribution by viewModel.protocolDistribution.collectAsStateWithLifecycle()
    val blockedAllowedData by viewModel.blockedAllowedData.collectAsStateWithLifecycle()
    val topBlockedDomains by viewModel.topBlockedDomains.collectAsStateWithLifecycle()
    val systemHealth by viewModel.systemHealth.collectAsStateWithLifecycle()
    val recentQueries by viewModel.recentQueries.collectAsStateWithLifecycle()
    val queryLogStats by viewModel.queryLogStats.collectAsStateWithLifecycle()
    val loading by viewModel.loading.collectAsStateWithLifecycle()
    val error by viewModel.error.collectAsStateWithLifecycle()
    
    // Error dialog state
    var showError by remember { mutableStateOf(false) }
    val errorMessage = error
    
    if (showError) {
        AlertDialog(
            onDismissRequest = { showError = false },
            confirmButton = {
                SanadButton(
                    onClick = { showError = false },
                    variant = com.sanad.dns.ui.components.ButtonVariant.Filled
                ) {
                    Text("OK")
                }
            },
            title = { Text("Error", style = MaterialTheme.typography.titleLarge, color = colors.textPrimary) },
            text = { Text(errorMessage ?: "Unknown error", style = MaterialTheme.typography.bodyMedium, color = colors.textSecondary) }
        )
    }
    
    // Observe error changes
    androidx.compose.runtime.LaunchedEffect(errorMessage) {
        if (errorMessage != null) {
            showError = true
        }
    }
    
    Box(
        modifier = modifier
            .fillMaxSize()
            .background(colors.surfacePrimary)
    ) {
        Column(
            modifier = Modifier.fillMaxSize(),
            verticalArrangement = Arrangement.spacedBy(24.dp)
        ) {
            // Page Header
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Column {
                    Text(
                        text = "Dashboard",
                        style = MaterialTheme.typography.displaySmall.copy(
                            fontWeight = FontWeight.Bold
                        ),
                        color = colors.textPrimary
                    )
                    Text(
                        text = "Real-time DNS security overview",
                        style = MaterialTheme.typography.bodyMedium,
                        color = colors.textSecondary
                    )
                }
                
                // Engine Status + Controls
                Row(
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    SanadStatusIndicator(
                        state = if (engineRunning) com.sanad.dns.ui.components.IndicatorState.Active else com.sanad.dns.ui.components.IndicatorState.Inactive,
                        size = com.sanad.dns.ui.components.IndicatorSize.Medium,
                        showPulse = engineRunning,
                        label = if (engineRunning) "Running" else "Stopped"
                    )
                    
                    SanadButton(
                        onClick = { viewModel.toggleEngine() },
                        variant = if (engineRunning) com.sanad.dns.ui.components.ButtonVariant.Destructive else com.sanad.dns.ui.components.ButtonVariant.Filled,
                        leadingIcon = {
                            Icon(
                                imageVector = if (engineRunning) androidx.compose.material.icons.Icons.Filled.Stop else androidx.compose.material.icons.Icons.Filled.PlayArrow,
                                contentDescription = null,
                                tint = colors.textOnAccent
                            )
                        }
                    ) {
                        Text(if (engineRunning) "Stop" else "Start")
                    }
                }
            }
            
            // KPI Metric Cards
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp),
                horizontalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                SanadMetricCard(
                    modifier = Modifier.weight(1f),
                    title = "Total Queries",
                    value = formatNumber(engineStats?.totalQueries ?: 0L),
                    trend = if ((engineStats?.totalQueries ?: 0L) > 0) Trend.Up else Trend.Neutral,
                    trendValue = "+12.5%",
                    icon = {
                        Box(
                            modifier = Modifier.size(40.dp)
                                .background(colors.brandPrimary.copy(alpha = 0.16f), RoundedCornerShape(10.dp))
                        ) {
                            Icon(
                                imageVector = androidx.compose.material.icons.Icons.Filled.Dns,
                                contentDescription = null,
                                tint = colors.brandPrimary,
                                modifier = Modifier.align(Alignment.Center).size(20.dp)
                            )
                        }
                    }
                )
                
                SanadMetricCard(
                    modifier = Modifier.weight(1f),
                    title = "Blocked",
                    value = formatNumber(engineStats?.blocked ?: 0L),
                    trend = if ((engineStats?.blocked ?: 0L) > 0) Trend.Up else Trend.Neutral,
                    trendValue = "+8.2%",
                    variant = com.sanad.dns.ui.components.CardVariant.Error,
                    icon = {
                        Box(
                            modifier = Modifier.size(40.dp)
                                .background(colors.statusErrorBg, RoundedCornerShape(10.dp))
                        ) {
                            Icon(
                                imageVector = androidx.compose.material.icons.Icons.Filled.Block,
                                contentDescription = null,
                                tint = colors.statusError,
                                modifier = Modifier.align(Alignment.Center).size(20.dp)
                            )
                        }
                    }
                )
                
                SanadMetricCard(
                    modifier = Modifier.weight(1f),
                    title = "Allowed",
                    value = formatNumber(engineStats?.allowed ?: 0L),
                    trend = Trend.Up,
                    trendValue = "+15.1%",
                    variant = com.sanad.dns.ui.components.CardVariant.Success,
                    icon = {
                        Box(
                            modifier = Modifier.size(40.dp)
                                .background(colors.statusSuccessBg, RoundedCornerShape(10.dp))
                        ) {
                            Icon(
                                imageVector = androidx.compose.material.icons.Icons.Filled.CheckCircle,
                                contentDescription = null,
                                tint = colors.statusSuccess,
                                modifier = Modifier.align(Alignment.Center).size(20.dp)
                            )
                        }
                    }
                )
                
                SanadMetricCard(
                    modifier = Modifier.weight(1f),
                    title = "Cache Hit Rate",
                    value = "${String.format("%.1f", (cacheStats?.hitRate ?: 0.0) * 100)}%",
                    trend = Trend.Up,
                    trendValue = "+2.1%",
                    variant = com.sanad.dns.ui.components.CardVariant.Info,
                    icon = {
                        Box(
                            modifier = Modifier.size(40.dp)
                                .background(colors.statusInfoBg, RoundedCornerShape(10.dp))
                        ) {
                            Icon(
                                imageVector = androidx.compose.material.icons.Icons.Filled.Memory,
                                contentDescription = null,
                                tint = colors.statusInfo,
                                modifier = Modifier.align(Alignment.Center).size(20.dp)
                            )
                        }
                    }
                )
            }
            
            // Main Charts Row
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp),
                horizontalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                // Traffic Chart
                SanadChartCard(
                    modifier = Modifier.weight(2f),
                    title = "Query Traffic (24h)",
                    subtitle = "Queries per hour",
                    height = 300.dp
                ) {
                    SanadLineChart(
                        modifier = Modifier.fillMaxSize(),
                        data = trafficData,
                        showArea = true,
                        showPoints = false,
                        animate = true
                    )
                }
                
                // Protocol Distribution
                SanadChartCard(
                    modifier = Modifier.weight(1f),
                    title = "Protocol Distribution",
                    subtitle = "Last 24 hours",
                    height = 300.dp
                ) {
                    SanadDonutChart(
                        modifier = Modifier.fillMaxSize(),
                        segments = protocolDistribution,
                        centerLabel = "Protocols",
                        centerValue = "${protocolDistribution.sumOf { it.value.toInt() }}"
                    )
                }
            }
            
            // Second Charts Row
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp),
                horizontalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                // Blocked vs Allowed
                SanadChartCard(
                    modifier = Modifier.weight(1f),
                    title = "Filtering Result",
                    subtitle = "Blocked vs Allowed",
                    height = 300.dp
                ) {
                    SanadDonutChart(
                        modifier = Modifier.fillMaxSize(),
                        segments = blockedAllowedData,
                        centerLabel = "Queries",
                        centerValue = "${blockedAllowedData.sumOf { it.value.toInt() }}"
                    )
                }
                
                // Top Blocked Domains
                SanadChartCard(
                    modifier = Modifier.weight(1f),
                    title = "Top Blocked Domains",
                    subtitle = "Last 24 hours",
                    height = 300.dp
                ) {
                    SanadBarChart(
                        modifier = Modifier.fillMaxSize(),
                        data = topBlockedDomains,
                        horizontal = false,
                        showValues = true
                    )
                }
            }
            
            // System Health Grid
            SanadCard(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp),
                variant = com.sanad.dns.ui.components.CardVariant.Elevated
            ) {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp)
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text("System Health", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                        SanadButton(
                            onClick = { /* Navigate to diagnostics */ },
                            variant = com.sanad.dns.ui.components.ButtonVariant.Text
                        ) {
                            Text("Run Diagnostics")
                        }
                    }
                    
                    // Health checks grid
                    androidx.compose.foundation.lazy.LazyVerticalGrid(
                        cells = androidx.compose.foundation.lazy.grid.GridCells.Adaptive(minSize = 300.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        contentPadding = androidx.compose.foundation.layout.PaddingValues(0.dp)
                    ) {
                        items(systemHealth) { health ->
                            HealthCheckCard(health = health)
                        }
                    }
                }
            }
            
            // Intelligence & Attention Panel
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp),
                horizontalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                // Intelligence (AI Insights)
                SanadCard(
                    modifier = Modifier.weight(1f),
                    variant = com.sanad.dns.ui.components.CardVariant.Tonal
                ) {
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Row(
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Box(
                                    modifier = Modifier.size(32.dp)
                                        .background(colors.brandTertiary.copy(alpha = 0.16f), RoundedCornerShape(8.dp))
                                ) {
                                    Icon(
                                        imageVector = androidx.compose.material.icons.Icons.Filled.Psychology,
                                        contentDescription = null,
                                        tint = colors.brandTertiary,
                                        modifier = Modifier.align(Alignment.Center).size(18.dp)
                                    )
                                }
                                Text("Intelligence", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                            }
                            SanadBadge(text = "AI", variant = BadgeVariant.Primary, size = BadgeSize.Small)
                        }
                        
                        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            IntelligenceItem(
                                title = "New threat pattern detected",
                                description = "Domain generation algorithm (DGA) activity from 192.168.1.45",
                                severity = BadgeVariant.Warning,
                                time = "2 min ago"
                            )
                            IntelligenceItem(
                                title = "Cache optimization opportunity",
                                description = "Pre-fetching top 50 domains could improve hit rate by 3.2%",
                                severity = BadgeVariant.Info,
                                time = "15 min ago"
                            )
                            IntelligenceItem(
                                title = "Upstream latency anomaly",
                                description = "Cloudflare DoH showing 45ms avg (baseline 18ms)",
                                severity = BadgeVariant.Error,
                                time = "1 hour ago"
                            )
                        }
                    }
                }
                
                // Attention Required
                SanadCard(
                    modifier = Modifier.weight(1f),
                    variant = com.sanad.dns.ui.components.CardVariant.Warning
                ) {
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Row(
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Box(
                                    modifier = Modifier.size(32.dp)
                                        .background(colors.statusWarningBg, RoundedCornerShape(8.dp))
                                ) {
                                    Icon(
                                        imageVector = androidx.compose.material.icons.Icons.Filled.PriorityHigh,
                                        contentDescription = null,
                                        tint = colors.statusWarning,
                                        modifier = Modifier.align(Alignment.Center).size(18.dp)
                                    )
                                }
                                Text("Attention Required", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                            }
                            SanadBadge(text = "3", variant = BadgeVariant.Warning, size = BadgeSize.Small)
                        }
                        
                        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            AttentionItem(
                                title = "Filter list update failed",
                                description = "OISD list returned 404, retrying in 30 min",
                                actionLabel = "Retry Now",
                                action = { /* Retry */ }
                            )
                            AttentionItem(
                                title = "Disk usage above 70%",
                                description = "Query log rotation scheduled in 8 days",
                                actionLabel = "View Logs",
                                action = { /* Navigate */ }
                            )
                            AttentionItem(
                                title = "VPN permission expired",
                                description = "Android requires re-authorization for VPN service",
                                actionLabel = "Grant Permission",
                                action = { /* Request permission */ }
                            )
                        }
                    }
                }
            }
            
            // Quick Actions
            SanadCard(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp),
                variant = com.sanad.dns.ui.components.CardVariant.Elevated
            ) {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp)
                ) {
                    Text("Quick Actions", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                    
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        QuickActionButton(
                            icon = androidx.compose.material.icons.Icons.Filled.DeleteSweep,
                            label = "Clear Cache",
                            onClick = { viewModel.clearCache() },
                            variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                        )
                        QuickActionButton(
                            icon = androidx.compose.material.icons.Icons.Filled.SystemUpdate,
                            label = "Update Lists",
                            onClick = { viewModel.refreshFilterLists() },
                            variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                        )
                        QuickActionButton(
                            icon = androidx.compose.material.icons.Icons.Filedownload,
                            label = "Export Logs",
                            onClick = { /* Export */ },
                            variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                        )
                        QuickActionButton(
                            icon = androidx.compose.material.icons.Icons.Filedownload,
                            label = "Diagnostics",
                            onClick = { /* Navigate */ },
                            variant = com.sanad.dns.ui.components.ButtonVariant.Tonal
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun HealthCheckCard(health: com.sanad.dns.ui.viewmodel.HealthCheck) {
    val colors = rememberSanadColors()
    
    val (statusColor, statusBg, statusIcon) = when (health.status) {
        com.sanad.dns.ui.viewmodel.HealthStatus.Healthy -> colors.statusSuccess to colors.statusSuccessBg to androidx.compose.material.icons.Icons.Filled.CheckCircle
        com.sanad.dns.ui.viewmodel.HealthStatus.Warning -> colors.statusWarning to colors.statusWarningBg to androidx.compose.material.icons.Icons.Filled.Warning
        com.sanad.dns.ui.viewmodel.HealthStatus.Critical -> colors.statusError to colors.statusErrorBg to androidx.compose.material.icons.Icons.Filled.Error
        com.sanad.dns.ui.viewmodel.HealthStatus.Unknown -> colors.textTertiary to colors.surfaceQuaternary to androidx.compose.material.icons.Icons.Filled.Help
    }
    
    SanadCard(
        modifier = Modifier.fillMaxWidth(),
        variant = com.sanad.dns.ui.components.CardVariant.Elevated,
        borderWidth = 1.dp,
        borderColor = statusColor.copy(alpha = 0.3f)
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Box(
                        modifier = Modifier.size(36.dp)
                            .background(statusBg, RoundedCornerShape(8.dp))
                    ) {
                        Icon(
                            imageVector = statusIcon,
                            contentDescription = null,
                            tint = statusColor,
                            modifier = Modifier.align(Alignment.Center).size(20.dp)
                        )
                    }
                    Column {
                        Text(text = health.name, style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
                        Text(text = health.status.name, style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = statusColor)
                    }
                }
            }
            
            Text(text = health.description, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
            Text(text = health.detail, style = MaterialTheme.typography.labelSmall.copy(fontFamily = MaterialTheme.typography.labelSmall.fontFamily), color = colors.textTertiary)
        }
    )
}

@Composable
fun IntelligenceItem(
    title: String,
    description: String,
    severity: BadgeVariant,
    time: String
) {
    val colors = rememberSanadColors()
    
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.Top
    ) {
        Column(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(text = title, style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
                SanadBadge(text = severity.name, variant = severity, size = BadgeSize.Tiny)
            }
            Text(text = description, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
        }
        Text(text = time, style = MaterialTheme.typography.labelSmall, color = colors.textTertiary)
    }
}

@Composable
fun AttentionItem(
    title: String,
    description: String,
    actionLabel: String,
    action: () -> Unit
) {
    val colors = rememberSanadColors()
    
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Column(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            Text(text = title, style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
            Text(text = description, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
        }
        SanadButton(
            onClick = action,
            variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
        ) {
            Text(text = actionLabel)
        }
    }
}

@Composable
fun QuickActionButton(
    icon: ImageVector,
    label: String,
    onClick: () -> Unit,
    variant: com.sanad.dns.ui.components.ButtonVariant = com.sanad.dns.ui.components.ButtonVariant.Outlined
) {
    val colors = rememberSanadColors()
    
    SanadButton(
        onClick = onClick,
        variant = variant,
        modifier = Modifier.weight(1f).height(48.dp)
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Icon(imageVector = icon, contentDescription = null, tint = colors.brandPrimary, modifier = Modifier.size(18.dp))
            Text(text = label, style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Medium))
        }
    }
}

private fun formatNumber(num: Long): String {
    return when {
        num >= 1_000_000_000 -> String.format("%.1fB", num / 1_000_000_000.0)
        num >= 1_000_000 -> String.format("%.1fM", num / 1_000_000.0)
        num >= 1_000 -> String.format("%.1fK", num / 1_000.0)
        else -> num.toString()
    }
}