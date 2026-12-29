package dev.opensynth.app

import android.graphics.Color

/**
 * Mirrors all 7 switchable OpenSynth Desktop skins on Android (led by OmniFX Obsidian Studio)
 * so the user gets the exact same visual language across Desktop VST3/CLAP/Standalone & Android.
 */
enum class OpenSynthSkin(
    val label: String,
    val bgColor: Int,
    val keyPadColor: Int,
    val gridColor: Int,
    val touchFillColor: Int,
    val touchRingColor: Int,
    val barTextColor: Int,
) {
    OMNIFX_OBSIDIAN(
        label = "OmniFX Studio",
        bgColor = Color.rgb(21, 23, 28),
        keyPadColor = Color.argb(40, 212, 175, 110),
        gridColor = Color.argb(120, 46, 49, 56),
        touchFillColor = Color.argb(145, 56, 189, 248),
        touchRingColor = Color.argb(235, 245, 158, 11),
        barTextColor = Color.rgb(238, 242, 248),
    ),
    LIQUID_GLASS(
        label = "Liquid Glass",
        bgColor = Color.rgb(12, 16, 28),
        keyPadColor = Color.argb(48, 72, 224, 255),
        gridColor = Color.argb(120, 98, 178, 255),
        touchFillColor = Color.argb(145, 72, 224, 255),
        touchRingColor = Color.argb(235, 232, 121, 249),
        barTextColor = Color.rgb(240, 248, 255),
    ),
    REASON_3D_RACK(
        label = "Reason 3D",
        bgColor = Color.rgb(24, 24, 26),
        keyPadColor = Color.argb(55, 86, 88, 94),
        gridColor = Color.argb(150, 120, 122, 130),
        touchFillColor = Color.argb(150, 245, 158, 11),
        touchRingColor = Color.argb(235, 239, 68, 68),
        barTextColor = Color.rgb(242, 236, 224),
    ),
    VITAL_SERUM(
        label = "Vital/Serum",
        bgColor = Color.rgb(17, 20, 26),
        keyPadColor = Color.argb(45, 0, 212, 255),
        gridColor = Color.argb(130, 58, 66, 84),
        touchFillColor = Color.argb(150, 0, 212, 255),
        touchRingColor = Color.argb(235, 132, 240, 68),
        barTextColor = Color.rgb(236, 242, 252),
    ),
    SWISS_MINIMALIST(
        label = "Swiss Minimal",
        bgColor = Color.rgb(242, 240, 234),
        keyPadColor = Color.argb(38, 22, 24, 28),
        gridColor = Color.argb(120, 160, 156, 148),
        touchFillColor = Color.argb(140, 255, 76, 24),
        touchRingColor = Color.argb(235, 28, 92, 224),
        barTextColor = Color.rgb(22, 24, 28),
    ),
    CYBER_BIOLUMINESCENT(
        label = "Cyber Bio",
        bgColor = Color.rgb(9, 10, 22),
        keyPadColor = Color.argb(45, 45, 236, 198),
        gridColor = Color.argb(125, 168, 85, 247),
        touchFillColor = Color.argb(150, 45, 236, 198),
        touchRingColor = Color.argb(235, 250, 186, 48),
        barTextColor = Color.rgb(232, 248, 255),
    ),
    BLACK_GOLD_ACRYLIC(
        label = "Black & Gold",
        bgColor = Color.rgb(12, 13, 16),
        keyPadColor = Color.argb(45, 232, 190, 92),
        gridColor = Color.argb(150, 196, 158, 72),
        touchFillColor = Color.argb(150, 45, 212, 160),
        touchRingColor = Color.argb(235, 232, 190, 92),
        barTextColor = Color.rgb(245, 238, 220),
    ),
}
