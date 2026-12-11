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
 * SANAD-DNS Settings Screen
 * 
 * General settings, appearance, notifications, about
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SettingsScreen(
    modifier: Modifier = Modifier
) {
    val colors = rememberSanadColors()
    
    // Settings state
    var autoStart by remember { mutableStateOf(true) }
    var darkTheme by remember { mutableStateOf(true) }
    var showNotifications by remember { mutableStateOf(true) }
    var logRetentionDays by remember { mutableStateOf(30) }
    var cacheSizeMB by remember { mutableStateOf(64) }
    var upstreamSelection by remember { mutableStateOf(0) } // 0=Parallel, 1=Fastest, 2=RoundRobin
    var enableDoH by remember { mutableStateOf(true) }
    var enableDoT by remember { mutableStateOf(true) }
    var enableDoQ by remember { mutableStateOf(true) }
    var rateLimit by remember { mutableStateOf(1000) }
    
    Column(
        modifier = modifier
            .fillMaxSize()
            .background(colors.surfacePrimary)
            .padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(24.dp)
    ) {
        // Header
        Column {
            Text("Settings", style = MaterialTheme.typography.displaySmall.copy(fontWeight = FontWeight.Bold), color = colors.textPrimary)
            Text("Configure SANAD-DNS behavior and appearance", style = MaterialTheme.typography.bodyMedium, color = colors.textSecondary)
        }
        
        // General Section
        SettingsSection(title = "General") {
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filled.PlayArrow,
                iconColor = colors.brandPrimary,
                title = "Auto-start on boot",
                description = "Start DNS engine automatically when device boots",
                trailing = {
                    Switch(
                        checked = autoStart,
                        onCheckedChange = { autoStart = it },
                        colors = androidx.compose.material3.SwitchDefaults.colors(
                            thumbColor = colors.brandPrimary,
                            trackColor = colors.brandPrimary.copy(alpha = 0.5f)
                        )
                    )
                }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filled.Notifications,
                iconColor = colors.statusInfo,
                title = "Notifications",
                description = "Show notifications for blocked queries and updates",
                trailing = {
                    Switch(
                        checked = showNotifications,
                        onCheckedChange = { showNotifications = it },
                        colors = androidx.compose.material3.SwitchDefaults.colors(
                            thumbColor = colors.statusInfo,
                            trackColor = colors.statusInfo.copy(alpha = 0.5f)
                        )
                    )
                }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filled.DeleteSweep,
                iconColor = colors.statusWarning,
                title = "Log Retention",
                description = "Days to keep query logs before auto-cleanup",
                trailing = {
                    SanadButton(
                        onClick = { /* Show picker */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                    ) {
                        Text("$logRetentionDays days")
                    }
                }
            )
        }
        
        // DNS Section
        SettingsSection(title = "DNS Configuration") {
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filedownload,
                iconColor = colors.brandSecondary,
                title = "Upstream Selection",
                description = "How to select upstream DNS servers",
                trailing = {
                    SanadButton(
                        onClick = { /* Show menu */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                    ) {
                        Text(listOf("Parallel", "Fastest First", "Round Robin")[upstreamSelection])
                    }
                }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filled.Cloud,
                iconColor = colors.statusInfo,
                title = "DNS over HTTPS (DoH)",
                description = "Encrypt DNS queries over HTTPS",
                trailing = {
                    Switch(
                        checked = enableDoH,
                        onCheckedChange = { enableDoH = it },
                        colors = androidx.compose.material3.SwitchDefaults.colors(
                            thumbColor = colors.statusInfo,
                            trackColor = colors.statusInfo.copy(alpha = 0.5f)
                        )
                    )
                }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filled.Lock,
                iconColor = colors.statusSuccess,
                title = "DNS over TLS (DoT)",
                description = "Encrypt DNS queries over TLS",
                trailing = {
                    Switch(
                        checked = enableDoT,
                        onCheckedChange = { enableDoT = it },
                        colors = androidx.compose.material3.SwitchDefaults.colors(
                            thumbColor = colors.statusSuccess,
                            trackColor = colors.statusSuccess.copy(alpha = 0.5f)
                        )
                    )
                }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filled.Speed,
                iconColor = colors.brandPrimary,
                title = "DNS over QUIC (DoQ)",
                description = "Encrypt DNS queries over QUIC/HTTP/3",
                trailing = {
                    Switch(
                        checked = enableDoQ,
                        onCheckedChange = { enableDoQ = it },
                        colors = androidx.compose.material3.SwitchDefaults.colors(
                            thumbColor = colors.brandPrimary,
                            trackColor = colors.brandPrimary.copy(alpha = 0.5f)
                        )
                    )
                }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filedownload,
                iconColor = colors.statusWarning,
                title = "Cache Size",
                description = "Memory allocated for DNS cache (MB)",
                trailing = {
                    SanadButton(
                        onClick = { /* Show picker */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                    ) {
                        Text("$cacheSizeMB MB")
                    }
                }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filedownload,
                iconColor = colors.statusError,
                title = "Rate Limit",
                description = "Maximum queries per second per client",
                trailing = {
                    SanadButton(
                        onClick = { /* Show picker */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                    ) {
                        Text("$rateLimit qps")
                    }
                }
            )
        }
        
        // Appearance Section
        SettingsSection(title = "Appearance") {
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filled.DarkMode,
                iconColor = colors.textTertiary,
                title = "Dark Theme",
                description = "Use dark theme (follows system by default)",
                trailing = {
                    Switch(
                        checked = darkTheme,
                        onCheckedChange = { darkTheme = it },
                        colors = androidx.compose.material3.SwitchDefaults.colors(
                            thumbColor = colors.textTertiary,
                            trackColor = colors.textTertiary.copy(alpha = 0.5f)
                        )
                    )
                }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filedownload,
                iconColor = colors.brandTertiary,
                title = "Language",
                description = "App language (requires restart)",
                trailing = {
                    SanadButton(
                        onClick = { /* Show picker */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                    ) {
                        Text("System Default")
                    }
                }
            )
        }
        
        // Advanced Section
        SettingsSection(title = "Advanced") {
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filedownload,
                iconColor = colors.statusCritical,
                title = "Export Configuration",
                description = "Export current config as YAML file",
                trailing = {
                    SanadButton(
                        onClick = { /* Export */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                    ) {
                        Text("Export")
                    }
                }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filedownload,
                iconColor = colors.brandTertiary,
                title = "Import Configuration",
                description = "Import config from YAML file",
                trailing = {
                    SanadButton(
                        onClick = { /* Import */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                    ) {
                        Text("Import")
                    }
                }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filedownload,
                iconColor = colors.statusError,
                title = "Reset to Defaults",
                description = "Reset all settings to factory defaults",
                trailing = {
                    SanadButton(
                        onClick = { /* Show confirmation */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Destructive
                    ) {
                        Text("Reset")
                    }
                }
            )
        }
        
        // About Section
        SettingsSection(title = "About") {
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filedownload,
                iconColor = colors.textTertiary,
                title = "Version",
                description = "SANAD-DNS 1.0.0 (build 1)",
                trailing = { Text("1.0.0", style = MaterialTheme.typography.bodySmall, color = colors.textTertiary) }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filedownload,
                iconColor = colors.textTertiary,
                title = "Open Source Licenses",
                description = "View third-party licenses",
                trailing = {
                    SanadButton(
                        onClick = { /* Show licenses */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Text
                    ) {
                        Text("View")
                    }
                }
            )
            
            SettingsRow(
                icon = androidx.compose.material.icons.Icons.Filedownload,
                iconColor = colors.textTertiary,
                title = "Privacy Policy",
                description = "Read our privacy policy",
                trailing = {
                    SanadButton(
                        onClick = { /* Open URL */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Text
                    ) {
                        Text("Read")
                    }
                }
            )
        }
    }
}

@Composable
fun SettingsSection(
    title: String,
    content: @Composable () -> Unit
) {
    val colors = rememberSanadColors()
    
    SanadCard(
        variant = com.sanad.dns.ui.components.CardVariant.Elevated
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Text(text = title, style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
            content()
        }
    }
}

@Composable
fun SettingsRow(
    icon: ImageVector,
    iconColor: Color,
    title: String,
    description: String,
    trailing: @Composable () -> Unit
) {
    val colors = rememberSanadColors()
    
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 8.dp),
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
                Icon(
                    imageVector = icon,
                    contentDescription = null,
                    tint = iconColor,
                    modifier = Modifier.align(Alignment.Center).size(20.dp)
                )
            }
            Column(
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Text(text = title, style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
                Text(text = description, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
            }
        }
        trailing()
    }
}