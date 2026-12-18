package eu.spex.daylet

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp

/**
 * The colour roles of the desktop (`--sx-*` of the kit) for the phone, in Daylet's two themes:
 * Sonne (light) and Venus (dark). The values come from the files in `desktop/themes/` through the kit's
 * rules (`desktop/tools/themes.mjs` writes `Palette.gen.kt`); change them there, not here.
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
    /** The sun band behind the bar: a breath of the accent on the page. */
    val band: Color get() = lerp(bg, accent, if (dark) 0.06f else 0.07f)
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
