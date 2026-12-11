package com.sanad.dns.ui.theme

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Shapes
import androidx.compose.ui.unit.dp

/**
 * SANAD-DNS Shape System - Adaptive Neo-Industrial Design System
 * 
 * Industrial aesthetic: subtle rounding, not pill-shaped
 * Consistent radius scale across components
 */

// Radius Scale (4dp base unit)
val RadiusNone = 0.dp
val RadiusXs = 2.dp      // Small elements, badges
val RadiusSm = 4.dp      // Buttons, chips, inputs
val RadiusMd = 8.dp      // Cards, sheets, dialogs
val RadiusLg = 12.dp     // Large cards, bottom sheets
val RadiusXl = 16.dp     // Modals, drawers
val Radius2xl = 24.dp    // Full screen modals
val RadiusFull = 9999.dp // Pills, avatars, FABs

// Specific Component Shapes
val ShapeButton = RoundedCornerShape(RadiusSm)        // 4dp - industrial button
val ShapeChip = RoundedCornerShape(RadiusXs)          // 2dp - tight chips
val ShapeCard = RoundedCornerShape(RadiusMd)          // 8dp - content cards
val ShapeDialog = RoundedCornerShape(RadiusLg)        // 12dp - dialogs
val ShapeBottomSheet = RoundedCornerShape(RadiusXl)   // 16dp - bottom sheets
val ShapeModal = RoundedCornerShape(RadiusXl)         // 16dp - full modals
val ShapeTooltip = RoundedCornerShape(RadiusXs)       // 2dp - tooltips
val ShapeAvatar = RoundedCornerShape(RadiusFull)      // Circle
val ShapeFab = RoundedCornerShape(RadiusFull)         // Circle FAB
val ShapeInput = RoundedCornerShape(RadiusSm)         // 4dp - text fields
val ShapeDropdown = RoundedCornerShape(RadiusMd)      // 8dp - menus
val ShapeNavigation = RoundedCornerShape(RadiusLg)    // 12dp - nav rail

// Material 3 Shapes Composition
val SanadShapes = Shapes(
    extraSmall = RoundedCornerShape(RadiusXs),
    small = RoundedCornerShape(RadiusSm),
    medium = RoundedCornerShape(RadiusMd),
    large = RoundedCornerShape(RadiusLg),
    extraLarge = RoundedCornerShape(RadiusXl),
)

// Custom Shapes for Specific Use Cases
val ShapeChartContainer = RoundedCornerShape(
    topStart = RadiusMd, topEnd = RadiusMd,
    bottomStart = RadiusSm, bottomEnd = RadiusSm
)

val ShapeSidebarItem = RoundedCornerShape(
    start = 0.dp, end = RadiusMd,
    bottomStart = 0.dp, bottomEnd = RadiusMd
) // RTL-aware: rounded on trailing edge

val ShapeTopBar = RoundedCornerShape(
    bottomStart = RadiusMd, bottomEnd = RadiusMd
)

val ShapeProgressIndicator = RoundedCornerShape(RadiusFull)
val ShapeSliderThumb = RoundedCornerShape(RadiusFull)
val ShapeSliderTrack = RoundedCornerShape(RadiusXs)
val ShapeSwitch = RoundedCornerShape(RadiusFull)
val ShapeCheckbox = RoundedCornerShape(RadiusXs)
val ShapeRadioButton = RoundedCornerShape(RadiusFull)