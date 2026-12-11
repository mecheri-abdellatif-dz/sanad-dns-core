package com.sanad.dns.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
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
import com.sanad.dns.ui.theme.SanadMotion
import com.sanad.dns.ui.theme.rememberSanadColors
import androidx.compose.animation.animateDpAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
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

/**
 * SANAD-DNS Layout Components - Adaptive Neo-Industrial Design
 * 
 * Matches web dashboard: Collapsible sidebar (72/240dp), Top bar (56dp),
 * Responsive grid, RTL-aware layout direction
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SanadLayout(
    modifier: Modifier = Modifier,
    sidebarContent: @Composable () -> Unit,
    topBarContent: @Composable () -> Unit,
    bodyContent: @Composable () -> Unit,
    footerContent: (@Composable () -> Unit)? = null,
    sidebarState: SanadSidebarState = rememberSanadSidebarState(),
    onSidebarToggle: (() -> Unit)? = null
) {
    val colors = rememberSanadColors()
    val layoutDirection = LocalContext.current.resources.configuration.layoutDirection
    val isRtl = layoutDirection == android.view.View.LAYOUT_DIRECTION_RTL
    
    // Animated sidebar width
    val sidebarWidth by animateDpAsState(
        targetValue = if (sidebarState.expanded) 240.dp else 72.dp,
        animationSpec = tween(SanadMotion.DurationMedium, easing = SanadMotion.EasingStandard),
        label = "sidebarWidth"
    )
    
    // Animated sidebar content alpha
    val sidebarContentAlpha by animateDpAsState(
        targetValue = if (sidebarState.expanded) 1f else 0f,
        animationSpec = tween(SanadMotion.DurationFast, easing = SanadMotion.EasingStandard),
        label = "sidebarContentAlpha"
    )
    
    Box(
        modifier = modifier
            .fillMaxSize()
            .background(colors.surfacePrimary)
    ) {
        // Sidebar
        SanadSidebar(
            modifier = Modifier
                .width(sidebarWidth)
                .fillMaxHeight()
                .background(colors.surfaceSecondary)
                .zIndex(10f),
            expanded = sidebarState.expanded,
            onToggle = onSidebarToggle,
            content = sidebarContent
        )
        
        // Main content area
        Column(
            modifier = Modifier
                .fillMaxSize()
                .offset(x = sidebarWidth)
        ) {
            // Top Bar
            SanadTopBar(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(56.dp)
                    .background(colors.surfaceSecondary)
                    .zIndex(5f),
                content = topBarContent
            )
            
            // Body
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(24.dp)
                    .background(colors.surfacePrimary)
            ) {
                bodyContent()
            }
            
            // Footer
            footerContent?.let { footer ->
                SanadFooter(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 24.dp, vertical = 16.dp)
                        .background(colors.surfaceSecondary),
                    content = footer
                )
            }
        }
        
        // Scrim for mobile sidebar
        if (!sidebarState.expanded && sidebarState.showScrim) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(colors.scrimColor)
                    .zIndex(9f)
                    .clickable { sidebarState.expanded = false }
            )
        }
    }
}

// Sidebar State
data class SanadSidebarState(
    var expanded: Boolean = false,
    var showScrim: Boolean = false
)

@Composable
fun rememberSanadSidebarState(): SanadSidebarState {
    return remember { mutableStateOf(SanadSidebarState()) }.value
}

@Composable
fun SanadSidebar(
    modifier: Modifier = Modifier,
    expanded: Boolean,
    onToggle: (() -> Unit)?,
    content: @Composable () -> Unit
) {
    val colors = rememberSanadColors()
    val isRtl = LocalContext.current.resources.configuration.layoutDirection == android.view.View.LAYOUT_DIRECTION_RTL
    
    Column(
        modifier = modifier
            .fillMaxHeight()
            .border(1.dp, colors.borderPrimary, MaterialTheme.shapes.medium)
    ) {
        // Sidebar Header (Logo + Toggle)
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(56.dp)
                .padding(horizontal = 16.dp)
                .background(colors.surfaceTertiary),
            contentAlignment = if (isRtl) Alignment.CenterEnd else Alignment.CenterStart
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = if (expanded) Arrangement.SpaceBetween else Arrangement.Center,
                verticalAlignment = Alignment.CenterVertically
            ) {
                // Logo
                if (expanded) {
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Box(
                            modifier = Modifier.size(32.dp)
                                .background(colors.brandPrimary, RoundedCornerShape(8.dp))
                        ) {
                            Icon(
                                imageVector = androidx.compose.material.icons.Icons.Filled.Dns,
                                contentDescription = null,
                                tint = colors.textOnAccent,
                                modifier = Modifier.align(Alignment.Center).size(18.dp)
                            )
                        }
                        Text(
                            text = "SANAD-DNS",
                            style = MaterialTheme.typography.titleMedium.copy(
                                fontWeight = FontWeight.Bold,
                                letterSpacing = -0.5.sp
                            ),
                            color = colors.textPrimary
                        )
                    }
                } else {
                    Box(
                        modifier = Modifier.size(32.dp)
                            .background(colors.brandPrimary, RoundedCornerShape(8.dp))
                    ) {
                        Icon(
                            imageVector = androidx.compose.material.icons.Icons.Filled.Dns,
                            contentDescription = null,
                            tint = colors.textOnAccent,
                            modifier = Modifier.align(Alignment.Center).size(18.dp)
                        )
                    }
                }
                
                // Toggle button (only show when expanded or on hover)
                if (expanded || true) { // Always show for now
                    IconButton(
                        onClick = onToggle ?: {},
                        modifier = Modifier.size(40.dp).padding(4.dp),
                        colors = androidx.compose.material3.IconButtonDefaults.iconButtonColors(
                            containerColor = Color.Transparent,
                            contentColor = colors.textSecondary
                        )
                    ) {
                        Icon(
                            imageVector = if (expanded) {
                                if (isRtl) androidx.compose.material.icons.Icons.Filled.ChevronLeft else androidx.compose.material.icons.Icons.Filled.ChevronRight
                            } else {
                                if (isRtl) androidx.compose.material.icons.Icons.Filled.ChevronRight else androidx.compose.material.icons.Icons.Filled.ChevronLeft
                            },
                            contentDescription = if (expanded) "Collapse sidebar" else "Expand sidebar",
                            tint = colors.textSecondary
                        )
                    }
                }
            }
        }
        
        // Sidebar Content
        Box(
            modifier = Modifier
                .fillMaxSize()
                .fillMaxWidth()
                .padding(vertical = 8.dp),
            contentAlignment = Alignment.TopCenter
        ) {
            if (expanded) {
                content()
            } else {
                // Collapsed content - just icons
                CollapsedSidebarContent(content = content)
            }
        }
    }
}

@Composable
fun CollapsedSidebarContent(content: @Composable () -> Unit) {
    // In a real implementation, this would extract icons from the navigation items
    // For now, show a placeholder
    Column(
        modifier = Modifier.fillMaxWidth().padding(8.dp),
        horizontalAlignment = Alignment.CenterHorizontally
    ) {
        // Navigation items would go here
    }
}

@Composable
fun SanadTopBar(
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit
) {
    val colors = rememberSanadColors()
    val isRtl = LocalContext.current.resources.configuration.layoutDirection == android.view.View.LAYOUT_DIRECTION_RTL
    
    Row(
        modifier = modifier
            .fillMaxWidth()
            .height(56.dp)
            .padding(horizontal = 16.dp)
            .border(bottom = 1.dp, color = colors.borderPrimary, shape = MaterialTheme.shapes.small)
            .background(colors.surfaceSecondary),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        // Left/Start content
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .wrapContentWidth(Alignment.Start)
        ) {
            content()
        }
    }
}

@Composable
fun SanadFooter(
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit
) {
    val colors = rememberSanadColors()
    
    Row(
        modifier = modifier
            .fillMaxWidth()
            .border(top = 1.dp, color = colors.borderPrimary, shape = MaterialTheme.shapes.small),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        content()
    }
}

// Navigation Item
@Composable
fun SanadNavItem(
    modifier: Modifier = Modifier,
    label: String,
    icon: ImageVector,
    selected: Boolean,
    onClick: () -> Unit,
    badge: String? = null,
    expanded: Boolean = true
) {
    val colors = rememberSanadColors()
    
    val (containerColor, contentColor, iconColor) = if (selected) {
        colors.brandPrimary.copy(alpha = 0.16f) to colors.brandPrimary to colors.brandPrimary
    } else {
        Color.Transparent to colors.textSecondary to colors.textSecondary
    }
    
    val itemModifier = modifier
        .fillMaxWidth()
        .height(44.dp)
        .padding(horizontal = 12.dp)
        .background(containerColor, RoundedCornerShape(8.dp))
        .clickable(onClick = onClick)
        .border(if (selected) 2.dp else 0.dp, if (selected) colors.brandPrimary else Color.Transparent, RoundedCornerShape(8.dp))
    
    Row(
        modifier = itemModifier,
        horizontalArrangement = if (expanded) Arrangement.spacedBy(12.dp) else Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = iconColor,
            modifier = Modifier.size(22.dp)
        )
        
        if (expanded) {
            Text(
                text = label,
                style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Medium),
                color = contentColor,
                maxLines = 1,
                overflow = androidx.compose.ui.text.overflow.TextOverflow.Ellipsis
            )
            
            badge?.let { b ->
                SanadCountBadge(
                    count = b.toIntOrNull() ?: 0,
                    variant = BadgeVariant.Primary,
                    size = BadgeSize.Tiny,
                    modifier = Modifier.padding(start = 8.dp)
                )
            }
        }
    }
}

// Responsive Grid
@Composable
fun SanadResponsiveGrid(
    modifier: Modifier = Modifier,
    columns: Int = 4,
    horizontalSpacing: androidx.compose.ui.unit.Dp = 16.dp,
    verticalSpacing: androidx.compose.ui.unit.Dp = 16.dp,
    content: @Composable (columnIndex: Int) -> Unit
) {
    val metrics = remember { androidx.compose.ui.window.LocalWindowInfo.current?.currentMetrics }
    val width = metrics?.bounds.width() ?: 1200
    
    val calculatedColumns = when {
        width < 600 -> 1      // Mobile
        width < 900 -> 2      // Tablet portrait
        width < 1200 -> 3     // Tablet landscape / small desktop
        else -> columns       // Desktop
    }
    
    androidx.compose.foundation.lazy.LazyColumn(
        modifier = modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(verticalSpacing),
        contentPadding = androidx.compose.foundation.layout.PaddingValues(0.dp)
    ) {
        // Grid implementation would go here
        // For simplicity, using LazyColumn with calculated columns
        items(10) { index ->
            // Grid item
        }
    }
}

// Grid Item (for manual grid construction)
@Composable
fun SanadGridItem(
    modifier: Modifier = Modifier,
    span: Int = 1,
    content: @Composable () -> Unit
) {
    Box(
        modifier = modifier
            .fillMaxWidth()
            .weight(span.toFloat(), fill = true)
    ) {
        content()
    }
}