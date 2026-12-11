package com.sanad.dns.ui.theme

import androidx.compose.ui.graphics.Color

/**
 * SANAD-DNS Color Palette - Adaptive Neo-Industrial Design System
 * 
 * Matches the web dashboard design tokens exactly.
 * Dark theme primary: #090E19 (near-black with blue undertone)
 * Brand accent: #00D4AA (emerald/cyan)
 * Semantic colors for status, warnings, errors
 */

// Primary Brand Colors
val BrandPrimary = Color(0xFF00D4AA)      // Emerald/Cyan - primary accent
val BrandPrimaryVariant = Color(0xFF00B894) // Darker emerald
val BrandSecondary = Color(0xFF6366F1)     // Indigo - secondary accent
val BrandTertiary = Color(0xFF8B5CF6)      // Violet - tertiary accent

// Surface Colors (Dark Theme - Primary)
val SurfacePrimary = Color(0xFF090E19)      // Near-black with blue undertone - main bg
val SurfaceSecondary = Color(0xFF0D1421)    // Elevated surfaces
val SurfaceTertiary = Color(0xFF131B2E)     // Cards, sheets
val SurfaceQuaternary = Color(0xFF1A2438)   // Hover/active states

// Surface Colors (Light Theme)
val LightSurfacePrimary = Color(0xFFFFFFFF)
val LightSurfaceSecondary = Color(0xFFF8FAFC)
val LightSurfaceTertiary = Color(0xFFF1F5F9)
val LightSurfaceQuaternary = Color(0xFFE2E8F0)

// Border Colors
val BorderPrimary = Color(0xFF1E2A3E)       // Subtle borders on dark
val BorderSecondary = Color(0xFF2A3A52)     // Emphasized borders
val BorderAccent = Color(0xFF00D4AA)        // Accent borders (focus, active)
val LightBorderPrimary = Color(0xFFE2E8F0)
val LightBorderSecondary = Color(0xFFCBD5E1)

// Text Colors (Dark Theme)
val TextPrimary = Color(0xFFF8FAFC)         // Primary text - near white
val TextSecondary = Color(0xFF94A3B8)       // Secondary text - muted
val TextTertiary = Color(0xFF64748B)        // Tertiary text - disabled/muted
val TextInverse = Color(0xFF090E19)         // Text on brand colors
val TextOnAccent = Color(0xFF001D16)        // Text on brand primary

// Text Colors (Light Theme)
val LightTextPrimary = Color(0xFF0F172A)
val LightTextSecondary = Color(0xFF475569)
val LightTextTertiary = Color(0xFF94A3B8)

// Semantic Status Colors
val StatusSuccess = Color(0xFF10B981)       // Green - success, allowed
val StatusWarning = Color(0xFFF59E0B)       // Amber - warning, cached
val StatusError = Color(0xFFEF4444)         // Red - error, blocked
val StatusInfo = Color(0xFF3B82F6)          // Blue - info, DoH/DoT
val StatusCritical = Color(0xFFF97316)      // Orange - critical issues

// Semantic Background Variants
val SuccessBg = Color(0xFF064E3B)           // Dark green bg
val WarningBg = Color(0xFF78350F)           // Dark amber bg
val ErrorBg = Color(0xFF7F1D1D)             // Dark red bg
val InfoBg = Color(0xFF1E3A5F)              // Dark blue bg
val CriticalBg = Color(0xFF7C2D12)          // Dark orange bg

// Light Semantic Backgrounds
val LightSuccessBg = Color(0xFFD1FAE5)
val LightWarningBg = Color(0xFFFEF3C7)
val LightErrorBg = Color(0xFFFEE2E2)
val LightInfoBg = Color(0xFFDBEAFE)
val LightCriticalBg = Color(0xFFFFEDD5)

// Chart Colors (Categorical - matching web)
val ChartColor1 = Color(0xFF00D4AA)  // Brand primary
val ChartColor2 = Color(0xFF6366F1)  // Indigo
val ChartColor3 = Color(0xFF8B5CF6)  // Violet
val ChartColor4 = Color(0xFFF59E0B)  // Amber
val ChartColor5 = Color(0xFFEF4444)  // Red
val ChartColor6 = Color(0xFF06B6D4)  // Cyan
val ChartColor7 = Color(0xFF10B981)  // Emerald
val ChartColor8 = Color(0xFFEC4899)  // Pink

// Gradient Colors
val GradientStart = Color(0xFF00D4AA)
val GradientEnd = Color(0xFF6366F1)
val GradientDiagonalStart = Color(0xFF090E19)
val GradientDiagonalEnd = Color(0xFF131B2E)

// Shadow Colors
val ShadowColor = Color(0x000000)           // Base shadow
val ShadowColorStrong = Color(0x000000)     // Strong shadow
val GlowColor = Color(0x3300D4AA)           // Brand glow

// Overlay
val ScrimColor = Color(0xBF090E19)          // Modal backdrop
val LightScrimColor = Color(0xBF0F172A)