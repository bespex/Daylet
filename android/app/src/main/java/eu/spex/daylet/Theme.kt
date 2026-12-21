package eu.spex.daylet

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp

/**
 * The colour roles of the desktop (`--sx-*` of the kit) for the phone, in Daylet's two themes:
 * Sonne (light) and Venus (dark), the kit's "auto" pair. `desktop/tools/themes.mjs` writes them from
 * `@bespex/themes` into `Palette.gen.kt`; change them in the kit, not here.
 */
@Immutable
data class Palette(
    val dark: Boolean,
    val bg: Color,
    val panel: Color,
    val raised: Color,
    val field: Color,
    val line: Color,
    val lineStrong: Color,
    val hover: Color,
    val ink: Color,
    val ink2: Color,
    val ink3: Color,
    /** The sun: bars, sun lines, the logo's mark. */
    val accent: Color,
    val accentInk: Color,
    val accentSoft: Color,
    /** Buttons in the accent, with [onAccent] on them. */
    val accentFill: Color,
    val onAccent: Color,
    /** The cool grey of shadow (`--dl-shadow`). */
    val shadow: Color,
    /** Appointments in the sun bar (`--dl-busy`). */
    val busy: Color,
    val toast: Color,
    val onToast: Color,
    val toastAction: Color,
) {
    // The sun's light, as in the desktop's app.css: a brighter, yellower midday in the bar, a soft
    // glow around it, a golden sheen in the band, a veil of open shadow that only dims it a little.

    /** The middle of the sun bar. */
    val noon: Color get() = if (dark) lerp(accent, Color(0xFFFFE08A), 0.25f) else lerp(accent, Color(0xFFFFC83A), 0.6f)

    /** Around the sun bar. */
    val glow: Color get() = accent.copy(alpha = if (dark) 0.3f else 0.45f)

    /** The top of the sun band, fading to the page below. */
    val band: Color get() = if (dark) lerp(bg, accent, 0.11f) else lerp(bg, Color(0xFFFFCF4A), 0.22f)

    /** A sheet over the page: in the dark a little lighter, or its edge would be lost. */
    val sheet: Color get() = if (dark) panel else bg

    /** Days off: the bracket in the week, apart from the gold of the sunshine (`--dl-free`). */
    val free: Color get() = if (dark) Color(0xFF6CC0B7) else Color(0xFF2F8079)

    /** How much the grey of open shadow dims the bar. */
    val veil: Float get() = if (dark) 0.2f else 0.12f

    /** The sun across a bar or line: accent, midday, accent. */
    val sunBrush: Brush get() = Brush.horizontalGradient(listOf(accent, noon, accent))
}

/** Atmospheric colors for the zoomed-in day view (morning sun, afternoon/evening sun, night & moon). */
@Immutable
data class PhaseColors(
    val bandTop: Color,
    val bandMid: Color,
    val bandBottom: Color,
    val canvas: Color,
    val card: Color,
    val cardBorder: Color,
    val accent: Color,
    val accentSoft: Color,
    val ink: Color,
    val ink2: Color,
    val ink3: Color,
    val glow: Color,
    val darkChrome: Boolean,
)

fun Palette.phaseColors(phase: DayPhase): PhaseColors = when (phase) {
    DayPhase.Morning -> if (!dark) PhaseColors(
        bandTop = Color(0xFFFFE6B8),
        bandMid = Color(0xFFF9D198),
        bandBottom = Color(0xFFFBE4BC),
        canvas = Color(0xFFFAF3E6),
        card = Color(0xFFFFFDF8),
        cardBorder = Color(0xFFEDD8B4),
        accent = Color(0xFFCC6F00),
        accentSoft = Color(0xFFFDE8BE),
        ink = Color(0xFF332619),
        ink2 = Color(0xFF624F3C),
        ink3 = Color(0xFF836E59),
        glow = Color(0x47EE9822),
        darkChrome = false,
    ) else PhaseColors(
        bandTop = Color(0xFF3A2718),
        bandMid = Color(0xFF2B1F1B),
        bandBottom = Color(0xFF1E1819),
        canvas = Color(0xFF1C1718),
        card = Color(0xFF282020),
        cardBorder = Color(0xFF433227),
        accent = Color(0xFFF4B64C),
        accentSoft = Color(0xFF433018),
        ink = Color(0xFFF0E4D2),
        ink2 = Color(0xFFC6B6A2),
        ink3 = Color(0xFF9C8D7C),
        glow = Color(0x38F4B64C),
        darkChrome = false,
    )
    DayPhase.Afternoon -> if (!dark) PhaseColors(
        bandTop = Color(0xFFF6C278),
        bandMid = Color(0xFFEE9F56),
        bandBottom = Color(0xFFF5CCA0),
        canvas = Color(0xFFFAF1E2),
        card = Color(0xFFFFFBF3),
        cardBorder = Color(0xFFEBC79B),
        accent = Color(0xFFB54E0B),
        accentSoft = Color(0xFFFBE0BA),
        ink = Color(0xFF352113),
        ink2 = Color(0xFF684630),
        ink3 = Color(0xFF8C664D),
        glow = Color(0x4DE27222),
        darkChrome = false,
    ) else PhaseColors(
        bandTop = Color(0xFF442416),
        bandMid = Color(0xFF2E1B18),
        bandBottom = Color(0xFF1D1618),
        canvas = Color(0xFF1C1618),
        card = Color(0xFF291F20),
        cardBorder = Color(0xFF4D2F22),
        accent = Color(0xFFF39A42),
        accentSoft = Color(0xFF482817),
        ink = Color(0xFFF3E4D3),
        ink2 = Color(0xFFC9B09C),
        ink3 = Color(0xFF9E8472),
        glow = Color(0x40F39A42),
        darkChrome = false,
    )
    DayPhase.Evening -> PhaseColors(
        bandTop = Color(0xFF141B30),
        bandMid = Color(0xFF1E2640),
        bandBottom = Color(0xFF232C4A),
        canvas = Color(0xFF151B2C),
        card = Color(0xFF212942),
        cardBorder = Color(0xFF323C5C),
        accent = Color(0xFFECC46C),
        accentSoft = Color(0xFF2E344E),
        ink = Color(0xFFF2EAD9),
        ink2 = Color(0xFFC0C4D4),
        ink3 = Color(0xFF8B93AE),
        glow = Color(0x38ECC46C),
        darkChrome = true,
    )
}

private val Light = Sonne
private val Dark = Venus

val LocalPalette = staticCompositionLocalOf { Light }

/** Shortcut for the current palette. */
val dl: Palette @Composable get() = LocalPalette.current

@Composable
fun DayletTheme(content: @Composable () -> Unit) {
    val dark = isSystemInDarkTheme()
    val p = if (dark) Dark else Light
    val scheme = (if (dark) darkColorScheme() else lightColorScheme()).copy(
        primary = p.accent, onPrimary = p.onAccent, background = p.bg, onBackground = p.ink,
        surface = p.bg, onSurface = p.ink, onSurfaceVariant = p.ink2, surfaceContainer = p.raised,
        outline = p.lineStrong, outlineVariant = p.line,
    )
    CompositionLocalProvider(LocalPalette provides p) {
        MaterialTheme(colorScheme = scheme, content = content)
    }
}
