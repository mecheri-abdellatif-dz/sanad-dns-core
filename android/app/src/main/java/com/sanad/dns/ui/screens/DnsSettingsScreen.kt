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
import androidx.compose.material3.Switch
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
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
 * SANAD-DNS DNS Settings Screen
 * 
 * Configure upstream servers, encryption, cache, and advanced DNS options
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DnsSettingsScreen(
    modifier: Modifier = Modifier
) {
    val colors = rememberSanadColors()
    
    // Upstream servers
    val upstreamServers = remember {
        listOf(
            UpstreamServer("Google DoH", "https://dns.google/dns-query", "DoH", true, true, 18),
            UpstreamServer("Cloudflare DoH", "https://cloudflare-dns.com/dns-query", "DoH", true, true, 22),
            UpstreamServer("Quad9 DoT", "tls://dns.quad9.net:853", "DoT", true, true, 35),
            UpstreamServer("AdGuard DoQ", "quic://dns.adguard.com:853", "DoQ", true, true, 28),
            UpstreamServer("Custom", "tls://custom.example.com:853", "DoT", false, false, 0),
        )
    }
    
    var showAddServerDialog by remember { mutableStateOf(false) }
    var newServerName by remember { mutableStateOf("") }
    var newServerAddress by remember { mutableStateOf("") }
    var newServerProtocol by remember { mutableStateOf("DoH") }
    
    Column(
        modifier = modifier
            .fillMaxSize()
            .background(colors.surfacePrimary)
            .padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(24.dp)
    ) {
        // Header
        Column {
            Text("DNS Settings", style = MaterialTheme.typography.displaySmall.copy(fontWeight = FontWeight.Bold), color = colors.textPrimary)
            Text("Configure upstream DNS servers and encryption", style = MaterialTheme.typography.bodyMedium, color = colors.textSecondary)
        }
        
        // Upstream Servers
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Upstream Servers", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                    SanadButton(
                        onClick = { showAddServerDialog = true },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Filled,
                        leadingIcon = { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.textOnAccent) }
                    ) {
                        Text("Add Server")
                    }
                }
                
                androidx.compose.foundation.lazy.LazyColumn(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    items(upstreamServers) { server ->
                        UpstreamServerRow(server = server)
                    }
                }
            }
        }
        
        // Encryption Settings
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                Text("Encryption", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                
                SettingToggle(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.statusInfo,
                    title = "DNS over HTTPS (DoH)",
                    description = "Encrypt DNS queries over HTTPS (port 443)",
                    enabled = true
                )
                
                SettingToggle(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.statusSuccess,
                    title = "DNS over TLS (DoT)",
                    description = "Encrypt DNS queries over TLS (port 853)",
                    enabled = true
                )
                
                SettingToggle(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.brandPrimary,
                    title = "DNS over QUIC (DoQ)",
                    description = "Encrypt DNS queries over QUIC/HTTP/3 (port 853)",
                    enabled = true
                )
                
                SettingToggle(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.textTertiary,
                    title = "DNSCrypt",
                    description = "Legacy encrypted DNS protocol",
                    enabled = false
                )
                
                SettingToggle(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.statusWarning,
                    title = "Fallback to Plain DNS",
                    description = "Allow unencrypted DNS if encrypted fails",
                    enabled = false
                )
            }
        }
        
        // Advanced DNS
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                Text("Advanced", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                
                SettingItem(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.brandSecondary,
                    title = "Upstream Selection",
                    description = "Parallel query all upstreams, use fastest",
                    trailing = {
                        SanadButton(
                            onClick = { },
                            variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                        ) {
                            Text("Parallel")
                        }
                    }
                )
                
                SettingItem(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.statusCritical,
                    title = "Cache Size",
                    description = "64 MB (recommended: 64-256 MB)",
                    trailing = {
                        SanadButton(
                            onClick = { },
                            variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                        ) {
                            Text("64 MB")
                        }
                    }
                )
                
                SettingItem(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.statusError,
                    title = "Rate Limiting",
                    description = "1000 queries/second per client",
                    trailing = {
                        SanadButton(
                            onClick = { },
                            variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                        ) {
                            Text("1000 qps")
                        }
                    }
                )
                
                SettingToggle(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.statusSuccess,
                    title = "DNSSEC Validation",
                    description = "Validate DNSSEC signatures (experimental)",
                    enabled = false
                )
                
                SettingToggle(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.statusWarning,
                    title = "Rebinding Protection",
                    description = "Block private IPs in public DNS responses",
                    enabled = true
                )
                
                SettingToggle(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.brandTertiary,
                    title = "EDNS Client Subnet",
                    description = "Send client subnet for better geo-routing",
                    enabled = false
                )
            }
        }
        
        // Bootstrap DNS
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                Text("Bootstrap DNS", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                Text("Used to resolve DoH/DoT/DoQ hostnames before encrypted DNS is available", style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
                
                SettingItem(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.textTertiary,
                    title = "Primary Bootstrap",
                    description = "1.1.1.1 (Cloudflare)",
                    trailing = { Text("1.1.1.1", style = MaterialTheme.typography.bodySmall.copy(fontFamily = MaterialTheme.typography.bodySmall.fontFamily), color = colors.textTertiary) }
                )
                
                SettingItem(
                    icon = androidx.compose.material.icons.Icons.Filedownload,
                    iconColor = colors.textTertiary,
                    title = "Secondary Bootstrap",
                    description = "8.8.8.8 (Google)",
                    trailing = { Text("8.8.8.8", style = MaterialTheme.typography.bodySmall.copy(fontFamily = MaterialTheme.typography.bodySmall.fontFamily), color = colors.textTertiary) }
                )
            }
        }
    }
    
    // Add Server Dialog
    if (showAddServerDialog) {
        AlertDialog(
            onDismissRequest = { showAddServerDialog = false },
            confirmButton = {
                SanadButton(
                    onClick = { showAddServerDialog = false },
                    variant = com.sanad.dns.ui.components.ButtonVariant.Filled
                ) {
                    Text("Add")
                }
            },
            dismissButton = {
                SanadButton(
                    onClick = { showAddServerDialog = false },
                    variant = com.sanad.dns.ui.components.ButtonVariant.Text
                ) {
                    Text("Cancel")
                }
            },
            title = { Text("Add Upstream Server", style = MaterialTheme.typography.titleLarge, color = colors.textPrimary) },
            text = {
                Column(
                    modifier = Modifier.padding(16.dp).width(300.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp)
                ) {
                    androidx.compose.material3.OutlinedTextField(
                        value = newServerName,
                        onValueChange = { newServerName = it },
                        label = { Text("Name") },
                        modifier = Modifier.fillMaxWidth(),
                        colors = androidx.compose.material3.TextFieldDefaults.textFieldColors(
                            containerColor = colors.surfaceTertiary,
                            focusedContainerColor = colors.surfaceTertiary
                        )
                    )
                    androidx.compose.material3.OutlinedTextField(
                        value = newServerAddress,
                        onValueChange = { newServerAddress = it },
                        label = { Text("Address (e.g., https://dns.example.com/dns-query)") },
                        modifier = Modifier.fillMaxWidth(),
                        colors = androidx.compose.material3.TextFieldDefaults.textFieldColors(
                            containerColor = colors.surfaceTertiary,
                            focusedContainerColor = colors.surfaceTertiary
                        )
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Text("Protocol:", style = MaterialTheme.typography.labelMedium, color = colors.textSecondary)
                        androidx.compose.material3.Menu(
                            onClick = { }
                        ) {
                            Text(newServerProtocol)
                        }
                    }
                }
            }
        )
    }
}

@Composable
fun UpstreamServerRow(server: UpstreamServer) {
    val colors = rememberSanadColors()
    
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 12.dp)
            .background(colors.surfaceTertiary, RoundedCornerShape(8.dp))
            .padding(16.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            // Protocol badge
            SanadBadge(
                text = server.protocol,
                variant = when (server.protocol) {
                    "DoH" -> com.sanad.dns.ui.components.BadgeVariant.Info
                    "DoT" -> com.sanad.dns.ui.components.BadgeVariant.Success
                    "DoQ" -> com.sanad.dns.ui.components.BadgeVariant.Primary
                    else -> com.sanad.dns.ui.components.BadgeVariant.Neutral
                },
                size = com.sanad.dns.ui.components.BadgeSize.Small
            )
            
            Column(
                verticalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(text = server.name, style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
                    if (server.primary) SanadBadge(text = "Primary", variant = com.sanad.dns.ui.components.BadgeVariant.Primary, size = com.sanad.dns.ui.components.BadgeSize.Tiny)
                }
                Row(
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(text = server.address, style = MaterialTheme.typography.bodySmall.copy(fontFamily = MaterialTheme.typography.bodySmall.fontFamily), color = colors.textTertiary, maxLines = 1, overflow = androidx.compose.ui.text.overflow.TextOverflow.Ellipsis)
                    Text(text = "${server.latencyMs}ms", style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
                }
            }
        }
        
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            SanadStatusIndicator(
                state = if (server.enabled) com.sanad.dns.ui.components.IndicatorState.Active else com.sanad.dns.ui.components.IndicatorState.Inactive,
                size = com.sanad.dns.ui.components.IndicatorSize.Small
            )
            
            SanadButton(
                onClick = { /* Edit */ },
                variant = com.sanad.dns.ui.components.ButtonVariant.Tonal
            ) {
                Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.textSecondary)
            }
            
            if (!server.primary) {
                SanadButton(
                    onClick = { /* Delete */ },
                    variant = com.sanad.dns.ui.components.ButtonVariant.Destructive
                ) {
                    Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.textInverse)
                }
            }
        }
    }
}

@Composable
fun SettingItem(
    icon: ImageVector,
    iconColor: Color,
    title: String,
    description: String,
    trailing: @Composable () -> Unit
) {
    val colors = rememberSanadColors()
    
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Box(
                modifier = Modifier.size(40.dp)
                    .background(iconColor.copy(alpha = 0.16f), RoundedCornerShape(8.dp))
            ) {
                Icon(imageVector = icon, contentDescription = null, tint = iconColor, modifier = Modifier.align(Alignment.Center).size(20.dp))
            }
            Column(
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Text(text = title, style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
                Text(text = description, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
            }
        )
        trailing()
    }
}

@Composable
fun SettingToggle(
    icon: ImageVector,
    iconColor: Color,
    title: String,
    description: String,
    enabled: Boolean
) {
    val colors = rememberSanadColors()
    var checked by remember { mutableStateOf(enabled) }
    
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Box(
                modifier = Modifier.size(40.dp)
                    .background(iconColor.copy(alpha = 0.16f), RoundedCornerShape(8.dp))
            ) {
                Icon(imageVector = icon, contentDescription = null, tint = iconColor, modifier = Modifier.align(Alignment.Center).size(20.dp))
            }
            Column(
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Text(text = title, style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
                Text(text = description, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
            }
        }
        Switch(
            checked = checked,
            onCheckedChange = { checked = it },
            colors = androidx.compose.material3.SwitchDefaults.colors(
                thumbColor = iconColor,
                trackColor = iconColor.copy(alpha = 0.5f)
            )
        )
    }
}

data class UpstreamServer(
    val name: String,
    val address: String,
    val protocol: String,
    val enabled: Boolean,
    val primary: Boolean,
    val latencyMs: Int
)