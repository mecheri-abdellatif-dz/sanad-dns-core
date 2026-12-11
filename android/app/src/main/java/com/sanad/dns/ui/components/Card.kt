package com.sanad.dns.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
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
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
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
 * SANAD-DNS Card Components - Adaptive Neo-Industrial Design
 * 
 * Industrial cards: subtle elevation (1dp), 8dp radius, 
 * surface colors with brand accent borders on hover/focus
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SanadCard(
    modifier: Modifier = Modifier,
    variant: CardVariant = CardVariant.Elevated,
    onClick: (() -> Unit)? = null,
    enabled: Boolean = true,
    elevation: androidx.compose.ui.unit.Dp = SanadElevation.Level1,
    borderWidth: androidx.compose.ui.unit.Dp = 0.dp,
    borderColor: Color = Color.Transparent,
    content: @Composable () -> Unit
) {
    val colors = rememberSanadColors()
    val interactionSource = androidx.compose.foundation.interaction.MutableInteractionSource()
    
    val (containerColor, contentColor, cardElevation, cardBorder, cardBorderColor) = when (variant) {
        CardVariant.Elevated -> {
            val c = colors.surfaceTertiary
            val tc = colors.textPrimary
            val e = elevation
            val bw = if (onClick != null) 1.dp else borderWidth
            val bc = if (onClick != null) colors.borderAccent else borderColor
            c to tc to e to bw to bc
        }
        CardVariant.Filled -> {
            val c = colors.surfaceSecondary
            val tc = colors.textPrimary
            val e = 0.dp
            val bw = borderWidth
            val bc = borderColor
            c to tc to e to bw to bc
        }
        CardVariant.Outlined -> {
            val c = Color.Transparent
            val tc = colors.textPrimary
            val e = 0.dp
            val bw = 1.dp
            val bc = colors.borderPrimary
            c to tc to e to bw to bc
        }
        CardVariant.Tonal -> {
            val c = colors.brandPrimary.copy(alpha = 0.08f)
            val tc = colors.textPrimary
            val e = 0.dp
            val bw = borderWidth
            val bc = borderColor
            c to tc to e to bw to bc
        }
        CardVariant.Success -> {
            val c = colors.statusSuccessBg
            val tc = colors.textPrimary
            val e = elevation
            val bw = borderWidth
            val bc = colors.statusSuccess
            c to tc to e to bw to bc
        }
        CardVariant.Warning -> {
            val c = colors.statusWarningBg
            val tc = colors.textPrimary
            val e = elevation
            val bw = borderWidth
            val bc = colors.statusWarning
            c to tc to e to bw to bc
        }
        CardVariant.Error -> {
            val c = colors.statusErrorBg
            val tc = colors.textPrimary
            val e = elevation
            val bw = borderWidth
            val bc = colors.statusError
            c to tc to e to bw to bc
        }
        CardVariant.Info -> {
            val c = colors.statusInfoBg
            val tc = colors.textPrimary
            val e = elevation
            val bw = borderWidth
            val bc = colors.statusInfo
            c to tc to e to bw to bc
        }
    }
    
    val cardModifier = modifier
        .fillMaxWidth()
        .padding(16.dp)
    
    Card(
        modifier = cardModifier
            .fillMaxWidth()
            .then(if (onClick != null) Modifier
                .fillMaxWidth()
                .clickable(
                    enabled = enabled,
                    interactionSource = interactionSource,
                    indication = androidx.compose.material.ripple.rememberRipple(),
                    onClick = onClick
                ) else Modifier),
        onClick = onClick,
        enabled = enabled,
        colors = CardDefaults.cardColors(
            containerColor = containerColor,
            contentColor = contentColor,
            disabledContainerColor = containerColor.copy(alpha = 0.38f),
            disabledContentColor = contentColor.copy(alpha = 0.38f)
        ),
        elevation = CardDefaults.cardElevation(
            defaultElevation = cardElevation,
            pressedElevation = cardElevation + SanadElevation.Level1,
            focusedElevation = cardElevation + SanadElevation.Level1,
            hoveredElevation = cardElevation + SanadElevation.Level1,
            disabledElevation = 0.dp
        ),
        shape = MaterialTheme.shapes.medium,
        border = if (cardBorder > 0.dp) androidx.compose.ui.graphics.drawscope.Stroke(cardBorder, cardBorderColor) else null
    ) {
        content()
    }
}

enum class CardVariant {
    Elevated,   // Standard card with subtle elevation
    Filled,     // Filled surface color, no elevation
    Outlined,   // Transparent with border
    Tonal,      // Subtle brand tint
    Success,    // Success semantic
    Warning,    // Warning semantic
    Error,      // Error semantic
    Info        // Info semantic
}

// Metric Card - Dashboard KPI Card
@Composable
fun SanadMetricCard(
    modifier: Modifier = Modifier,
    title: String,
    value: String,
    trend: Trend? = null,
    trendValue: String? = null,
    icon: (@Composable () -> Unit)? = null,
    variant: CardVariant = CardVariant.Elevated,
    onClick: (() -> Unit)? = null,
    valueStyle: androidx.compose.ui.text.TextStyle = MaterialTheme.typography.displaySmall.copy(
        fontWeight = FontWeight.Bold
    ),
    titleStyle: androidx.compose.ui.text.TextStyle = MaterialTheme.typography.labelMedium
) {
    val colors = rememberSanadColors()
    
    SanadCard(
        modifier = modifier,
        variant = variant,
        onClick = onClick
    ) {
        Column(
            modifier = Modifier.fillMaxWidth(),
            horizontalAlignment = Alignment.Start,
            verticalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            // Header row with title and optional icon
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = title,
                    style = titleStyle,
                    color = colors.textSecondary,
                    maxLines = 1,
                    overflow = androidx.compose.ui.text.overflow.TextOverflow.Ellipsis
                )
                icon?.invoke()
            }
            
            // Value
            Text(
                text = value,
                style = valueStyle,
                color = colors.textPrimary,
                maxLines = 1,
                overflow = androidx.compose.ui.text.overflow.TextOverflow.Ellipsis
            )
            
            // Trend
            trend?.let { t ->
                Row(
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Icon(
                        imageVector = when (t) {
                            Trend.Up -> androidx.compose.material.icons.Icons.Filled.TrendingUp
                            Trend.Down -> androidx.compose.material.icons.Icons.Filled.TrendingDown
                            Trend.Neutral -> androidx.compose.material.icons.Icons.Filled.Remove
                        },
                        contentDescription = null,
                        tint = when (t) {
                            Trend.Up -> colors.statusSuccess
                            Trend.Down -> colors.statusError
                            Trend.Neutral -> colors.textTertiary
                        },
                        modifier = Modifier.size(14.dp)
                    )
                    trendValue?.let { tv ->
                        Text(
                            text = tv,
                            style = MaterialTheme.typography.labelSmall.copy(
                                fontWeight = FontWeight.Medium
                            ),
                            color = when (t) {
                                Trend.Up -> colors.statusSuccess
                                Trend.Down -> colors.statusError
                                Trend.Neutral -> colors.textTertiary
                            }
                        )
                    }
                }
            }
        }
    }
}

enum class Trend {
    Up, Down, Neutral
}

// Status Card - for system health, service status
@Composable
fun SanadStatusCard(
    modifier: Modifier = Modifier,
    title: String,
    status: StatusState,
    description: String? = null,
    details: List<Pair<String, String>> = emptyList(),
    action: (() -> Unit)? = null,
    actionLabel: String? = null,
    onClick: (() -> Unit)? = null
) {
    val colors = rememberSanadColors()
    
    val (statusColor, statusBg, statusIcon) = when (status) {
        StatusState.Healthy -> colors.statusSuccess to colors.statusSuccessBg to androidx.compose.material.icons.Icons.Filled.CheckCircle
        StatusState.Warning -> colors.statusWarning to colors.statusWarningBg to androidx.compose.material.icons.Icons.Filled.Warning
        StatusState.Critical -> colors.statusError to colors.statusErrorBg to androidx.compose.material.icons.Icons.Filled.Error
        StatusState.Unknown -> colors.textTertiary to colors.surfaceQuaternary to androidx.compose.material.icons.Icons.Filled.Help
        StatusState.Loading -> colors.statusInfo to colors.statusInfoBg to androidx.compose.material.icons.Icons.Filled.Sync
    }
    
    SanadCard(
        modifier = modifier,
        variant = CardVariant.Elevated,
        onClick = onClick,
        borderWidth = 1.dp,
        borderColor = statusColor.copy(alpha = 0.3f)
    ) {
        Column(
            modifier = Modifier.fillMaxWidth(),
            horizontalAlignment = Alignment.Start,
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            // Header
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
                            .background(statusBg)
                            .clip(MaterialTheme.shapes.small)
                    ) {
                        Icon(
                            imageVector = statusIcon,
                            contentDescription = null,
                            tint = statusColor,
                            modifier = Modifier.align(Alignment.Center).size(18.dp)
                        )
                    }
                    Column {
                        Text(
                            text = title,
                            style = MaterialTheme.typography.titleMedium,
                            color = colors.textPrimary
                        )
                        Text(
                            text = status.name,
                            style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium),
                            color = statusColor
                        )
                    }
                }
                action?.let { act ->
                    SanadButton(
                        onClick = act,
                        variant = ButtonVariant.Outlined,
                        leadingIcon = null
                    ) {
                        Text(text = actionLabel ?: "")
                    }
                }
            }
            
            description?.let { desc ->
                Text(
                    text = desc,
                    style = MaterialTheme.typography.bodyMedium,
                    color = colors.textSecondary
                )
            }
            
            // Details
            if (details.isNotEmpty()) {
                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    details.forEach { (label, value) ->
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            Text(text = label, style = MaterialTheme.typography.bodySmall, color = colors.textTertiary)
                            Text(
                                text = value,
                                style = MaterialTheme.typography.bodySmall.copy(
                                    fontFamily = MaterialTheme.typography.bodySmall.fontFamily?.let { it }
                                ),
                                color = colors.textPrimary,
                                maxLines = 1,
                                overflow = androidx.compose.ui.text.overflow.TextOverflow.Ellipsis
                            )
                        }
                    }
                }
            }
        }
    }
}

enum class StatusState {
    Healthy, Warning, Critical, Unknown, Loading
}

// Chart Card Wrapper
@Composable
fun SanadChartCard(
    modifier: Modifier = Modifier,
    title: String,
    subtitle: String? = null,
    variant: CardVariant = CardVariant.Elevated,
    height: androidx.compose.ui.unit.Dp = 200.dp,
    content: @Composable () -> Unit
) {
    val colors = rememberSanadColors()
    
    SanadCard(
        modifier = modifier.height(height),
        variant = variant
    ) {
        Column(
            modifier = Modifier.fillMaxSize(),
            verticalArrangement = Arrangement.spacedBy(16.dp)
        ) {
            // Header
            Column(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                Text(text = title, style = MaterialTheme.typography.titleMedium, color = colors.textPrimary)
                subtitle?.let { sub ->
                    Text(text = sub, style = MaterialTheme.typography.bodySmall, color = colors.textTertiary)
                }
            }
            
            // Chart content
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
            ) {
                content()
            }
        }
    }
}

// Simple Surface Card
@Composable
fun SanadSurface(
    modifier: Modifier = Modifier,
    variant: SurfaceVariant = SurfaceVariant.Primary,
    elevation: androidx.compose.ui.unit.Dp = 0.dp,
    borderWidth: androidx.compose.ui.unit.Dp = 0.dp,
    borderColor: Color = Color.Transparent,
    shape: androidx.compose.ui.graphics.Shape = MaterialTheme.shapes.medium,
    content: @Composable () -> Unit
) {
    val colors = rememberSanadColors()
    
    val (containerColor, contentColor) = when (variant) {
        SurfaceVariant.Primary -> colors.surfacePrimary to colors.textPrimary
        SurfaceVariant.Secondary -> colors.surfaceSecondary to colors.textPrimary
        SurfaceVariant.Tertiary -> colors.surfaceTertiary to colors.textPrimary
        SurfaceVariant.Quaternary -> colors.surfaceQuaternary to colors.textPrimary
        SurfaceVariant.Brand -> colors.brandPrimary.copy(alpha = 0.1f) to colors.textPrimary
        SurfaceVariant.Success -> colors.statusSuccessBg to colors.textPrimary
        SurfaceVariant.Warning -> colors.statusWarningBg to colors.textPrimary
        SurfaceVariant.Error -> colors.statusErrorBg to colors.textPrimary
        SurfaceVariant.Info -> colors.statusInfoBg to colors.textPrimary
    }
    
    Surface(
        modifier = modifier
            .fillMaxWidth()
            .then(if (borderWidth > 0.dp) Modifier.border(borderWidth, borderColor, shape) else Modifier),
        color = containerColor,
        contentColor = contentColor,
        tonalElevation = elevation,
        shadowElevation = elevation,
        shape = shape
    ) {
        content()
    }
}

enum class SurfaceVariant {
    Primary, Secondary, Tertiary, Quaternary, Brand, Success, Warning, Error, Info
}