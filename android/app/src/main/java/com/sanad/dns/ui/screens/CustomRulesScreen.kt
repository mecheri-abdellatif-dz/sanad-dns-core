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
 * SANAD-DNS Custom Rules Screen
 * 
 * Manage custom filter rules: block, allow, redirect domains
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun CustomRulesScreen(
    modifier: Modifier = Modifier
) {
    val colors = rememberSanadColors()
    
    // Mock custom rules
    val rules = remember {
        listOf(
            CustomRule("*.doubleclick.net", RuleAction.Block, "Ad tracking", true, "2024-01-10"),
            CustomRule("analytics.example.com", RuleAction.Block, "Internal analytics", true, "2024-01-12"),
            CustomRule("internal.corp.local", RuleAction.Allow, "Corporate domain", true, "2024-01-08"),
            CustomRule("api.trusted.com", RuleAction.Allow, "Trusted API", true, "2024-01-05"),
            CustomRule("legacy.example.com", RuleAction.Redirect, "Redirect to new.domain.com", false, "2024-01-01"),
        )
    }
    
    var showAddDialog by remember { mutableStateOf(false) }
    var newPattern by remember { mutableStateOf("") }
    var newAction by remember { mutableStateOf(RuleAction.Block) }
    var newComment by remember { mutableStateOf("") }
    var newEnabled by remember { mutableStateOf(true) }
    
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
                Text("Custom Rules", style = MaterialTheme.typography.displaySmall.copy(fontWeight = FontWeight.Bold), color = colors.textPrimary)
                Text("Create custom filter rules for specific domains", style = MaterialTheme.typography.bodyMedium, color = colors.textSecondary)
            }
            
            SanadButton(
                onClick = { showAddDialog = true },
                variant = com.sanad.dns.ui.components.ButtonVariant.Filled,
                leadingIcon = { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.textOnAccent) }
            ) {
                Text("Add Rule")
            }
        }
        
        // Stats
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(16.dp)
        ) {
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Total Rules",
                value = "${rules.size}",
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.brandPrimary.copy(alpha = 0.16f), RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.brandPrimary, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
            
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Active",
                value = "${rules.count { it.enabled }}",
                variant = com.sanad.dns.ui.components.CardVariant.Success,
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.statusSuccessBg, RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.statusSuccess, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
            
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Block Rules",
                value = "${rules.count { it.action == RuleAction.Block }}",
                variant = com.sanad.dns.ui.components.CardVariant.Error,
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.statusErrorBg, RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.statusError, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
            
            SanadMetricCard(
                modifier = Modifier.weight(1f),
                title = "Allow Rules",
                value = "${rules.count { it.action == RuleAction.Allow }}",
                variant = com.sanad.dns.ui.components.CardVariant.Info,
                icon = { Box(modifier = Modifier.size(40.dp).background(colors.statusInfoBg, RoundedCornerShape(10.dp))) { Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.statusInfo, modifier = Modifier.align(Alignment.Center).size(20.dp)) } }
            )
        }
        
        // Rules List
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Elevated) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                // Table header
                Row(
                    modifier = Modifier.fillMaxWidth().padding(bottom = 8.dp),
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Pattern", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.weight(2f))
                    Text("Action", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.width(100.dp))
                    Text("Comment", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.weight(2f))
                    Text("Status", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.width(80.dp))
                    Text("Created", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.width(100.dp))
                    Text("", style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium), color = colors.textTertiary, modifier = Modifier.width(80.dp))
                }
                
                androidx.compose.foundation.lazy.LazyColumn(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(4.dp)
                ) {
                    items(rules) { rule ->
                        CustomRuleRow(rule = rule)
                    }
                }
            }
        }
        
        // Rule Syntax Help
        SanadCard(variant = com.sanad.dns.ui.components.CardVariant.Tonal) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Text("Rule Syntax", style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                Text("Use wildcards and exact matches to create powerful rules:", style = MaterialTheme.typography.bodySmall, color = colors.textSecondary)
                
                Column(
                    verticalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    SyntaxExample("example.com", "Exact match - blocks only example.com")
                    SyntaxExample("*.example.com", "Subdomain wildcard - blocks all subdomains")
                    SyntaxExample("example.*", "TLD wildcard - blocks example.com, example.net, etc.")
                    SyntaxExample("*.example.*", "Full wildcard - blocks all subdomains and TLDs")
                    SyntaxExample("||example.com^", "AdGuard style - blocks example.com and all subdomains")
                    SyntaxExample("@@||example.com^", "Exception - allows example.com (allow rule)")
                }
            }
        }
    }
    
    // Add Rule Dialog
    if (showAddDialog) {
        AlertDialog(
            onDismissRequest = { showAddDialog = false },
            confirmButton = {
                SanadButton(
                    onClick = {
                        // Add rule logic
                        showAddDialog = false
                        newPattern = ""
                        newComment = ""
                    },
                    variant = com.sanad.dns.ui.components.ButtonVariant.Filled
                ) {
                    Text("Add Rule")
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
            title = { Text("Add Custom Rule", style = MaterialTheme.typography.titleLarge, color = colors.textPrimary) },
            text = {
                Column(
                    modifier = Modifier.padding(16.dp).width(300.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp)
                ) {
                    androidx.compose.material3.OutlinedTextField(
                        value = newPattern,
                        onValueChange = { newPattern = it },
                        label = { Text("Domain Pattern (e.g., *.example.com)") },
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
                        Text("Action:", style = MaterialTheme.typography.labelMedium, color = colors.textSecondary)
                        androidx.compose.material3.Menu(
                            onClick = { }
                        ) {
                            Row(
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                SanadBadge(
                                    text = newAction.name,
                                    variant = when (newAction) {
                                        RuleAction.Block -> com.sanad.dns.ui.components.BadgeVariant.Error
                                        RuleAction.Allow -> com.sanad.dns.ui.components.BadgeVariant.Success
                                        RuleAction.Redirect -> com.sanad.dns.ui.components.BadgeVariant.Info
                                        RuleAction.Log -> com.sanad.dns.ui.components.BadgeVariant.Neutral
                                    },
                                    size = com.sanad.dns.ui.components.BadgeSize.Small
                                )
                                Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.textTertiary)
                            }
                        }
                    }
                    
                    androidx.compose.material3.OutlinedTextField(
                        value = newComment,
                        onValueChange = { newComment = it },
                        label = { Text("Comment (optional)") },
                        modifier = Modifier.fillMaxWidth(),
                        colors = androidx.compose.material3.TextFieldDefaults.textFieldColors(
                            containerColor = colors.surfaceTertiary,
                            focusedContainerColor = colors.surfaceTertiary
                        )
                    )
                    
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text("Enabled", style = MaterialTheme.typography.labelMedium, color = colors.textPrimary)
                        Switch(
                            checked = newEnabled,
                            onCheckedChange = { newEnabled = it },
                            colors = androidx.compose.material3.SwitchDefaults.colors(
                                thumbColor = colors.brandPrimary,
                                trackColor = colors.brandPrimary.copy(alpha = 0.5f)
                            )
                        )
                    }
                }
            }
        )
    }
}

@Composable
fun CustomRuleRow(rule: CustomRule) {
    val colors = rememberSanadColors()
    
    val (actionColor, actionVariant) = when (rule.action) {
        RuleAction.Block -> colors.statusError to com.sanad.dns.ui.components.BadgeVariant.Error
        RuleAction.Allow -> colors.statusSuccess to com.sanad.dns.ui.components.BadgeVariant.Success
        RuleAction.Redirect -> colors.statusInfo to com.sanad.dns.ui.components.BadgeVariant.Info
        RuleAction.Log -> colors.textTertiary to com.sanad.dns.ui.components.BadgeVariant.Neutral
    }
    
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 10.dp)
            .background(if (rule.enabled) Color.Transparent else colors.surfaceTertiary.copy(alpha = 0.5f), RoundedCornerShape(6.dp))
            .padding(horizontal = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(
            text = rule.pattern,
            style = MaterialTheme.typography.labelSmall.copy(fontFamily = MaterialTheme.typography.labelSmall.fontFamily, fontWeight = FontWeight.Medium),
            color = if (rule.enabled) colors.textPrimary else colors.textTertiary,
            modifier = Modifier.weight(2f),
            maxLines = 1,
            overflow = androidx.compose.ui.text.overflow.TextOverflow.Ellipsis
        )
        SanadBadge(text = rule.action.name, variant = actionVariant, size = com.sanad.dns.ui.components.BadgeSize.Small, modifier = Modifier.width(100.dp))
        Text(
            text = rule.comment,
            style = MaterialTheme.typography.labelSmall,
            color = if (rule.enabled) colors.textSecondary else colors.textTertiary,
            modifier = Modifier.weight(2f),
            maxLines = 1,
            overflow = androidx.compose.ui.text.overflow.TextOverflow.Ellipsis
        )
        SanadBadge(
            text = if (rule.enabled) "Active" : "Disabled",
            variant = if (rule.enabled) com.sanad.dns.ui.components.BadgeVariant.Success else com.sanad.dns.ui.components.BadgeVariant.Neutral,
            size = com.sanad.dns.ui.components.BadgeSize.Tiny,
            modifier = Modifier.width(80.dp)
        )
        Text(
            text = rule.createdDate,
            style = MaterialTheme.typography.labelSmall,
            color = colors.textTertiary,
            modifier = Modifier.width(100.dp)
        )
        Row(
            horizontalArrangement = Arrangement.spacedBy(4.dp),
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier.width(80.dp)
        ) {
            SanadButton(
                onClick = { /* Edit */ },
                variant = com.sanad.dns.ui.components.ButtonVariant.Tonal,
                modifier = Modifier.size(32.dp)
            ) {
                Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.textSecondary, modifier = Modifier.size(16.dp))
            }
            SanadButton(
                onClick = { /* Delete */ },
                variant = com.sanad.dns.ui.components.ButtonVariant.Destructive,
                modifier = Modifier.size(32.dp)
            ) {
                Icon(androidx.compose.material.icons.Icons.Filedownload, contentDescription = null, tint = colors.textInverse, modifier = Modifier.size(16.dp))
            }
        }
    }
}

@Composable
fun SyntaxExample(pattern: String, description: String) {
    val colors = rememberSanadColors()
    
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Text(
            text = pattern,
            style = MaterialTheme.typography.labelSmall.copy(fontFamily = MaterialTheme.typography.labelSmall.fontFamily),
            color = colors.brandPrimary,
            modifier = Modifier.width(140.dp)
        )
        Text(
            text = "→",
            style = MaterialTheme.typography.labelSmall,
            color = colors.textTertiary
        )
        Text(
            text = description,
            style = MaterialTheme.typography.bodySmall,
            color = colors.textSecondary
        )
    }
}

enum class RuleAction {
    Block, Allow, Redirect, Log
}

data class CustomRule(
    val pattern: String,
    val action: RuleAction,
    val comment: String,
    val enabled: Boolean,
    val createdDate: String
)