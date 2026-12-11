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
 * SANAD-DNS Filter Lists Screen
 * 
 * Manage blocklists, allowlists, and filter list updates
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FilterListsScreen(
    modifier: Modifier = Modifier
) {
    val colors = rememberSanadColors()
    
    // Mock filter lists data
    val filterLists = remember {
        listOf(
            FilterListItem("OISD", "https://raw.githubusercontent.com/oisd/oisd/main/hosts", "hosts", true, "2.1M domains", "2h ago", true),
            FilterListItem("AdGuard DNS", "https://adguardteam.github.io/AdGuardSDNSFilter/Filters/filter.txt", "adguard", true, "85K rules", "4h ago", true),
            FilterListItem("HaGeZi", "https://hagezi.github.io/dns-blocklists/wildcard/pro.txt", "hosts", false, "1.5M domains", "Never", false),
            FilterListItem("StevenBlack", "https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts", "hosts", true, "50K domains", "1h ago", true),
            FilterListItem("AnudeepND", "https://raw.githubusercontent.com/anudeepND/blacklist/master/adservers.txt", "adguard", false, "25K domains", "6h ago", false),
        )
    }
    
    var showAddDialog by remember { mutableStateOf(false) }
    var newListUrl by remember { mutableStateOf("") }
    var newListName by remember { mutableStateOf("") }
    var newListFormat by remember { mutableStateOf("hosts") }
    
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
                Text("Filter Lists", style = MaterialTheme.typography.displaySmall.copy(fontWeight = FontWeight.Bold), color = colors.textPrimary)
                Text("Manage blocklists and allowlists", style = MaterialTheme.typography.bodyMedium, color = colors.textSecondary)
            }
            
            SanadButton(
                onClick = { showAddDialog = true },
                variant = com.sanad.dns.ui.components.ButtonVariant.Filled,
                leadingIcon = { Icon(androidx.compose.material.icons.Icons.Filled.Add, contentDescription = null, tint = colors.textOnAccent) }
            ) {
                Text("Add List")
            }
        }
        
        // Stats Summary
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(16.dp)
        ) {
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Active Lists",
                value = "${filterLists.count { it.enabled }}",
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.brandPrimary.copy(alpha = 0.16f), RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.brandPrimary, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
            
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Total Rules",
                value = "2.3M",
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.statusInfoBg, RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.statusInfo, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
            
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Last Update",
                value = "2h ago",
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.statusSuccessBg, RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.statusSuccess, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
            
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Auto Update",
                value = "Every 24h",
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.statusWarningBg, RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.statusWarning, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
        }
        
        // Filter Lists
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                // Header row
                Row(
                    modifier = Modifier.fillMaxWidth().padding(bottom = 8.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Blocklists", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                    SanadButton(
                        onClick = { /* Update all */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                    ) {
                        Text("Update All")
                    }
                }
                
                // List items
                androidx.compose.foundation.lazy.LazyColumn(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    items(filterLists) { list ->
                        FilterListItemRow(list = list)
                    }
                }
            }
        }
        
        // Allowlists
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(bottom = 8.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Allowlists", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                    SanadButton(
                        onClick = { /* Add allowlist */ },
                        variant = com.sanad.dns.ui.components.ButtonVariant.Outlined
                    ) {
                        Text("Add Domain")
                    }
                }
                
                // Allowlist items (mock)
                androidx.compose.foundation.lazy.LazyColumn(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    items(listOf(
                        AllowlistItem("example.com", "Corporate domain", true),
                        AllowlistItem("internal.company.local", "Internal network", true),
                        AllowlistItem("api.trusted-service.com", "Trusted API", false),
                    )) { item ->
                        AllowlistItemRow(item = item)
                    }
                }
            }
        }
    }
    
    // Add List Dialog
    if (showAddDialog) {
        AlertDialog(
            onDismissRequest = { showAddDialog = false },
            confirmButton = {
                SanadButton(
                    onClick = {
                        // Add list logic
                        showAddDialog = false
                        newListUrl = ""
                        newListName = ""
                    },
                    variant = com.sanad.dns.ui.components.ButtonVariant.Filled
                ) {
                    Text("Add")
                }
            },
            dismissButton = {
                SanadButton(
                    onClick = { showAddDialog = false },
                    variant = com.sanad.dns.ui.components.ButtonVariant.Text
                ) {
                    Text("Cancel")
                }
            },
            title = { Text("Add Filter List", style = MaterialTheme.typography.titleLarge, color = colors.textPrimary) },
            text = {
                Column(
                    modifier = Modifier.padding(16.dp).width(300.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp)
                ) {
                    androidx.compose.material3.OutlinedTextField(
                        value = newListName,
                        onValueChange = { newListName = it },
                        label = { Text("List Name") },
                        modifier = Modifier.fillMaxWidth(),
                        colors = androidx.compose.material3.TextFieldDefaults.textFieldColors(
                            containerColor = colors.surfaceTertiary,
                            focusedContainerColor = colors.surfaceTertiary
                        )
                    )
                    androidx.compose.material3.OutlinedTextField(
                        value = newListUrl,
                        onValueChange = { newListUrl = it },
                        label = { Text("URL") },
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
                        Text("Format:", style = MaterialTheme.typography.labelMedium, color = colors.textSecondary)
                        androidx.compose.material3.Menu(
                            onClick = { /* Show format picker */ }
                        ) {
                            Text(newListFormat)
                        }
                    }
                }
            }
        )
    }
}

@Composable
fun FilterListItemRow(list: FilterListItem) {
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
            // Status indicator
            SanadStatusIndicator(
                state = if (list.enabled) com.sanad.dns.ui.components.IndicatorState.Active else com.sanad.dns.ui.components.IndicatorState.Inactive,
                size = com.sanad.dns.ui.components.IndicatorSize.Medium,
                label = if (list.enabled) "Enabled" else "Disabled"
            )
            
            // List info
            Column(
                verticalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(text = list.name, style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary)
                    SanadBadge(text = list.format.uppercase(), variant = com.sanad.dns.ui.components.BadgeVariant.Neutral, size = com.sanad.dns.ui.components.BadgeSize.Tiny)
                }
                Row(
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(text = list.ruleCount, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
                    Text(text = "Updated ${list.lastUpdated}", style = MaterialTheme.typography.bodySmall, color = colors.textTertiary)
                    Text(text = list.url, style = MaterialTheme.typography.bodySmall.copy(fontFamily = MaterialTheme.typography.bodySmall.fontFamily), color = colors.textTertiary, maxLines = 1, overflow = androidx.compose.ui.text.overflow.TextOverflow.Ellipsis)
                }
            }
        }
        
        // Actions
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            SanadButton(
                onClick = { /* Update */ },
                variant = com.sanad.dns.ui.components.ButtonVariant.Outlined,
                modifier = Modifier.padding(end = 8.dp)
            ) {
                Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.brandPrimary)
                Text("Update")
            }
            
            SanadButton(
                onClick = { /* Toggle */ },
                variant = com.sanad.dns.ui.components.ButtonVariant.Tonal
            ) {
                Icon(
                    imageVector = if (list.enabled) androidx.compose.material.icons.Icons.Filled.ToggleOn else androidx.compose.material.icons.Icons.Filled.ToggleOff,
                    contentDescription = null,
                    tint = if (list.enabled) colors.brandPrimary else colors.textTertiary
                )
            }
            
            SanadButton(
                onClick = { /* Delete */ },
                variant = com.sanad.dns.ui.components.ButtonVariant.Destructive
            ) {
                Icon(androidx.compose.material.icons.Icons.Filled.Delete, contentDescription = null, tint = colors.textInverse)
            }
        }
    }
}

@Composable
fun AllowlistItemRow(item: AllowlistItem) {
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
                modifier = Modifier.size(40.dp)
                    .background(if (item.enabled) colors.statusSuccessBg else colors.surfaceQuaternary, RoundedCornerShape(8.dp))
            ) {
                Icon(
                    imageVector = if (item.enabled) androidx.compose.material.icons.Icons.Filedownload else androidx.compose.material.icons.Icons.Filedownload,
                    contentDescription = null,
                    tint = if (item.enabled) colors.statusSuccess else colors.textTertiary,
                    modifier = Modifier.align(Alignment.Center).size(20.dp)
                )
            }
            
            Column(
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Text(text = item.domain, style = MaterialTheme.typography.labelMedium.copy(fontFamily = MaterialTheme.typography.labelMedium.fontFamily, fontWeight = FontWeight.Medium), color = colors.textPrimary)
                Text(text = item.comment, style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
            }
        }
        
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            SanadButton(
                onClick = { /* Toggle */ },
                variant = com.sanad.dns.ui.components.ButtonVariant.Tonal
            ) {
                Icon(
                    imageVector = if (item.enabled) androidx.compose.material.icons.Icons.Filled.Check else androidx.compose.material.icons.Icons.Filled.Close,
                    contentDescription = null,
                    tint = if (item.enabled) colors.statusSuccess else colors.statusError
                )
            }
            SanadButton(
                onClick = { /* Delete */ },
                variant = com.sanad.dns.ui.components.ButtonVariant.Destructive
            ) {
                Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.textInverse)
            }
        }
    }
}

data class FilterListItem(
    val name: String,
    val url: String,
    val format: String,
    val enabled: Boolean,
    val ruleCount: String,
    val lastUpdated: String,
    val autoUpdate: Boolean
)

data class AllowlistItem(
    val domain: String,
    val comment: String,
    val enabled: Boolean
)