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
import com.sanad.dns.ui.components.SanadBadge
import com.sanad.dns.ui.components.SanadButton
import com.sanad.dns.ui.components.SanadCard
import com.sanad.dns.ui.components.SanadStatusIndicator
import com.sanad.dns.ui.components.SanadSurface
import com.sanad.dns.ui.theme.SanadColors
import com.sanad.dns.ui.theme.SanadElevation
import com.sanad.dns.ui.theme.SanadMotion
import com.sanad.dns.ui.theme.rememberSanadColors
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * SANAD-DNS Query Log Screen
 * 
 * Real-time query log with filtering, search, and export
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun QueryLogScreen(
    modifier: Modifier = Modifier
) {
    val colors = rememberSanadColors()
    
    // Mock query log data
    val queries = remember {
        listOf(
            QueryLogEntry("2024-01-15 14:32:15", "192.168.1.45", "google.com", 1, 0, 12, false, false, "DoH"),
            QueryLogEntry("2024-01-15 14:32:14", "192.168.1.45", "ads.doubleclick.net", 1, 0, 8, false, true, "DoH"),
            QueryLogEntry("2024-01-15 14:32:13", "192.168.1.100", "github.com", 28, 0, 15, true, false, "DoT"),
            QueryLogEntry("2024-01-15 14:32:12", "192.168.1.45", "facebook.com", 1, 0, 22, false, true, "UDP"),
            QueryLogEntry("2024-01-15 14:32:11", "192.168.1.10", "api.stripe.com", 1, 0, 18, false, false, "DoH"),
            QueryLogEntry("2024-01-15 14:32:10", "192.168.1.45", "analytics.google.com", 1, 0, 10, false, true, "DoH"),
            QueryLogEntry("2024-01-15 14:32:09", "192.168.1.100", "cloudflare.com", 28, 0, 14, true, false, "DoT"),
            QueryLogEntry("2024-01-15 14:32:08", "192.168.1.45", "youtube.com", 1, 0, 19, false, false, "UDP"),
        )
    }
    
    var filterText by remember { mutableStateOf("") }
    var selectedProtocol by remember { mutableStateOf<String?>(null) }
    var showBlockedOnly by remember { mutableStateOf(false) }
    var showCachedOnly by remember { mutableStateOf(false) }
    
    Column(
        modifier = modifier
            .fillMaxSize()
            .background(colors.surfacePrimary)
            .padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(24.dp)
    ) {
        // Header
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column {
                Text("Query Log", style = MaterialTheme.typography.displaySmall.copy(fontWeight = FontWeight.Bold), color = colors.textPrimary)
                Text("Real-time DNS query monitoring", style = MaterialTheme.typography.bodyMedium, color = colors.textSecondary)
            }
            
            Row(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                SanadButton(
                    onClick = { /* Export CSV */ },
                    variant = com.sanad.dns.ui.components.ButtonVariant.Outlined,
                    leadingIcon = { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.brandPrimary) }
                ) {
                    Text("Export CSV")
                }
                
                SanadButton(
                    onClick = { /* Clear log */ },
                    variant = com.sanad.dns.ui.components.ButtonVariant.Destructive
                ) {
                    Text("Clear Log")
                }
            }
        }
        
        // Stats Summary
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(16.dp)
        ) {
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Total Queries",
                value = "124.5K",
                trend = com.sanad.dns.ui.components.Trend.Up,
                trendValue = "+12.5%",
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.brandPrimary.copy(alpha = 0.16f), RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.brandPrimary, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
            
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Blocked",
                value = "22.3K (18%)",
                trend = com.sanad.dns.ui.components.Trend.Up,
                trendValue = "+8.2%",
                variant = com.sanad.dns.ui.components.CardVariant.Error,
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.statusErrorBg, RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.statusError, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
            
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Cached",
                value = "45.1K (36%)",
                trend = com.sanad.dns.ui.components.Trend.Up,
                trendValue = "+2.1%",
                variant = com.sanad.dns.ui.components.CardVariant.Info,
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.statusInfoBg, RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.statusInfo, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
            
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Unique Domains",
                value = "8.2K",
                trend = com.sanad.dns.ui.components.Trend.Neutral,
                trendValue = "+0.5%",
                variant = com.sanad.dns.ui.components.CardVariant.Success,
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.statusSuccessBg, RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.statusSuccess, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
        }
        
        // Filters
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                Text("Filters", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                
                // Search
                androidx.compose.material3.OutlinedTextField(
                    value = filterText,
                    onValueChange = { filterText = it },
                    label = { Text("Search domain or client IP") },
                    leadingIcon = { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.textTertiary) },
                    modifier = Modifier.fillMaxWidth(),
                    colors = androidx.compose.material3.TextFieldDefaults.textFieldColors(
                        containerColor = colors.surfaceTertiary,
                        focusedContainerColor = colors.surfaceTertiary
                    )
                )
                
                // Filter chips
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    SanadChip(
                        label = "All Protocols",
                        selected = selectedProtocol == null,
                        onClick = { selectedProtocol = null }
                    )
                    SanadChip(
                        label = "UDP",
                        selected = selectedProtocol == "UDP",
                        onClick = { selectedProtocol = "UDP" }
                    )
                    SanadChip(
                        label = "TCP",
                        selected = selectedProtocol == "TCP",
                        onClick = { selectedProtocol = "TCP" }
                    )
                    SanadChip(
                        label = "DoH",
                        selected = selectedProtocol == "DoH",
                        onClick = { selectedProtocol = "DoH" }
                    )
                    SanadChip(
                        label = "DoT",
                        selected = selectedProtocol == "DoT",
                        onClick = { selectedProtocol = "DoT" }
                    )
                    SanadChip(
                        label = "DoQ",
                        selected = selectedProtocol == "DoQ",
                        onClick = { selectedProtocol = "DoQ" }
                    )
                }
                
                // Toggle filters
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(16.dp)
                ) {
                    androidx.compose.material3.FilterChip(
                        selected = showBlockedOnly,
                        onClick = { showBlockedOnly = !showBlockedOnly },
                        label = { Text("Blocked Only") },
                        colors = androidx.compose.material3.FilterChipDefaults.filterChipColors(
                            selectedContainerColor = colors.statusError.copy(alpha = 0.16f),
                            selectedContentColor = colors.statusError,
                            unselectedContainerColor = colors.surfaceQuaternary,
                            unselectedContentColor = colors.textSecondary
                        )
                    )
                    
                    androidx.compose.material3.FilterChip(
                        selected = showCachedOnly,
                        onClick = { showCachedOnly = !showCachedOnly },
                        label = { Text("Cached Only") },
                        colors = androidx.compose.material3.FilterChipDefaults.filterChipColors(
                            selectedContainerColor = colors.statusInfo.copy(alpha = 0.16f),
                            selectedContentColor = colors.statusInfo,
                            unselectedContainerColor = colors.surfaceQuaternary,
                            unselectedContentColor = colors.textSecondary
                        )
                    )
                }
            }
        }
        
        // Query Log Table/List
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                // Table header
                Row(
                    modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Time", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.width(80.dp))
                    Text("Client", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.weight(1f))
                    Text("Domain", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.weight(2f))
                    Text("Type", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.width(50.dp))
                    Text("Status", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.width(80.dp))
                    Text("Latency", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.width(70.dp))
                    Text("Proto", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.width(60.dp))
                }
                
                androidx.compose.foundation.lazy.LazyColumn(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(4.dp)
                ) {
                    items(queries) { query ->
                        QueryLogRow(query = query)
                    }
                }
            }
        }
    }
}

@Composable
fun QueryLogRow(query: QueryLogEntry) {
    val colors = rememberSanadColors()
    
    val (statusText, statusColor, statusVariant) = when {
        query.blocked -> "Blocked" to colors.statusError to com.sanad.dns.ui.components.BadgeVariant.Error
        query.fromCache -> "Cached" to colors.statusInfo to com.sanad.dns.ui.components.BadgeVariant.Info
        else -> "Allowed" to colors.statusSuccess to com.sanad.dns.ui.components.BadgeVariant.Success
    }
    
    val typeText = when (query.qtype) {
        1 -> "A"
        28 -> "AAAA"
        15 -> "MX"
        16 -> "TXT"
        5 -> "CNAME"
        2 -> "NS"
        6 -> "SOA"
        12 -> "PTR"
        else -> query.qtype.toString()
    }
    
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 10.dp)
            .background(if (query.blocked) colors.statusErrorBg.copy(alpha = 0.3f) else Color.Transparent, RoundedCornerShape(6.dp))
            .padding(horizontal = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(text = query.timestamp.split(" ").getOrElse(1) { "" }, style = MaterialTheme.typography.labelSmall.copy(fontFamily = MaterialTheme.typography.labelSmall.fontFamily), color = colors.textSecondary, modifier = Modifier.width(80.dp))
        Text(text = query.clientIp, style = MaterialTheme.typography.labelSmall.copy(fontFamily = MaterialTheme.typography.labelSmall.fontFamily), color = colors.textPrimary, modifier = Modifier.weight(1f))
        Text(text = query.domain, style = MaterialTheme.typography.labelSmall.copy(fontFamily = MaterialTheme.typography.labelSmall.fontFamily, fontWeight = FontWeight.Medium), color = colors.textPrimary, modifier = Modifier.weight(2f), maxLines = 1, overflow = androidx.compose.ui.text.overflow.TextOverflow.Ellipsis)
        Text(text = typeText, style = MaterialTheme.typography.labelSmall.copy(fontFamily = MaterialTheme.typography.labelSmall.fontFamily), color = colors.textTertiary, modifier = Modifier.width(50.dp))
        SanadBadge(text = statusText, variant = statusVariant, size = com.sanad.dns.ui.components.BadgeSize.Small, modifier = Modifier.width(80.dp))
        Text(text = "${query.latencyMs}ms", style = MaterialTheme.typography.labelSmall.copy(fontFamily = MaterialTheme.typography.labelSmall.fontFamily), color = colors.textSecondary, modifier = Modifier.width(70.dp))
        SanadBadge(text = query.protocol, variant = com.sanad.dns.ui.components.BadgeVariant.Neutral, size = com.sanad.dns.ui.components.BadgeSize.Tiny, modifier = Modifier.width(60.dp))
    }
}

data class QueryLogEntry(
    val timestamp: String,
    val clientIp: String,
    val domain: String,
    val qtype: Int,
    val rcode: Int,
    val latencyMs: Long,
    val fromCache: Boolean,
    val blocked: Boolean,
    val protocol: String
)