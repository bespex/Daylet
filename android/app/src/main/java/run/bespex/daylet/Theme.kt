package run.bespex.daylet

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
