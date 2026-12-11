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
 * SANAD-DNS About Screen
 * 
 * Version info, licenses, credits, and links
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AboutScreen(
    modifier: Modifier = Modifier
) {
    val colors = rememberSanadColors()
    
    Column(
        modifier = modifier
            .fillMaxSize()
            .background(colors.surfacePrimary)
            .padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(24.dp)
    ) {
        // App Icon & Name
        Column(
            modifier = Modifier.fillMaxWidth(),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(16.dp)
        ) {
            Box(
                modifier = Modifier.size(120.dp)
                    .background(
                        androidx.compose.ui.graphics.Brush.horizontalGradient(
                            colors = listOf(colors.brandPrimary, colors.brandSecondary, colors.brandTertiary)
                        ),
                        RoundedCornerShape(24.dp)
                    )
            ) {
                Icon(
                    imageVector = androidx.compose.material.icons.Icons.Filedownload,
                    contentDescription = "SANAD-DNS Logo",
                    tint = colors.textOnAccent,
                    modifier = Modifier.align(Alignment.Center).size(60.dp)
                )
            }
            
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                Text("SANAD-DNS", style = MaterialTheme.typography.displayMedium.copy(fontWeight = FontWeight.Bold), color = colors.textPrimary)
                Text("Version 1.0.0 (build 1)", style = MaterialTheme.typography.bodyMedium, color = colors.textSecondary)
                Text("Sovereign High-Performance DNS Platform", style = MaterialTheme.typography.labelMedium, color = colors.textTertiary)
            }
        }
        
        // Description
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Tonal) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Text("About", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                Text(
                    "SANAD-DNS is a sovereign, high-performance DNS platform designed for privacy, security, and control. " +
                    "Built with a Rust native core and modern Android UI, it provides enterprise-grade DNS filtering, " +
                    "parental controls, encrypted DNS (DoH/DoT/DoQ), and real-time monitoring - all running locally on your device.",
                    style = MaterialTheme.typography.bodyMedium,
                    color = colors.textSecondary
                )
            }
        }
        
        // Key Features
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                Text("Key Features", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                
                androidx.compose.foundation.lazy.LazyColumn(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    items(listOf(
                        FeatureItem("🛡️", "DNS Filtering", "Block ads, trackers, malware with 2M+ rules"),
                        FeatureItem("🔐", "Encrypted DNS", "DoH, DoT, DoQ, DNSCrypt support"),
                        FeatureItem("👨‍👩‍👧‍👦", "Parental Control", "Safe search, category blocking, schedules"),
                        FeatureItem("📊", "Real-time Monitoring", "Live query log, statistics, charts"),
                        FeatureItem("⚡", "High Performance", "Rust core, <1ms latency, 100K+ qps"),
                        FeatureItem("🔒", "Privacy First", "No cloud, no tracking, local-only"),
                        FeatureItem("🌐", "Multi-protocol", "UDP, TCP, DoH, DoT, DoQ, DoH3"),
                        FeatureItem("🤖", "MCP Integration", "AI agent access via Model Context Protocol"),
                    )) { feature ->
                        FeatureRow(feature = feature)
                    }
                }
            }
        }
        
        // Tech Stack
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                Text("Technology Stack", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                
                androidx.compose.foundation.lazy.LazyColumn(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    items(listOf(
                        TechItem("Core", "Rust 2021", "Memory-safe, zero-cost abstractions"),
                        TechItem("DNS Engine", "Hickory DNS 0.26", "Authoritative & recursive DNS"),
                        TechItem("Async Runtime", "Tokio", "High-performance async I/O"),
                        TechItem("TLS", "Rustls + AWS-LC", "Modern TLS 1.3 implementation"),
                        TechItem("QUIC", "Quinn", "HTTP/3 and DoQ support"),
                        TechItem("Web API", "Axum 0.7", "Async web framework"),
                        TechItem("Serialization", "Serde + Schemars", "Type-safe JSON/OpenAPI"),
                        TechItem("Android UI", "Jetpack Compose", "Modern declarative UI"),
                        TechItem("Architecture", "MVVM + Clean", "Separation of concerns"),
                    )) { tech ->
                        TechRow(tech = tech)
                    }
                }
            }
        }
        
        // Links
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Text("Links", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                
                LinkRow("GitHub Repository", "https://github.com/mecheri-abdellatif-dz/Sanad-Dns", androidx.compose.material.icons.Icons.Filedownload)
                LinkRow("Documentation", "https://github.com/mecheri-abdellatif-dz/Sanad-Dns/wiki", androidx.compose.material.icons.Icons.Filedownload)
                LinkRow("Issue Tracker", "https://github.com/mecheri-abdellatif-dz/Sanad-Dns/issues", androidx.compose.material.icons.Icons.Filedownload)
                LinkRow("Security Policy", "https://github.com/mecheri-abdellatif-dz/Sanad-Dns/security/policy", androidx.compose.material.icons.Icons.Filedownload)
                LinkRow("License (GPL-3.0)", "https://github.com/mecheri-abdellatif-dz/Sanad-Dns/blob/main/LICENSE", androidx.compose.material.icons.Icons.Filedownload)
            }
        }
        
        // Credits
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Text("Credits & Acknowledgments", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                
                CreditRow("Hickory DNS", "DNS protocol implementation", "https://github.com/hickory-dns/hickory-dns")
                CreditRow("Tokio", "Async runtime", "https://tokio.rs")
                CreditRow("Rustls", "TLS library", "https://github.com/rustls/rustls")
                CreditRow("Quinn", "QUIC implementation", "https://github.com/quinn-rs/quinn")
                CreditRow("Axum", "Web framework", "https://github.com/tokio-rs/axum")
                CreditRow("Serde", "Serialization", "https://serde.rs")
                CreditRow("Jetpack Compose", "Android UI toolkit", "https://developer.android.com/jetpack/compose")
                CreditRow("Material 3", "Design system", "https://m3.material.io")
                CreditRow("AdGuard", "Filter list format reference", "https://adguard.com")
                CreditRow("OISD", "Blocklist provider", "https://oisd.nl")
            }
        }
        
        // Legal
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Tonal) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Text("Legal", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                Text("SANAD-DNS is licensed under GPL-3.0-or-later.", style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
                Text("This software comes with ABSOLUTELY NO WARRANTY.", style = MaterialTheme.typography.bodySmall, color = colors.textTertiary)
                Text("© 2024 SANAD-DNS Team. All rights reserved.", style = MaterialTheme.typography.labelSmall, color = colors.textTertiary)
            }
        }
    }
}

@Composable
fun FeatureRow(feature: FeatureItem) {
    val colors = rememberSanadColors()
    
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(text = feature.icon, style = MaterialTheme.typography.titleLarge, modifier = Modifier.size(40.dp))
        Column(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            Text(text = feature.title, style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
            Text(text = feature.description, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
        }
    }
}

@Composable
fun TechRow(tech: TechItem) {
    val colors = rememberSanadColors()
    
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Text(text = tech.category, style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.brandPrimary, modifier = Modifier.width(80.dp))
        Text(text = tech.name, style = MaterialTheme.typography.labelMedium, color = colors.textPrimary, modifier = Modifier.width(120.dp))
        Text(text = tech.description, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary, modifier = Modifier.weight(1f))
    }
}

@Composable
fun LinkRow(title: String, url: String, icon: ImageVector) {
    val colors = rememberSanadColors()
    
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Box(
            modifier = Modifier.size(40.dp)
                .background(colors.brandPrimary.copy(alpha = 0.16f), RoundedCornerShape(8.dp))
        ) {
            Icon(imageVector = icon, contentDescription = null, tint = colors.brandPrimary, modifier = Modifier.align(Alignment.Center).size(20.dp))
        }
        Column(
            modifier = Modifier.weight(1f).fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            Text(text = title, style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
            Text(text = url, style = MaterialTheme.typography.bodySmall.copy(fontFamily = MaterialTheme.typography.bodySmall.fontFamily), color = colors.textTertiary)
        }
        Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = "Open link", tint = colors.textTertiary)
    }
}

@Composable
fun CreditRow(name: String, description: String, url: String) {
    val colors = rememberSanadColors()
    
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Text(text = name, style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary, modifier = Modifier.width(120.dp))
        Text(text = description, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary, modifier = Modifier.weight(1f))
        Text(text = url, style = MaterialTheme.typography.bodySmall.copy(fontFamily = MaterialTheme.typography.bodySmall.fontFamily), color = colors.textTertiary)
    }
}

data class FeatureItem(
    val icon: String,
    val title: String,
    val description: String
)

data class TechItem(
    val category: String,
    val name: String,
    val description: String
)