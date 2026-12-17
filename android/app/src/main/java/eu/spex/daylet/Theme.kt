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
 * The colour roles of the desktop (`--sx-*` of the kit) for the phone. The neutrals follow the kit
 * theme "Düne"; the accent is Daylet's sun gold of app-beschreibung.md §7 (light `#c97b08`, dark
 * `#f0a82e`), not Düne's brown: so the two apps side by side show both, until the theme is decided.
 */
@Immutable
data class Palette(
    val dark: Boolean,
    val bg: Color,
    val panel: Color,
    val raised: Color,
    val line: Color,
    val lineStrong: Color,
    val hover: Color,
    val ink: Color,
    val ink2: Color,
    val ink3: Color,
    val accent: Color,
    val accentInk: Color,
    val accentSoft: Color,
    val onAccent: Color,
    /** The cool grey of shadow (`--dl-shadow`). */
    val shadow: Color,
    val toast: Color,
    val onToast: Color,
    val toastAction: Color,
) {
    /** The sun band behind the bar: a breath of the accent on the page. */
    val band: Color get() = lerp(bg, accent, if (dark) 0.06f else 0.07f)

    /** Appointments in the daylight bar: darker than the sun in both modes. */
    val busy: Color get() = if (dark) lerp(accent, bg, 0.55f) else lerp(accent, ink, 0.45f)
}

private val Light = Palette(
    dark = false,
    bg = Color(0xFFFDFBF7), panel = Color(0xFFF5F1EA), raised = Color(0xFFFBF8F3),
    line = Color(0xFFE3D9CC), lineStrong = Color(0xFFCBBFAB), hover = Color(0xFFF0E9DF),
    ink = Color(0xFF271D15), ink2 = Color(0xFF5F5349), ink3 = Color(0xFF85786E),
    accent = Color(0xFFC97B08), accentInk = Color(0xFF8F5600), accentSoft = Color(0xFFF8EBD6),
    onAccent = Color(0xFFFFFFFF), shadow = Color(0xFF7D8BA0),
    toast = Color(0xFF2E261F), onToast = Color(0xFFFFFFFF), toastAction = Color(0xFFF0A82E),
)

private val Dark = Palette(
    dark = true,
    bg = Color(0xFF17130F), panel = Color(0xFF201B16), raised = Color(0xFF29231D),
    line = Color(0xFF3A3129), lineStrong = Color(0xFF4F443A), hover = Color(0xFF2E2720),
    ink = Color(0xFFF3ECE4), ink2 = Color(0xFFC6BAAD), ink3 = Color(0xFF928577),
    accent = Color(0xFFF0A82E), accentInk = Color(0xFFF3B54E), accentSoft = Color(0xFF3B2D17),
    onAccent = Color(0xFF1C1206), shadow = Color(0xFF8C99AD),
    toast = Color(0xFF3A322A), onToast = Color(0xFFFFFFFF), toastAction = Color(0xFFF0A82E),
)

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
