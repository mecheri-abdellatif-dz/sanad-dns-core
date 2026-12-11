package com.sanad.dns.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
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
import com.sanad.dns.ui.theme.rememberSanadColors
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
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
 * SANAD-DNS Badge & Status Components - Adaptive Neo-Industrial Design
 * 
 * Badges: 2dp radius, tight padding, semantic colors
 * Status Indicators: Dot + label, pulse animation for live states
 */

@Composable
fun SanadBadge(
    modifier: Modifier = Modifier,
    text: String,
    variant: BadgeVariant = BadgeVariant.Neutral,
    leadingIcon: (@Composable () -> Unit)? = null,
    trailingIcon: (@Composable () -> Unit)? = null,
    size: BadgeSize = BadgeSize.Medium,
    onClick: (() -> Unit)? = null
) {
    val colors = rememberSanadColors()
    
    val (bgColor, textColor, borderColor) = when (variant) {
        BadgeVariant.Neutral -> colors.surfaceQuaternary to colors.textSecondary to Color.Transparent
        BadgeVariant.Primary -> colors.brandPrimary.copy(alpha = 0.16f) to colors.brandPrimary to colors.borderAccent.copy(alpha = 0.3f)
        BadgeVariant.Success -> colors.statusSuccessBg to colors.statusSuccess to colors.statusSuccess.copy(alpha = 0.3f)
        BadgeVariant.Warning -> colors.statusWarningBg to colors.statusWarning to colors.statusWarning.copy(alpha = 0.3f)
        BadgeVariant.Error -> colors.statusErrorBg to colors.statusError to colors.statusError.copy(alpha = 0.3f)
        BadgeVariant.Info -> colors.statusInfoBg to colors.statusInfo to colors.statusInfo.copy(alpha = 0.3f)
        BadgeVariant.Critical -> colors.statusCriticalBg to colors.statusCritical to colors.statusCritical.copy(alpha = 0.3f)
        BadgeVariant.Outline -> Color.Transparent to colors.textSecondary to colors.borderPrimary
    }
    
    val (hPadding, vPadding, textStyle, iconSize, gap, radius) = when (size) {
        BadgeSize.Small -> 6.dp to 2.dp to MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium) to 10.dp to 4.dp to 2.dp
        BadgeSize.Medium -> 8.dp to 4.dp to MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Medium) to 12.dp to 6.dp to 2.dp
        BadgeSize.Large -> 12.dp to 6.dp to MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Medium) to 14.dp to 8.dp to 4.dp
    }
    
    val badgeModifier = modifier
        .padding(horizontal = hPadding, vertical = vPadding)
        .background(bgColor, RoundedCornerShape(radius))
        .border(if (borderColor != Color.Transparent) 1.dp else 0.dp, borderColor, RoundedCornerShape(radius))
    
    val clickableModifier = if (onClick != null) badgeModifier
        .fillMaxWidth()
        .clickable(onClick = onClick) else badgeModifier
    
    Row(
        modifier = clickableModifier,
        horizontalArrangement = Arrangement.spacedBy(gap),
        verticalAlignment = Alignment.CenterVertically
    ) {
        leadingIcon?.invoke()
        Text(
            text = text,
            style = textStyle,
            color = textColor,
            maxLines = 1,
            overflow = androidx.compose.ui.text.overflow.TextOverflow.Ellipsis
        )
        trailingIcon?.invoke()
    }
}

enum class BadgeVariant {
    Neutral,    // Gray - default
    Primary,    // Brand - primary actions
    Success,    // Green - allowed, healthy
    Warning,    // Amber - cached, pending
    Error,      // Red - blocked, critical
    Info,       // Blue - DoH, DoT, info
    Critical,   // Orange - critical issues
    Outline     // Transparent with border
}

enum class BadgeSize {
    Small, Medium, Large
}

// Status Indicator Dot
@Composable
fun SanadStatusIndicator(
    modifier: Modifier = Modifier,
    state: IndicatorState,
    size: IndicatorSize = IndicatorSize.Medium,
    showPulse: Boolean = false,
    label: String? = null,
    labelStyle: androidx.compose.ui.text.TextStyle = MaterialTheme.typography.labelMedium
) {
    val colors = rememberSanadColors()
    
    val (dotColor, pulseColor) = when (state) {
        IndicatorState.Active -> colors.statusSuccess to colors.statusSuccess
        IndicatorState.Warning -> colors.statusWarning to colors.statusWarning
        IndicatorState.Error -> colors.statusError to colors.statusError
        IndicatorState.Inactive -> colors.textTertiary to colors.textTertiary
        IndicatorState.Unknown -> colors.textTertiary to colors.textTertiary
        IndicatorState.Loading -> colors.statusInfo to colors.statusInfo
    }
    
    val (dotSize, pulseSize, labelGap) = when (size) {
        IndicatorSize.Tiny -> 6.dp to 18.dp to 4.dp
        IndicatorSize.Small -> 8.dp to 24.dp to 6.dp
        IndicatorSize.Medium -> 10.dp to 30.dp to 8.dp
        IndicatorSize.Large -> 14.dp to 42.dp to 10.dp
    }
    
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(labelGap),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Box(
            modifier = Modifier.size(dotSize)
        ) {
            // Pulse animation for active/loading states
            if (showPulse && (state == IndicatorState.Active || state == IndicatorState.Loading)) {
                androidx.compose.animation.animateFloatAsState(
                    targetValue = 1f,
                    animationSpec = androidx.compose.animation.core.infiniteRepeatable(
                        animation = androidx.compose.animation.core.tween(1500, delayMillis = 0),
                        repeatMode = androidx.compose.animation.core.RepeatMode.Restart
                    ),
                    label = "pulse"
                ).let { pulse ->
                    Box(
                        modifier = Modifier
                            .size(pulseSize)
                            .graphicsLayer {
                                scaleX = pulse.value
                                scaleY = pulse.value
                                alpha = 1f - pulse.value
                            }
                            .background(pulseColor.copy(alpha = 0.3f), RoundedCornerShape(9999.dp))
                    )
                }
            }
            
            // Main dot
            Box(
                modifier = Modifier
                    .size(dotSize)
                    .background(dotColor, RoundedCornerShape(9999.dp))
                    .align(Alignment.Center)
            )
        }
        
        label?.let { lbl ->
            Text(
                text = lbl,
                style = labelStyle,
                color = colors.textPrimary
            )
        }
    }
}

enum class IndicatorState {
    Active,     // Green - running, healthy
    Warning,    // Amber - degraded, cached
    Error,      // Red - stopped, blocked
    Inactive,   // Gray - stopped, disabled
    Unknown,    // Gray - unknown state
    Loading     // Blue - starting, syncing
}

enum class IndicatorSize {
    Tiny, Small, Medium, Large
}

// Protocol Badge (UDP, TCP, DoH, DoT, DoQ)
@Composable
fun SanadProtocolBadge(
    protocol: DnsProtocol,
    modifier: Modifier = Modifier,
    size: BadgeSize = BadgeSize.Small
) {
    val (text, variant, icon) = when (protocol) {
        DnsProtocol.UDP -> "UDP" to BadgeVariant.Neutral to androidx.compose.material.icons.Icons.Filled.Wifi
        DnsProtocol.TCP -> "TCP" to BadgeVariant.Primary to androidx.compose.material.icons.Icons.Filled.Wifi
        DnsProtocol.DOH -> "DoH" to BadgeVariant.Info to androidx.compose.material.icons.Icons.Filled.Cloud
        DnsProtocol.DOT -> "DoT" to BadgeVariant.Success to androidx.compose.material.icons.Icons.Filled.Lock
        DnsProtocol.DOQ -> "DoQ" to BadgeVariant.Primary to androidx.compose.material.icons.Icons.Filled.Speed
    }
    
    SanadBadge(
        modifier = modifier,
        text = text,
        variant = variant,
        size = size,
        leadingIcon = { Icon(imageVector = icon, contentDescription = null, tint = rememberSanadColors().textPrimary, modifier = Modifier.size(when (size) { BadgeSize.Small -> 10.dp; BadgeSize.Medium -> 12.dp; BadgeSize.Large -> 14.dp })) }
    )
}

enum class DnsProtocol {
    UDP, TCP, DOH, DOT, DOQ
}

// Filter Action Badge
@Composable
fun SanadFilterActionBadge(
    action: FilterAction,
    modifier: Modifier = Modifier,
    size: BadgeSize = BadgeSize.Small
) {
    val (text, variant) = when (action) {
        FilterAction.Allow -> "Allow" to BadgeVariant.Success
        FilterAction.Block -> "Block" to BadgeVariant.Error
        FilterAction.Redirect -> "Redirect" to BadgeVariant.Info
        FilterAction.Log -> "Log" to BadgeVariant.Neutral
    }
    
    SanadBadge(modifier = modifier, text = text, variant = variant, size = size)
}

enum class FilterAction {
    Allow, Block, Redirect, Log
}

// Count Badge (for notifications, counts)
@Composable
fun SanadCountBadge(
    count: Int,
    modifier: Modifier = Modifier,
    maxCount: Int = 99,
    variant: BadgeVariant = BadgeVariant.Error,
    size: BadgeSize = BadgeSize.Tiny
) {
    val displayText = if (count > maxCount) "$maxCount+" else count.toString()
    
    SanadBadge(
        modifier = modifier
            .minimumWidth(when (size) { BadgeSize.Tiny -> 16.dp; BadgeSize.Small -> 18.dp; BadgeSize.Medium -> 20.dp; BadgeSize.Large -> 24.dp })
            .padding(horizontal = when (size) { BadgeSize.Tiny -> 4.dp; BadgeSize.Small -> 5.dp; BadgeSize.Medium -> 6.dp; BadgeSize.Large -> 8.dp })
            .padding(vertical = when (size) { BadgeSize.Tiny -> 0.dp; BadgeSize.Small -> 1.dp; BadgeSize.Medium -> 2.dp; BadgeSize.Large -> 4.dp }),
        text = displayText,
        variant = variant,
        size = size
    )
}

// Chip (selectable/filterable)
@Composable
fun SanadChip(
    modifier: Modifier = Modifier,
    label: String,
    selected: Boolean,
    onClick: (Boolean) -> Unit,
    leadingIcon: (@Composable () -> Unit)? = null,
    trailingIcon: (@Composable () -> Unit)? = null,
    variant: ChipVariant = ChipVariant.Standard
) {
    val colors = rememberSanadColors()
    
    val (containerColor, contentColor, borderColor) = when (variant) {
        ChipVariant.Standard -> {
            if (selected) colors.brandPrimary.copy(alpha = 0.16f) to colors.brandPrimary to colors.brandPrimary
            else colors.surfaceQuaternary to colors.textSecondary to colors.borderPrimary
        }
        ChipVariant.Filter -> {
            if (selected) colors.brandPrimary to colors.textOnAccent to colors.brandPrimary
            else colors.surfaceTertiary to colors.textPrimary to colors.borderPrimary
        }
        ChipVariant.Input -> {
            if (selected) colors.statusSuccessBg to colors.statusSuccess to colors.statusSuccess
            else colors.surfaceQuaternary to colors.textSecondary to colors.borderPrimary
        }
    }
    
    val interactionSource = androidx.compose.foundation.interaction.MutableInteractionSource()
    
    androidx.compose.material3.FilterChip(
        modifier = modifier
            .height(32.dp)
            .padding(horizontal = 12.dp),
        selected = selected,
        onClick = { onClick(!selected) },
        interactionSource = interactionSource,
        colors = androidx.compose.material3.FilterChipDefaults.filterChipColors(
            selectedContainerColor = containerColor,
            selectedContentColor = contentColor,
            unselectedContainerColor = containerColor,
            unselectedContentColor = contentColor,
            selectedLeadingIconColor = contentColor,
            unselectedLeadingIconColor = contentColor,
            selectedTrailingIconColor = contentColor,
            unselectedTrailingIconColor = contentColor
        ),
        shape = MaterialTheme.shapes.extraSmall,
        border = androidx.compose.ui.graphics.drawscope.Stroke(1.dp, borderColor),
        leadingIcon = leadingIcon,
        trailingIcon = trailingIcon,
        label = { Text(text = label, style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Medium)) }
    )
}

enum class ChipVariant {
    Standard,  // Toggle chip
    Filter,    // Filter selection
    Input      // Input method
}

// Divider
@Composable
fun SanadDivider(
    modifier: Modifier = Modifier,
    thickness: androidx.compose.ui.unit.Dp = 1.dp,
    color: Color = rememberSanadColors().borderPrimary,
    startIndent: androidx.compose.ui.unit.Dp = 0.dp,
    endIndent: androidx.compose.ui.unit.Dp = 0.dp
) {
    androidx.compose.foundation.layout.Divider(
        modifier = modifier.fillMaxWidth(),
        color = color,
        thickness = thickness,
        startIndent = startIndent,
        endIndent = endIndent
    )
}