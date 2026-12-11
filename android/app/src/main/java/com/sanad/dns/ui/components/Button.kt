package com.sanad.dns.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.columnGap
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Text
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.rememberMutableInteractionSource
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Button
import androidx.compose.material3.FilledButton
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.TextButton
import androidx.compose.material3.ElevatedButton
import androidx.compose.material3.TonalButton
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.ripple.RippleTheme
import androidx.compose.material.ripple.defaultRippleColor
import androidx.compose.material.ripple.rememberRipple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.RoundRectShape
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.RowScope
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

/**
 * SANAD-DNS Button Components - Adaptive Neo-Industrial Design
 * 
 * Industrial aesthetic: subtle elevation, sharp corners (4dp), 
 * brand accent colors, consistent padding
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SanadButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    variant: ButtonVariant = ButtonVariant.Filled,
    leadingIcon: (@Composable () -> Unit)? = null,
    trailingIcon: (@Composable () -> Unit)? = null,
    isLoading: Boolean = false,
    fullWidth: Boolean = false,
    content: @Composable RowScope.() -> Unit
) {
    val colors = rememberSanadColors()
    val interactionSource = rememberMutableInteractionSource()
    
    val (containerColor, contentColor) = when (variant) {
        ButtonVariant.Filled -> {
            val c = if (enabled) colors.brandPrimary else colors.brandPrimary.copy(alpha = 0.38f)
            val tc = if (enabled) colors.textOnAccent else colors.textOnAccent.copy(alpha = 0.38f)
            c to tc
        }
        ButtonVariant.Outlined -> {
            val c = if (enabled) Color.Transparent else Color.Transparent
            val tc = if (enabled) colors.brandPrimary else colors.brandPrimary.copy(alpha = 0.38f)
            c to tc
        }
        ButtonVariant.Tonal -> {
            val c = if (enabled) colors.brandPrimary.copy(alpha = 0.12f) else colors.brandPrimary.copy(alpha = 0.06f)
            val tc = if (enabled) colors.brandPrimary else colors.brandPrimary.copy(alpha = 0.38f)
            c to tc
        }
        ButtonVariant.Elevated -> {
            val c = if (enabled) colors.surfaceTertiary else colors.surfaceTertiary.copy(alpha = 0.38f)
            val tc = if (enabled) colors.textPrimary else colors.textPrimary.copy(alpha = 0.38f)
            c to tc
        }
        ButtonVariant.Text -> {
            val c = Color.Transparent
            val tc = if (enabled) colors.brandPrimary else colors.brandPrimary.copy(alpha = 0.38f)
            c to tc
        }
        ButtonVariant.Destructive -> {
            val c = if (enabled) colors.statusError else colors.statusError.copy(alpha = 0.38f)
            val tc = if (enabled) colors.textInverse else colors.textInverse.copy(alpha = 0.38f)
            c to tc
        }
    }
    
    val borderColor = if (variant == ButtonVariant.Outlined) {
        if (enabled) colors.borderAccent else colors.borderPrimary
    } else Color.Transparent
    
    val elevation = if (variant == ButtonVariant.Elevated) SanadElevation.Level1 else 0.dp
    
    val buttonModifier = modifier
        .fillMaxWidth(fullWidth)
        .padding(horizontal = 24.dp, vertical = 12.dp)
        .minimumWidth(88.dp)
        .minimumHeight(44.dp) // Material accessibility
    
    // Loading state animation
    val loadingAlpha by animateColorAsState(
        targetValue = if (isLoading) 0f else 1f,
        animationSpec = tween(SanadMotion.DurationFast)
    )
    
    when (variant) {
        ButtonVariant.Filled -> FilledButton(
            onClick = if (enabled && !isLoading) onClick else null,
            modifier = buttonModifier,
            enabled = enabled && !isLoading,
            interactionSource = interactionSource,
            colors = ButtonDefaults.filledButtonColors(
                containerColor = containerColor,
                contentColor = contentColor,
                disabledContainerColor = containerColor,
                disabledContentColor = contentColor
            ),
            shape = MaterialTheme.shapes.small,
            elevation = ButtonDefaults.buttonElevation(
                defaultElevation = elevation,
                pressedElevation = elevation + 2.dp,
                focusedElevation = elevation + 1.dp,
                hoveredElevation = elevation + 1.dp,
                disabledElevation = 0.dp
            ),
            border = if (borderColor != Color.Transparent) androidx.compose.ui.graphics.drawscope.Stroke(1.dp, borderColor) else null
        ) {
            ButtonContent(
                leadingIcon = leadingIcon,
                trailingIcon = trailingIcon,
                isLoading = isLoading,
                contentColor = contentColor,
                loadingAlpha = loadingAlpha.alpha,
                content = content
            )
        }
        ButtonVariant.Outlined -> OutlinedButton(
            onClick = if (enabled && !isLoading) onClick else null,
            modifier = buttonModifier,
            enabled = enabled && !isLoading,
            interactionSource = interactionSource,
            colors = ButtonDefaults.outlinedButtonColors(
                contentColor = contentColor,
                disabledContentColor = contentColor,
                outlineColor = borderColor,
                disabledOutlineColor = borderColor
            ),
            shape = MaterialTheme.shapes.small,
            elevation = ButtonDefaults.buttonElevation(
                defaultElevation = 0.dp,
                pressedElevation = SanadElevation.Level1,
                focusedElevation = SanadElevation.Level1,
                hoveredElevation = SanadElevation.Level1,
                disabledElevation = 0.dp
            )
        ) {
            ButtonContent(
                leadingIcon = leadingIcon,
                trailingIcon = trailingIcon,
                isLoading = isLoading,
                contentColor = contentColor,
                loadingAlpha = loadingAlpha.alpha,
                content = content
            )
        }
        ButtonVariant.Tonal -> TonalButton(
            onClick = if (enabled && !isLoading) onClick else null,
            modifier = buttonModifier,
            enabled = enabled && !isLoading,
            interactionSource = interactionSource,
            colors = ButtonDefaults.tonalButtonColors(
                containerColor = containerColor,
                contentColor = contentColor,
                disabledContainerColor = containerColor,
                disabledContentColor = contentColor
            ),
            shape = MaterialTheme.shapes.small,
            elevation = ButtonDefaults.buttonElevation(
                defaultElevation = 0.dp,
                pressedElevation = SanadElevation.Level1,
                focusedElevation = SanadElevation.Level1,
                hoveredElevation = SanadElevation.Level1,
                disabledElevation = 0.dp
            )
        ) {
            ButtonContent(
                leadingIcon = leadingIcon,
                trailingIcon = trailingIcon,
                isLoading = isLoading,
                contentColor = contentColor,
                loadingAlpha = loadingAlpha.alpha,
                content = content
            )
        }
        ButtonVariant.Elevated -> ElevatedButton(
            onClick = if (enabled && !isLoading) onClick else null,
            modifier = buttonModifier,
            enabled = enabled && !isLoading,
            interactionSource = interactionSource,
            colors = ButtonDefaults.elevatedButtonColors(
                containerColor = containerColor,
                contentColor = contentColor,
                disabledContainerColor = containerColor,
                disabledContentColor = contentColor
            ),
            shape = MaterialTheme.shapes.small,
            elevation = ButtonDefaults.buttonElevation(
                defaultElevation = elevation,
                pressedElevation = SanadElevation.Level2,
                focusedElevation = SanadElevation.Level2,
                hoveredElevation = SanadElevation.Level2,
                disabledElevation = 0.dp
            )
        ) {
            ButtonContent(
                leadingIcon = leadingIcon,
                trailingIcon = trailingIcon,
                isLoading = isLoading,
                contentColor = contentColor,
                loadingAlpha = loadingAlpha.alpha,
                content = content
            )
        }
        ButtonVariant.Text -> TextButton(
            onClick = if (enabled && !isLoading) onClick else null,
            modifier = buttonModifier,
            enabled = enabled && !isLoading,
            interactionSource = interactionSource,
            colors = ButtonDefaults.textButtonColors(
                contentColor = contentColor,
                disabledContentColor = contentColor
            ),
            shape = MaterialTheme.shapes.small
        ) {
            ButtonContent(
                leadingIcon = leadingIcon,
                trailingIcon = trailingIcon,
                isLoading = isLoading,
                contentColor = contentColor,
                loadingAlpha = loadingAlpha.alpha,
                content = content
            )
        }
        ButtonVariant.Destructive -> FilledButton(
            onClick = if (enabled && !isLoading) onClick else null,
            modifier = buttonModifier,
            enabled = enabled && !isLoading,
            interactionSource = interactionSource,
            colors = ButtonDefaults.filledButtonColors(
                containerColor = containerColor,
                contentColor = contentColor,
                disabledContainerColor = containerColor,
                disabledContentColor = contentColor
            ),
            shape = MaterialTheme.shapes.small,
            elevation = ButtonDefaults.buttonElevation(
                defaultElevation = elevation,
                pressedElevation = elevation + 2.dp,
                focusedElevation = elevation + 1.dp,
                hoveredElevation = elevation + 1.dp,
                disabledElevation = 0.dp
            )
        ) {
            ButtonContent(
                leadingIcon = leadingIcon,
                trailingIcon = trailingIcon,
                isLoading = isLoading,
                contentColor = contentColor,
                loadingAlpha = loadingAlpha.alpha,
                content = content
            )
        }
    }
}

@Composable
private fun ButtonContent(
    leadingIcon: (@Composable () -> Unit)?,
    trailingIcon: (@Composable () -> Unit)?,
    isLoading: Boolean,
    contentColor: Color,
    loadingAlpha: Float,
    content: @Composable RowScope.() -> Unit
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
        horizontalGap = 8.dp
    ) {
        if (isLoading) {
            androidx.compose.material3.CircularProgressIndicator(
                modifier = Modifier.size(20.dp),
                color = contentColor,
                strokeWidth = 2.5.dp
            )
        } else {
            leadingIcon?.invoke()
            CompositionLocalProvider(
                androidx.compose.ui.text.LocalTextStyle provides MaterialTheme.typography.labelLarge.copy(
                    fontWeight = FontWeight.Medium,
                    letterSpacing = 0.5.sp
                )
            ) {
                content()
            }
            trailingIcon?.invoke()
        }
    }
}

enum class ButtonVariant {
    Filled,      // Primary action - brand background
    Outlined,    // Secondary action - brand border
    Tonal,       // Tertiary action - subtle brand background
    Elevated,    // Elevated card action
    Text,        // Text-only action
    Destructive  // Dangerous action - red background
}

// Icon Button Variants
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SanadIconButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    variant: IconButtonVariant = IconButtonVariant.Standard,
    content: @Composable () -> Unit
) {
    val colors = rememberSanadColors()
    val interactionSource = rememberMutableInteractionSource()
    
    val (containerColor, contentColor) = when (variant) {
        IconButtonVariant.Standard -> {
            val c = if (enabled) Color.Transparent else Color.Transparent
            val tc = if (enabled) colors.textPrimary else colors.textTertiary
            c to tc
        }
        IconButtonVariant.Filled -> {
            val c = if (enabled) colors.brandPrimary else colors.brandPrimary.copy(alpha = 0.38f)
            val tc = if (enabled) colors.textOnAccent else colors.textOnAccent.copy(alpha = 0.38f)
            c to tc
        }
        IconButtonVariant.Outlined -> {
            val c = Color.Transparent
            val tc = if (enabled) colors.brandPrimary else colors.brandPrimary.copy(alpha = 0.38f)
            c to tc
        }
        IconButtonVariant.Tonal -> {
            val c = if (enabled) colors.brandPrimary.copy(alpha = 0.12f) else colors.brandPrimary.copy(alpha = 0.06f)
            val tc = if (enabled) colors.brandPrimary else colors.brandPrimary.copy(alpha = 0.38f)
            c to tc
        }
    }
    
    IconButton(
        onClick = if (enabled) onClick else null,
        modifier = modifier.size(40.dp).padding(8.dp),
        enabled = enabled,
        interactionSource = interactionSource,
        colors = androidx.compose.material3.IconButtonDefaults.iconButtonColors(
            containerColor = containerColor,
            contentColor = contentColor,
            disabledContainerColor = containerColor,
            disabledContentColor = contentColor
        ),
        shape = MaterialTheme.shapes.extraSmall
    ) {
        content()
    }
}

enum class IconButtonVariant {
    Standard,  // Transparent background
    Filled,    // Brand background
    Outlined,  // Brand border
    Tonal      // Subtle brand background
}

// FAB
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SanadFloatingActionButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    variant: FabVariant = FabVariant.Primary,
    content: @Composable () -> Unit
) {
    val colors = rememberSanadColors()
    
    val (containerColor, contentColor) = when (variant) {
        FabVariant.Primary -> colors.brandPrimary to colors.textOnAccent
        FabVariant.Secondary -> colors.brandSecondary to colors.textInverse
        FabVariant.Tertiary -> colors.brandTertiary to colors.textInverse
        FabVariant.Destructive -> colors.statusError to colors.textInverse
    }
    
    androidx.compose.material3.FloatingActionButton(
        onClick = if (enabled) onClick else null,
        modifier = modifier,
        enabled = enabled,
        containerColor = containerColor,
        contentColor = contentColor,
        elevation = androidx.compose.material3.FloatingActionButtonDefaults.floatingActionButtonElevation(
            defaultElevation = SanadElevation.Level3,
            pressedElevation = SanadElevation.Level4,
            focusedElevation = SanadElevation.Level4,
            hoveredElevation = SanadElevation.Level4,
            disabledElevation = 0.dp
        ),
        shape = MaterialTheme.shapes.extraLarge,
        content = content
    )
}

enum class FabVariant {
    Primary, Secondary, Tertiary, Destructive
}

// Button with Text Helper
@Composable
fun SanadTextButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    variant: ButtonVariant = ButtonVariant.Filled,
    leadingIcon: (@Composable () -> Unit)? = null,
    trailingIcon: (@Composable () -> Unit)? = null,
    isLoading: Boolean = false,
    fullWidth: Boolean = false,
    textStyle: TextStyle = MaterialTheme.typography.labelLarge.copy(
        fontWeight = FontWeight.Medium,
        letterSpacing = 0.5.sp
    )
) {
    SanadButton(
        onClick = onClick,
        modifier = modifier,
        enabled = enabled,
        variant = variant,
        leadingIcon = leadingIcon,
        trailingIcon = trailingIcon,
        isLoading = isLoading,
        fullWidth = fullWidth
    ) {
        Text(
            text = text,
            style = textStyle,
            maxLines = 1,
            overflow = androidx.compose.ui.text.overflow.TextOverflow.Ellipsis
        )
    }
}