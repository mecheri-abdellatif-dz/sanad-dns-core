package com.sanad.dns.ui.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.intl.LocaleList
import androidx.compose.ui.unit.sp

/**
 * SANAD-DNS Typography - Adaptive Neo-Industrial Design System
 * 
 * Arabic-first RTL support with proper font fallbacks.
 * Uses Inter for Latin, Noto Sans Arabic for Arabic.
 * Scale: 1.25 (Major Third) ratio
 */

// Font Families
val FontFamilyLatin = FontFamily.Default  // Inter via system or bundled
val FontFamilyArabic = FontFamily(android.graphics.Typeface.create("Noto Sans Arabic", android.graphics.Typeface.NORMAL))
val FontFamilyMono = FontFamily.Monospace // JetBrains Mono or system mono

// Font Weights
val WeightLight = FontWeight.Light        // 300
val WeightRegular = FontWeight.Normal     // 400
val WeightMedium = FontWeight.Medium      // 500
val WeightSemiBold = FontWeight.SemiBold  // 600
val WeightBold = FontWeight.Bold          // 700

// Type Scale (Major Third = 1.25 ratio)
// Base: 16sp
val SizeDisplayLarge = 57.sp    // 16 * 1.25^5
val SizeDisplayMedium = 45.sp   // 16 * 1.25^4
val SizeDisplaySmall = 36.sp    // 16 * 1.25^3
val SizeHeadlineLarge = 32.sp   // 16 * 1.25^2.5
val SizeHeadlineMedium = 28.sp  // 16 * 1.25^2
val SizeHeadlineSmall = 24.sp   // 16 * 1.25^1.5
val SizeTitleLarge = 22.sp      // 16 * 1.25^1.2
val SizeTitleMedium = 18.sp     // 16 * 1.25^0.7
val SizeTitleSmall = 16.sp      // 16 * 1.25^0.4
val SizeBodyLarge = 16.sp       // Base
val SizeBodyMedium = 14.sp      // 16 / 1.25^0.3
val SizeBodySmall = 12.sp       // 16 / 1.25^0.8
val SizeLabelLarge = 14.sp      // Same as body medium
val SizeLabelMedium = 12.sp
val SizeLabelSmall = 11.sp

// Line Heights (tight for headings, relaxed for body)
val LineHeightTight = 1.1
val LineHeightNormal = 1.4
val LineHeightRelaxed = 1.6
val LineHeightLoose = 1.8

// Letter Spacing
val LetterSpacingTight = -0.5.sp
val LetterSpacingNormal = 0.sp
val LetterSpacingWide = 0.5.sp
val LetterSpacingWider = 1.sp

// Display Styles
val DisplayLarge = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightBold,
    fontSize = SizeDisplayLarge,
    lineHeight = SizeDisplayLarge * LineHeightTight,
    letterSpacing = LetterSpacingTight,
    localeList = LocaleList.Current
)

val DisplayMedium = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightBold,
    fontSize = SizeDisplayMedium,
    lineHeight = SizeDisplayMedium * LineHeightTight,
    letterSpacing = LetterSpacingTight,
    localeList = LocaleList.Current
)

val DisplaySmall = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightBold,
    fontSize = SizeDisplaySmall,
    lineHeight = SizeDisplaySmall * LineHeightTight,
    letterSpacing = LetterSpacingTight,
    localeList = LocaleList.Current
)

// Headline Styles
val HeadlineLarge = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightSemiBold,
    fontSize = SizeHeadlineLarge,
    lineHeight = SizeHeadlineLarge * LineHeightTight,
    letterSpacing = LetterSpacingNormal,
    localeList = LocaleList.Current
)

val HeadlineMedium = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightSemiBold,
    fontSize = SizeHeadlineMedium,
    lineHeight = SizeHeadlineMedium * LineHeightNormal,
    letterSpacing = LetterSpacingNormal,
    localeList = LocaleList.Current
)

val HeadlineSmall = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightSemiBold,
    fontSize = SizeHeadlineSmall,
    lineHeight = SizeHeadlineSmall * LineHeightNormal,
    letterSpacing = LetterSpacingNormal,
    localeList = LocaleList.Current
)

// Title Styles
val TitleLarge = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightSemiBold,
    fontSize = SizeTitleLarge,
    lineHeight = SizeTitleLarge * LineHeightNormal,
    letterSpacing = LetterSpacingNormal,
    localeList = LocaleList.Current
)

val TitleMedium = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightMedium,
    fontSize = SizeTitleMedium,
    lineHeight = SizeTitleMedium * LineHeightNormal,
    letterSpacing = LetterSpacingNormal,
    localeList = LocaleList.Current
)

val TitleSmall = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightMedium,
    fontSize = SizeTitleSmall,
    lineHeight = SizeTitleSmall * LineHeightNormal,
    letterSpacing = LetterSpacingWide,
    localeList = LocaleList.Current
)

// Body Styles
val BodyLarge = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightRegular,
    fontSize = SizeBodyLarge,
    lineHeight = SizeBodyLarge * LineHeightRelaxed,
    letterSpacing = LetterSpacingNormal,
    localeList = LocaleList.Current
)

val BodyMedium = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightRegular,
    fontSize = SizeBodyMedium,
    lineHeight = SizeBodyMedium * LineHeightRelaxed,
    letterSpacing = LetterSpacingNormal,
    localeList = LocaleList.Current
)

val BodySmall = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightRegular,
    fontSize = SizeBodySmall,
    lineHeight = SizeBodySmall * LineHeightNormal,
    letterSpacing = LetterSpacingWide,
    localeList = LocaleList.Current
)

// Label Styles
val LabelLarge = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightMedium,
    fontSize = SizeLabelLarge,
    lineHeight = SizeLabelLarge * LineHeightNormal,
    letterSpacing = LetterSpacingWide,
    localeList = LocaleList.Current
)

val LabelMedium = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightMedium,
    fontSize = SizeLabelMedium,
    lineHeight = SizeLabelMedium * LineHeightNormal,
    letterSpacing = LetterSpacingWide,
    localeList = LocaleList.Current
)

val LabelSmall = TextStyle(
    fontFamily = FontFamilyLatin,
    fontWeight = WeightMedium,
    fontSize = SizeLabelSmall,
    lineHeight = SizeLabelSmall * LineHeightNormal,
    letterSpacing = LetterSpacingWider,
    localeList = LocaleList.Current
)

// Monospace Styles (for code, DNS records, IPs)
val MonoLarge = TextStyle(
    fontFamily = FontFamilyMono,
    fontWeight = WeightRegular,
    fontSize = SizeBodyLarge,
    lineHeight = SizeBodyLarge * LineHeightNormal,
    letterSpacing = LetterSpacingNormal,
    localeList = LocaleList.Current
)

val MonoMedium = TextStyle(
    fontFamily = FontFamilyMono,
    fontWeight = WeightRegular,
    fontSize = SizeBodyMedium,
    lineHeight = SizeBodyMedium * LineHeightNormal,
    letterSpacing = LetterSpacingNormal,
    localeList = LocaleList.Current
)

val MonoSmall = TextStyle(
    fontFamily = FontFamilyMono,
    fontWeight = WeightRegular,
    fontSize = SizeBodySmall,
    lineHeight = SizeBodySmall * LineHeightNormal,
    letterSpacing = LetterSpacingNormal,
    localeList = LocaleList.Current
)

// Arabic Variants (same scale, different font family)
fun TextStyle.arabic(): TextStyle = copy(
    fontFamily = FontFamilyArabic,
    fontWeight = if (fontWeight == WeightLight || fontWeight == WeightRegular) WeightRegular else fontWeight
)

// Material 3 Typography Composition
val SanadTypography = Typography(
    displayLarge = DisplayLarge,
    displayMedium = DisplayMedium,
    displaySmall = DisplaySmall,
    headlineLarge = HeadlineLarge,
    headlineMedium = HeadlineMedium,
    headlineSmall = HeadlineSmall,
    titleLarge = TitleLarge,
    titleMedium = TitleMedium,
    titleSmall = TitleSmall,
    bodyLarge = BodyLarge,
    bodyMedium = BodyMedium,
    bodySmall = BodySmall,
    labelLarge = LabelLarge,
    labelMedium = LabelMedium,
    labelSmall = LabelSmall,
)