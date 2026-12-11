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
 * SANAD-DNS Parental Control Screen
 * 
 * Content filtering, safe search, scheduling, and device profiles
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ParentalControlScreen(
    modifier: Modifier = Modifier
) {
    val colors = rememberSanadColors()
    
    // State
    var parentalEnabled by remember { mutableStateOf(false) }
    var safeSearchEnabled by remember { mutableStateOf(false) }
    var enforceGoogle by remember { mutableStateOf(false) }
    var enforceBing by remember { mutableStateOf(false) }
    var enforceYouTube by remember { mutableStateOf(false) }
    var enforceDuckDuckGo by remember { mutableStateOf(false) }
    
    // Blocked categories
    val categories = remember {
        listOf(
            CategoryItem("Adult Content", "porn, adult, xxx", true, colors.statusError),
            CategoryItem("Gambling", "casino, betting, lottery", false, colors.statusCritical),
            CategoryItem("Social Media", "facebook, instagram, tiktok", false, colors.brandSecondary),
            CategoryItem("Video Streaming", "youtube, netflix, twitch", false, colors.brandTertiary),
            CategoryItem("Gaming", "steam, epic, roblox", false, colors.statusSuccess),
            CategoryItem("File Sharing", "torrent, p2p, download", false, colors.statusWarning),
            CategoryItem("Malware/Phishing", "malicious, phishing, scam", true, colors.statusError),
            CategoryItem("Cryptocurrency", "mining, wallet, exchange", false, colors.brandPrimary),
        )
    }
    
    // Device profiles
    val profiles = remember {
        listOf(
            DeviceProfile("Kids' iPad", "192.168.1.50", "Child", true, listOf("Adult Content", "Gambling", "Social Media")),
            DeviceProfile("Living Room TV", "192.168.1.100", "Teen", true, listOf("Adult Content", "Gambling")),
            DeviceProfile("Guest Network", "192.168.2.0/24", "Guest", false, emptyList()),
        )
    }
    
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
                Text("Parental Control", style = MaterialTheme.typography.displaySmall.copy(fontWeight = FontWeight.Bold), color = colors.textPrimary)
                Text("Content filtering and safe browsing for families", style = MaterialTheme.typography.bodyMedium, color = colors.textSecondary)
            }
            
            Switch(
                checked = parentalEnabled,
                onCheckedChange = { parentalEnabled = it },
                colors = androidx.compose.material3.SwitchDefaults.colors(
                    thumbColor = colors.brandPrimary,
                    trackColor = colors.brandPrimary.copy(alpha = 0.5f)
                )
            )
        }
        
        if (!parentalEnabled) {
            SanadCard(
                variant = com.sanad.dns.ui.components.CardVariant.Info,
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        verticalAlignment = Alignment.Top
                    ) {
                        Box(
                            modifier = Modifier.size(40.dp)
                                .background(colors.statusInfoBg, RoundedCornerShape(8.dp))
                        ) {
                            Icon(
                                imageVector = androidx.compose.material.icons.Icons.Filedownload,
                                contentDescription = null,
                                tint = colors.statusInfo,
                                modifier = Modifier.align(Alignment.Center).size(20.dp)
                            )
                        }
                        Column(
                            verticalArrangement = Arrangement.spacedBy(4.dp)
                        ) {
                            Text("Parental Control is disabled", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                            Text("Enable to configure content filtering, safe search enforcement, and device-specific profiles.", style = MaterialTheme.typography.bodyMedium, color = colors.textSecondary)
                        }
                    }
                    SanadButton(
                        onClick = { parentalEnabled = true },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Filled
                    ) {
                        Text("Enable Parental Control")
                    }
                }
            }
            return@Column
        }
        
        // Safe Search Section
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
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Box(
                            modifier = Modifier.size(40.dp)
                                .background(colors.brandTertiary.copy(alpha = 0.16f), RoundedCornerShape(8.dp))
                        ) {
                            Icon(
                                imageVector = androidx.compose.material.icons.Icons.Filedownload,
                                contentDescription = null,
                                tint = colors.brandTertiary,
                                modifier = Modifier.align(Alignment.Center).size(20.dp)
                            )
                        }
                        Column {
                            Text("Safe Search Enforcement", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                            Text("Force safe search on major search engines", style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
                        }
                    }
                    Switch(
                        checked = safeSearchEnabled,
                        onCheckedChange = { safeSearchEnabled = it },
                        colors = androidx.compose.material3.SwitchDefaults.colors(
                            thumbColor = colors.brandTertiary,
                            trackColor = colors.brandTertiary.copy(alpha = 0.5f)
                        )
                    )
                }
                
                if (safeSearchEnabled) {
                    androidx.compose.foundation.lazy.LazyColumn(
                        modifier = Modifier.fillMaxWidth(),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        items(listOf(
                            SafeSearchItem("Google", "google.com", enforceGoogle, colors.brandSecondary),
                            SafeSearchItem("Bing", "bing.com", enforceBing, colors.brandPrimary),
                            SafeSearchItem("YouTube", "youtube.com", enforceYouTube, colors.statusError),
                            SafeSearchItem("DuckDuckGo", "duckduckgo.com", enforceDuckDuckGo, colors.statusSuccess),
                        )) { item ->
                            SafeSearchRow(item = item)
                        }
                    }
                }
            }
        }
        
        // Blocked Categories
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                Text("Blocked Categories", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                Text("Select categories to block across all devices", style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
                
                androidx.compose.foundation.lazy.LazyColumn(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    items(categories) { category ->
                        CategoryRow(category = category)
                    }
                }
            }
        }
        
        // Device Profiles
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
                    Text("Device Profiles", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                    SanadButton(
                        onClick = { /* Add profile */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                    ) {
                        Text("Add Device")
                    }
                }
                
                androidx.compose.foundation.lazy.LazyColumn(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    items(profiles) { profile ->
                        DeviceProfileRow(profile = profile)
                    }
                }
            }
        }
        
        // Schedules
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
                    Text("Schedules", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                    SanadButton(
                        onClick = { /* Add schedule */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                    ) {
                        Text("Add Schedule")
                    }
                }
                
                ScheduleRow("Bedtime", "22:00 - 07:00", "Kids' Devices", true)
                ScheduleRow("Homework Time", "16:00 - 18:00", "Kids' Devices", true)
                ScheduleRow("Weekend Limits", "08:00 - 20:00", "All Devices", false)
            }
        }
    }
}

@Composable
fun SafeSearchRow(item: SafeSearchItem) {
    val colors = rememberSanadColors()
    var checked by remember { mutableStateOf(item.enabled) }
    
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
                    .background(item.color.copy(alpha = 0.16f), RoundedCornerShape(8.dp))
            ) {
                Icon(
                    imageVector = androidx.compose.material.icons.Icons.Filedownload,
                    contentDescription = null,
                    tint = item.color,
                    modifier = Modifier.align(Alignment.Center).size(20.dp)
                )
            }
            Column(
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Text(text = item.name, style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
                Text(text = item.domain, style = MaterialTheme.typography.bodySmall.copy(fontFamily = MaterialTheme.typography.bodySmall.fontFamily), color = colors.textTertiary)
            }
        }
        Switch(
            checked = checked,
            onCheckedChange = { checked = it },
            colors = androidx.compose.material3.SwitchDefaults.colors(
                thumbColor = item.color,
                trackColor = item.color.copy(alpha = 0.5f)
            )
        )
    }
}

@Composable
fun CategoryRow(category: CategoryItem) {
    val colors = rememberSanadColors()
    var checked by remember { mutableStateOf(category.enabled) }
    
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
                    .background(category.color.copy(alpha = 0.16f), RoundedCornerShape(8.dp))
            ) {
                Icon(
                    imageVector = androidx.compose.material.icons.Icons.Filedownload,
                    contentDescription = null,
                    tint = category.color,
                    modifier = Modifier.align(Alignment.Center).size(20.dp)
                )
            }
            Column(
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Text(text = category.name, style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
                Text(text = category.keywords, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
            }
        }
        Switch(
            checked = checked,
            onCheckedChange = { checked = it },
            colors = androidx.compose.material3.SwitchDefaults.colors(
                thumbColor = category.color,
                trackColor = category.color.copy(alpha = 0.5f)
            )
        )
    }
}

@Composable
fun DeviceProfileRow(profile: DeviceProfile) {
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
            Box(
                modifier = Modifier.size(48.dp)
                    .background(colors.brandPrimary.copy(alpha = 0.16f), RoundedCornerShape(10.dp))
            ) {
                Icon(
                    imageVector = androidx.compose.material.icons.Icons.Filedownload,
                    contentDescription = null,
                    tint = colors.brandPrimary,
                    modifier = Modifier.align(Alignment.Center).size(24.dp)
                )
            }
            Column(
                verticalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(text = profile.name, style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
                    SanadBadge(text = profile.profileType, variant = com.sanad.dns.ui.components.BadgeVariant.Primary, size = com.sanad.dns.ui.components.BadgeSize.Tiny)
                }
                Row(
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(text = profile.ipRange, style = MaterialTheme.typography.bodySmall.copy(fontFamily = MaterialTheme.typography.bodySmall.fontFamily), color = colors.textTertiary)
                    Text(text = "${profile.blockedCategories.size} categories", style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
                }
            }
        }
        
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            SanadStatusIndicator(
                state = if (profile.enabled) com.sanad.dns.ui.components.IndicatorState.Active else com.sanad.dns.ui.components.IndicatorState.Inactive,
                size = com.sanad.dns.ui.components.IndicatorSize.Small
            )
            SanadButton(
                onClick = { /* Edit */ },
                variant = com.sanad.dns.ui.components.ButtonVariant.Tonal
            ) {
                Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.textSecondary)
            }
        }
    }
}

@Composable
fun ScheduleRow(name: String, time: String, devices: String, enabled: Boolean) {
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
                    .background(colors.brandTertiary.copy(alpha = 0.16f), RoundedCornerShape(8.dp))
            ) {
                Icon(
                    imageVector = androidx.compose.material.icons.Icons.Filedownload,
                    contentDescription = null,
                    tint = colors.brandTertiary,
                    modifier = Modifier.align(Alignment.Center).size(20.dp)
                )
            }
            Column(
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Text(text = name, style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
                Row(
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(text = time, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
                    Text(text = devices, style = MaterialTheme.typography.bodySmall, color = colors.textTertiary)
                }
            }
        }
        Switch(
            checked = checked,
            onCheckedChange = { checked = it },
            colors = androidx.compose.material3.SwitchDefaults.colors(
                thumbColor = colors.brandTertiary,
                trackColor = colors.brandTertiary.copy(alpha = 0.5f)
            )
        )
    }
}

data class CategoryItem(
    val name: String,
    val keywords: String,
    val enabled: Boolean,
    val color: Color
)

data class SafeSearchItem(
    val name: String,
    val domain: String,
    val enabled: Boolean,
    val color: Color
)

data class DeviceProfile(
    val name: String,
    val ipRange: String,
    val profileType: String,
    val enabled: Boolean,
    val blockedCategories: List<String>
)