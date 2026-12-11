package com.sanad.dns.ui.theme

import android.app.Activity
import android.content.res.Configuration
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.view.WindowCompat
import androidx.core.view.setSystemBarsBehavior
import com.google.accompanist.systemuicontroller.rememberSystemUiController
import com.google.accompanist.systemuicontroller.setStatusBarColor
import com.google.accompanist.systemuicontroller.setNavigationBarColor
import com.google.accompanist.systemuicontroller.setSystemBarsColor

/**
 * SANAD-DNS Theme - Adaptive Neo-Industrial Design System
 * 
 * Complete Material 3 theme matching web dashboard exactly.
 * Dark-first, RTL-aware, Arabic/English bilingual.
 * Primary background: #090E19, Brand accent: #00D4AA
 */

// Dark Color Scheme (Primary - matches web)
private val DarkColorScheme = darkColorScheme(
    // Primary
    primary = BrandPrimary,
    onPrimary = TextOnAccent,
    primaryContainer = BrandPrimaryVariant,
    onPrimaryContainer = TextOnAccent,
    
    // Secondary
    secondary = BrandSecondary,
    onSecondary = TextInverse,
    secondaryContainer = BrandSecondary.copy(alpha = 0.16f),
    onSecondaryContainer = TextPrimary,
    
    // Tertiary
    tertiary = BrandTertiary,
    onTertiary = TextInverse,
    tertiaryContainer = BrandTertiary.copy(alpha = 0.16f),
    onTertiaryContainer = TextPrimary,
    
    // Error
    error = StatusError,
    onError = TextInverse,
    errorContainer = ErrorBg,
    onErrorContainer = TextPrimary,
    
    // Surface
    surface = SurfacePrimary,
    onSurface = TextPrimary,
    surfaceVariant = SurfaceSecondary,
    onSurfaceVariant = TextSecondary,
    surfaceContainer = SurfaceTertiary,
    surfaceContainerLow = SurfacePrimary,
    surfaceContainerHigh = SurfaceQuaternary,
    surfaceContainerHighest = SurfaceQuaternary.copy(alpha = 0.8f),
    
    // Outline
    outline = BorderPrimary,
    outlineVariant = BorderSecondary,
    
    // Background
    background = SurfacePrimary,
    onBackground = TextPrimary,
    
    // Inverse
    inverseSurface = LightSurfacePrimary,
    inverseOnSurface = LightTextPrimary,
    inversePrimary = BrandPrimaryVariant,
    
    // Scrim
    scrim = ScrimColor,
    
    // Surface Tint (Material 3 elevation overlay)
    surfaceTint = BrandPrimary,
    
    // Shadow
    shadow = ShadowColor
)

// Light Color Scheme (Secondary)
private val LightColorScheme = lightColorScheme(
    // Primary
    primary = BrandPrimaryVariant,
    onPrimary = TextInverse,
    primaryContainer = BrandPrimary.copy(alpha = 0.16f),
    onPrimaryContainer = TextOnAccent,
    
    // Secondary
    secondary = BrandSecondary,
    onSecondary = TextInverse,
    secondaryContainer = BrandSecondary.copy(alpha = 0.12f),
    onSecondaryContainer = LightTextPrimary,
    
    // Tertiary
    tertiary = BrandTertiary,
    onTertiary = TextInverse,
    tertiaryContainer = BrandTertiary.copy(alpha = 0.12f),
    onTertiaryContainer = LightTextPrimary,
    
    // Error
    error = StatusError,
    onError = TextInverse,
    errorContainer = LightErrorBg,
    onErrorContainer = LightTextPrimary,
    
    // Surface
    surface = LightSurfacePrimary,
    onSurface = LightTextPrimary,
    surfaceVariant = LightSurfaceSecondary,
    onSurfaceVariant = LightTextSecondary,
    surfaceContainer = LightSurfaceTertiary,
    surfaceContainerLow = LightSurfacePrimary,
    surfaceContainerHigh = LightSurfaceQuaternary,
    surfaceContainerHighest = LightSurfaceQuaternary,
    
    // Outline
    outline = LightBorderPrimary,
    outlineVariant = LightBorderSecondary,
    
    // Background
    background = LightSurfacePrimary,
    onBackground = LightTextPrimary,
    
    // Inverse
    inverseSurface = SurfacePrimary,
    inverseOnSurface = TextPrimary,
    inversePrimary = BrandPrimary,
    
    // Scrim
    scrim = LightScrimColor,
    
    // Surface Tint
    surfaceTint = BrandPrimaryVariant,
    
    // Shadow
    shadow = ShadowColor
)

@Composable
fun SanadTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    dynamicColor: Boolean = false, // TODO: Support Material You dynamic colors
    content: @Composable () -> Unit
) {
    val colorScheme = if (darkTheme) DarkColorScheme else LightColorScheme
    val view = LocalView.current
    val context = LocalContext.current
    val activity = (context as? Activity) ?: return
    val systemUiController = rememberSystemUiController(view)
    
    // Apply system bar colors
    SideEffect {
        val window = activity.window
        val isDark = darkTheme
        
        // Set system bars color to match surface
        val surfaceColor = if (isDark) SurfacePrimary.toArgb() else LightSurfacePrimary.toArgb()
        val navColor = if (isDark) SurfaceSecondary.toArgb() else LightSurfaceSecondary.toArgb()
        
        window.setStatusBarColor(surfaceColor)
        window.setNavigationBarColor(navColor)
        
        // Set system bar icons contrast
        WindowCompat.setSystemBarsBehavior(window, WindowCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE)
        
        systemUiController.setSystemBarsColor(
            color = surfaceColor,
            darkIcons = !isDark // Light icons on dark, dark icons on light
        )
        systemUiController.setNavigationBarColor(
            color = navColor,
            darkIcons = !isDark
        )
    }
    
    MaterialTheme(
        colorScheme = colorScheme,
        typography = SanadTypography,
        shapes = SanadShapes,
        content = content
    )
}

// Helper to get current theme colors
@Composable
fun rememberSanadColors(): SanadColors {
    val colorScheme = MaterialTheme.colorScheme
    val isDark = MaterialTheme.colorScheme.isDark
    
    return SanadColors(
        // Brand
        brandPrimary = if (isDark) BrandPrimary else BrandPrimaryVariant,
        brandSecondary = BrandSecondary,
        brandTertiary = BrandTertiary,
        
        // Surfaces
        surfacePrimary = if (isDark) SurfacePrimary else LightSurfacePrimary,
        surfaceSecondary = if (isDark) SurfaceSecondary else LightSurfaceSecondary,
        surfaceTertiary = if (isDark) SurfaceTertiary else LightSurfaceTertiary,
        surfaceQuaternary = if (isDark) SurfaceQuaternary else LightSurfaceQuaternary,
        
        // Borders
        borderPrimary = if (isDark) BorderPrimary else LightBorderPrimary,
        borderSecondary = if (isDark) BorderSecondary else LightBorderSecondary,
        borderAccent = BorderAccent,
        
        // Text
        textPrimary = if (isDark) TextPrimary else LightTextPrimary,
        textSecondary = if (isDark) TextSecondary else LightTextSecondary,
        textTertiary = if (isDark) TextTertiary else LightTextTertiary,
        textInverse = if (isDark) TextInverse else LightTextPrimary,
        
        // Status
        statusSuccess = StatusSuccess,
        statusWarning = StatusWarning,
        statusError = StatusError,
        statusInfo = StatusInfo,
        statusCritical = StatusCritical,
        
        statusSuccessBg = if (isDark) SuccessBg else LightSuccessBg,
        statusWarningBg = if (isDark) WarningBg else LightWarningBg,
        statusErrorBg = if (isDark) ErrorBg else LightErrorBg,
        statusInfoBg = if (isDark) InfoBg else LightInfoBg,
        statusCriticalBg = if (isDark) CriticalBg else LightCriticalBg,
        
        // Charts
        chartColors = listOf(
            ChartColor1, ChartColor2, ChartColor3, ChartColor4,
            ChartColor5, ChartColor6, ChartColor7, ChartColor8
        ),
        
        // Gradients
        gradientStart = GradientStart,
        gradientEnd = GradientEnd,
        
        // Shadows
        shadowColor = ShadowColor,
        glowColor = GlowColor,
        
        // Overlays
        scrimColor = if (isDark) ScrimColor else LightScrimColor,
        
        isDark = isDark
    )
}

data class SanadColors(
    // Brand
    val brandPrimary: Color,
    val brandSecondary: Color,
    val brandTertiary: Color,
    
    // Surfaces
    val surfacePrimary: Color,
    val surfaceSecondary: Color,
    val surfaceTertiary: Color,
    val surfaceQuaternary: Color,
    
    // Borders
    val borderPrimary: Color,
    val borderSecondary: Color,
    val borderAccent: Color,
    
    // Text
    val textPrimary: Color,
    val textSecondary: Color,
    val textTertiary: Color,
    val textInverse: Color,
    
    // Status
    val statusSuccess: Color,
    val statusWarning: Color,
    val statusError: Color,
    val statusInfo: Color,
    val statusCritical: Color,
    
    val statusSuccessBg: Color,
    val statusWarningBg: Color,
    val statusErrorBg: Color,
    val statusInfoBg: Color,
    val statusCriticalBg: Color,
    
    // Charts
    val chartColors: List<Color>,
    
    // Gradients
    val gradientStart: Color,
    val gradientEnd: Color,
    
    // Shadows
    val shadowColor: Color,
    val glowColor: Color,
    
    // Overlays
    val scrimColor: Color,
    
    val isDark: Boolean
)

// RTL Support
@Composable
fun LocaleAwareComposition(
    content: @Composable (layoutDirection: androidx.compose.ui.text.intl.LayoutDirection) -> Unit
) {
    val configuration = LocalContext.current.resources.configuration
    val layoutDirection = if (configuration.getLayoutDirection() == View.LAYOUT_DIRECTION_RTL) {
        androidx.compose.ui.text.intl.LayoutDirection.Rtl
    } else {
        androidx.compose.ui.text.intl.LayoutDirection.Ltr
    }
    content(layoutDirection)
}

// Elevation/Shadow Helpers
object SanadElevation {
    val Level0 = 0.dp
    val Level1 = 1.dp   // Cards at rest
    val Level2 = 3.dp   // Hovered cards
    val Level3 = 6.dp   // Raised cards, FAB resting
    val Level4 = 8.dp   // Bottom sheets
    val Level5 = 12.dp  // Modals, dialogs
    val Level6 = 16.dp  // Popovers, tooltips
    val Level7 = 24.dp  // Navigation drawer
}

// Animation Specs
object SanadMotion {
    val DurationFast = 150
    val DurationMedium = 250
    val DurationSlow = 350
    val DurationExtraSlow = 500
    
    val EasingStandard = androidx.compose.animation.core.Easing.OutCubic
    val EasingEmphasized = androidx.compose.animation.core.Easing.OutExpo
    val EasingDecelerate = androidx.compose.animation.core.Easing.OutQuart
    val EasingAccelerate = androidx.compose.animation.core.Easing.InCubic
}