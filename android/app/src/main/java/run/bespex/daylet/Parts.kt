package run.bespex.daylet

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.layout.FirstBaseline
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.roundToInt

// ---- logo ---------------------------------------------------------------------------------------

/** The name DAYLET as drawn by kit/tools/logo-paths.py (Noto Sans Regular, size 56, spacing 9). */
private const val NAME =
    "M45.46 43.62Q45.46 53.75 39.95 58.88Q34.43 64 24.58 64H13.43V24.02H25.75Q31.8 24.02 36.22 26.26Q40.65 28.5 43.06 32.84Q45.46 37.18 45.46 43.62ZM40.14 43.78Q40.14 35.78 36.2 32.05Q32.25 28.33 25.02 28.33H18.47V59.69H23.9Q40.14 59.69 40.14 43.78ZM88.4 64 83.58 51.62H67.74L62.98 64H57.88L73.5 23.85H78.04L93.61 64ZM77.59 35.05Q77.42 34.6 77.03 33.42Q76.64 32.25 76.28 30.99Q75.91 29.73 75.69 29.06Q75.3 30.79 74.79 32.44Q74.29 34.1 73.95 35.05L69.42 47.14H82.07ZM118.51 43.67 128.93 24.02H134.36L121.03 48.49V64H115.99V48.71L102.66 24.02H108.15ZM148.79 64V24.02H153.83V59.52H171.3V64ZM209.48 64H187.14V24.02H209.48V28.44H192.18V40.93H208.47V45.3H192.18V59.58H209.48ZM239.93 64H234.89V28.44H222.4V24.02H252.36V28.44H239.93Z"

private val namePath: Path = PathParser().parsePathString(NAME).toPath()
/** The typeface of the name and how large it is drawn (56 of the 112 units that are 40 dp high). */
val LogoFont = FontFamily(Font(R.font.noto_sans_regular), Font(R.font.noto_sans_bold, FontWeight.Bold))
val LogoTextSize = 20.dp

private val backPath: Path = PathParser().parsePathString("M62 22L33 51L62 80").toPath()

/**
 * The logo as on the desktop (`desktop/src/lib/ui/Logo.svelte`): before the name the sign of what a
 * tap does, in the accent: the magnifier opens the search, on a sub-view an angle leads back. The
 * stroke underlines "DAY". The name stands at the same place either way.
 */
@Composable
fun Logo(
    back: Boolean,
    label: String,
    modifier: Modifier = Modifier,
    ink: Color = dl.ink,
    accent: Color = dl.accent,
    onClick: () -> Unit,
) {
    Box(
        modifier
            .clip(RoundedCornerShape(10.dp))
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = "Daylet, $label" }
            .padding(horizontal = 4.dp, vertical = 4.dp),
    ) {
        // as high as Tasqlet's logo (40 dp), so the apps of the kit look alike
        Canvas(
            Modifier
                .layout { measurable, constraints ->
                    // the name's baseline (y 64 of 112), so text can stand on the same line
                    val c = measurable.measure(constraints)
                    layout(c.width, c.height, mapOf(FirstBaseline to (c.height * 64f / 112f).roundToInt())) { c.place(0, 0) }
                }
                .height(40.dp)
                .aspectRatio(372f / 112f),
        ) {
            val k = size.width / 372f
            withTransform({ scale(k, k, Offset.Zero) }) {
                val stroke = Stroke(width = 6.5f, cap = StrokeCap.Round, join = StrokeJoin.Round)
                if (back) {
                    drawPath(backPath, accent, style = stroke)
                } else {
                    drawCircle(accent, radius = 23f, center = Offset(34f, 45f), style = stroke)
                    drawLine(accent, Offset(50.3f, 61.3f), Offset(66f, 77f), 6.5f, StrokeCap.Round)
                }
                drawLine(accent, Offset(84.7f, 80f), Offset(199.1f, 80f), 6.5f, StrokeCap.Round)
                translate(68f, 0f) { drawPath(namePath, ink) }
            }
        }
    }
}

/**
 * The logo for the rail of a wide window (kit `BREITE-FENSTER.md`): only the sign (magnifier, or the angle with [back]), with
 * [name] the word drawn small below it with its accent stroke under "DAY".
 */
@Composable
fun RailLogo(back: Boolean, label: String, modifier: Modifier = Modifier, name: Boolean = false, onClick: () -> Unit) {
    val p = dl
    Box(
        modifier
            .width(if (name) 72.dp else 48.dp)
            .heightIn(min = 48.dp)
            .clip(RoundedCornerShape(10.dp))
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = "Daylet, $label" },
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.width(if (name) 64.dp else 28.dp).height(if (name) 44.dp else 28.dp)) {
            // The sign spans x 11…66 and y 22…80 of the drawing; it is scaled to [sign] and centred at the top.
            val sign = if (name) 26.dp.toPx() else size.height
            val s = sign / 58f
            val ox = size.width / 2 - 38.5f * s
            val oy = -22f * s
            withTransform({ translate(ox, oy); scale(s, s, Offset.Zero) }) {
                val stroke = Stroke(width = 6.5f, cap = StrokeCap.Round, join = StrokeJoin.Round)
                if (back) drawPath(backPath, p.accent, style = stroke)
                else {
                    drawCircle(p.accent, radius = 23f, center = Offset(34f, 45f), style = stroke)
                    drawLine(p.accent, Offset(50.3f, 61.3f), Offset(66f, 77f), 6.5f, StrokeCap.Round)
                }
            }
            if (name) {
                // The word spans x 13.4…252.4 and y 24…64 of the drawing (before it is moved right for the sign).
                val n = size.width / 246f
                val nx = (size.width - 239f * n) / 2 - 13.4f * n
                val ny = size.height - 83f * n
                withTransform({ translate(nx, ny); scale(n, n, Offset.Zero) }) {
                    drawPath(namePath, p.ink)
                    drawLine(p.accent, Offset(16.7f, 80f), Offset(131.1f, 80f), 6.5f, StrokeCap.Round)
                }
            }
        }
    }
}

// ---- sun ----------------------------------------------------------------------------------------

/**
 * One daylight bar: the frame in the accent, appointments as darker blocks, a grey veil while
 * shadow is open, grey for a day that is over. At [now] (minutes since midnight) what has passed
 * fades and a marker stands out above and below the bar, ringed in the background so it shows on
 * appointments too.
 */
@Composable
fun SunBar(sun: Sun, shadow: Boolean, past: Boolean = false, now: Int? = null, height: Int = 12) {
    val p = dl
    val shape = RoundedCornerShape(50)
    Canvas(
        Modifier
            .fillMaxWidth()
            .height(height.dp)
            .then(if (past) Modifier else Modifier.dropShadow(shape, Shadow(radius = 8.dp, color = p.glow))),
    ) {
        val span = (sun.frameEnd - sun.frameStart).coerceAtLeast(1).toFloat()
        fun x(m: Int) = ((m - sun.frameStart).coerceIn(0, span.toInt()) / span) * size.width
        val r = CornerRadius(size.height / 2, size.height / 2)
        val outline = Path().apply {
            addRoundRect(androidx.compose.ui.geometry.RoundRect(0f, 0f, size.width, size.height, r))
        }
        clipPath(outline) {
            if (past) drawRect(p.lineStrong) else drawRect(p.sunBrush)
            for (b in sun.busy) {
                val (s, e) = b[0] to b[1]
                drawRect(
                    if (past) p.ink3 else p.busy,
                    topLeft = Offset(x(s), 0f),
                    size = Size(x(e) - x(s), size.height),
                )
            }
            if (now != null && now > sun.frameStart) {
                drawRect(p.bg.copy(alpha = 0.45f), size = Size(x(now), size.height))
            }
            if (shadow && !past) drawRect(p.shadow.copy(alpha = p.veil))
        }
        if (now != null && now > sun.frameStart && now < sun.frameEnd) {
            val mx = x(now)
            val reach = 5.dp.toPx()
            val top = Offset(mx, -reach)
            val bottom = Offset(mx, size.height + reach)
            drawLine(p.bg, top, bottom, 5.dp.toPx(), StrokeCap.Round)
            drawLine(p.ink, top, bottom, 2.5.dp.toPx(), StrokeCap.Round)
            drawCircle(p.bg, 5.dp.toPx(), bottom)
            drawCircle(p.ink, 3.5.dp.toPx(), bottom)
        }
    }
}

// ---- rows ---------------------------------------------------------------------------------------

/** The zone heading: HEUTE, VORAUS, with a count on the right. */
@Composable
fun ZoneTitle(text: String, right: String = "") {
    val p = dl
    Row(Modifier.fillMaxWidth().padding(top = 18.dp, bottom = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(
            text.uppercase(),
            style = TextStyle(fontSize = 12.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.2.sp, color = p.ink2),
            modifier = Modifier.weight(1f),
        )
        if (right.isNotEmpty()) Text(right, fontSize = 12.sp, color = p.ink3)
    }
}

/** A check box drawn in the accent. */
@Composable
fun Check(
    done: Boolean,
    label: String,
    width: Dp = 38.dp,
    accent: Color = dl.accent,
    lineStrong: Color = dl.lineStrong,
    onAccent: Color = dl.onAccent,
    onToggle: () -> Unit,
) {
    // Flush with the text above it; the touch target reaches past the box to the right.
    Box(
        Modifier
            .size(width = width, height = 44.dp)
            .clip(RoundedCornerShape(8.dp))
            .clickable(role = Role.Checkbox, onClick = onToggle)
            .semantics { contentDescription = label },
        contentAlignment = Alignment.CenterStart,
    ) {
        Box(
            Modifier
                .size(20.dp)
                .clip(RoundedCornerShape(5.dp))
                .background(if (done) accent else Color.Transparent)
                .border(1.5.dp, if (done) accent else lineStrong, RoundedCornerShape(5.dp)),
            contentAlignment = Alignment.Center,
        ) {
            if (done) {
                Canvas(Modifier.size(14.dp)) {
                    val k = size.width / 24f
                    val tick = Path().apply {
                        moveTo(5 * k, 12 * k); lineTo(10 * k, 17 * k); lineTo(20 * k, 7 * k)
                    }
                    drawPath(tick, onAccent, style = Stroke(3 * k, cap = StrokeCap.Round, join = StrokeJoin.Round))
                }
            }
        }
    }
}

/**
 * One preparation: a check box and a name, a small note below, and the one move that fits: ↑ to
 * take it to the viewed day, ↓ to lay a resolution back to *Voraus*. On the phone both stay
 * visible (no hover), but quiet.
 */
@Composable
fun PrepRow(
    title: String,
    done: Boolean,
    note: String = "",
    noteAccent: Boolean = false,
    up: String = "",
    down: Boolean = false,
    /** The column of the box: as wide as that of the times where it stands for itself. */
    box: Dp = 38.dp,
    ink: Color = dl.ink,
    ink3: Color = dl.ink3,
    accent: Color = dl.accent,
    accentInk: Color = dl.accentInk,
    lineStrong: Color = dl.lineStrong,
    onAccent: Color = dl.onAccent,
    /** Done strikes out the name. */
    strike: Boolean = true,
    onToggle: () -> Unit,
    /** Show the preparation; a tap on the name does not tick it. */
    onOpen: (() -> Unit)? = null,
    onUp: () -> Unit = {},
    onDown: () -> Unit = {},
) {
    Row(Modifier.fillMaxWidth().heightIn(min = 44.dp), verticalAlignment = Alignment.CenterVertically) {
        Check(done, title, box, accent = accent, lineStrong = lineStrong, onAccent = onAccent, onToggle = onToggle)
        Column(
            Modifier
                .weight(1f)
                .then(if (onOpen == null) Modifier else Modifier.clickable(role = Role.Button, onClickLabel = "Vorbereitung ansehen", onClick = onOpen))
                .heightIn(min = 44.dp)
                .padding(vertical = 4.dp),
            verticalArrangement = Arrangement.Center,
        ) {
            Text(
                title,
                fontSize = 16.sp,
                color = if (done && strike) ink3 else ink,
                textDecoration = if (done && strike) TextDecoration.LineThrough else null,
            )
            if (note.isNotEmpty()) {
                Text(note, fontSize = 13.sp, color = if (noteAccent) accentInk else ink3, maxLines = 2, overflow = TextOverflow.Ellipsis)
            }
        }
        if (up.isNotEmpty() && !done) Quiet("↑ $up", "Für $up vornehmen", onUp, color = accentInk)
        if (down) Quiet("↓", "Zurück nach Voraus", onDown)
    }
}

/** A small text button that stays in the background until needed. */
@Composable
fun Quiet(text: String, label: String, onClick: () -> Unit, color: Color = dl.ink2) {
    Box(
        Modifier
            .heightIn(min = 40.dp)
            .clip(RoundedCornerShape(8.dp))
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label }
            .padding(horizontal = 10.dp),
        contentAlignment = Alignment.Center,
    ) { Text(text, fontSize = 13.sp, color = color) }
}

/** The filled button of the accent: Übernehmen, Dazu. */
@Composable
fun Fill(text: String, onClick: () -> Unit, enabled: Boolean = true) {
    val p = dl
    Box(
        Modifier
            .heightIn(min = 40.dp)
            .clip(RoundedCornerShape(10.dp))
            .background(if (enabled) p.accentFill else p.lineStrong)
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .padding(horizontal = 16.dp),
        contentAlignment = Alignment.Center,
    ) { Text(text, fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = p.onAccent) }
}

/** The signs on the left edge of a sheet, in a square of 24. */
object Icons {
    const val Clock = "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0 -18M12 7v5l3 2"
    const val Pin = "M12 21s7-6.2 7-11.5A7 7 0 0 0 5 9.5C5 14.8 12 21 12 21zM12 7.1a2.4 2.4 0 1 0 0 4.8a2.4 2.4 0 1 0 0 -4.8"
    const val Bell = "M6 16V11a6 6 0 0 1 12 0v5l1.500 2h-15zM10 21h4"
    const val Note = "M5 6h14M5 12h14M5 18h8"
    const val Again = "M5 11a7 7 0 0 1 12-4l2 2M19 5v4h-4M19 13a7 7 0 0 1-12 4l-2-2M5 19v-4h4"
    const val Calendar = "M5 6h14v14H5zM5 10h14M9 3v4M15 3v4"

    /** Light and dark: a disc, half and half. */
    const val Contrast = "M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0zM12 4v16M15 5.200v13.600M18 7v10"
    const val Next = "M9 5l7 7-7 7"

    /** The sun over the horizon, as on the app's icon; the sun is the part that lives. */
    const val Horizon = "M3 17h18M12 5.500v2.500M5 9l1.700 1.700M19 9l-1.700 1.700M7.500 20.500h9"
    const val HorizonSun = "M7.500 17a4.500 4.500 0 0 1 9 0"

    /** Away. */
    const val Train = "M8 3h8a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3h-8a3 3 0 0 1-3-3v-8a3 3 0 0 1 3-3zM5 11h14M9 14h.010M15 14h.010M8 17l-2 4M16 17l2 4"

    const val Link = "M10 14a4 4 0 0 0 5.700 0l3-3a4 4 0 0 0-5.700-5.700l-1 1M14 10a4 4 0 0 0-5.700 0l-3 3a4 4 0 0 0 5.700 5.700l1-1"

    /** Free time: it fits; the tick is the part that lives. */
    const val Free = "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0 -18"
    const val FreeCheck = "M8 12.500l3 3 5.500-6"

    /** Two bubbles: ask the others. */
    const val Ask = "M5.500 4h8A2.500 2.500 0 0 1 16 6.500v3A2.500 2.500 0 0 1 13.500 12H8l-4 3V6.500M4 6.500A1.500 2.500 0 0 1 5.500 4M19 9.500A1.500 1.500 0 0 1 20.500 11v9.500L17 18h-5.500A2 2 0 0 1 9.500 16"

    /** A type is a label; its hole is the part that lives in the bottom bar. */
    const val Tag = "M4 5.500A1.500 1.500 0 0 1 5.500 4H12l8 8a1.500 1.500 0 0 1 0 2.100L14.100 20a1.500 1.500 0 0 1-2.100 0L4 12z"
    const val TagHole = "M10.200 8.500a1.700 1.700 0 1 1-3.400 0 1.700 1.700 0 0 1 3.400 0z"

    /** The kit's two sliders, one knob for itself. */
    const val Sliders = "M4 7h9M19 7h1M4 17h1M11 17h9M10.200 17a2.200 2.200 0 1 1-4.400 0 2.200 2.200 0 0 1 4.400 0z"
    const val SlidersKnob = "M18.200 7a2.200 2.200 0 1 1-4.400 0 2.200 2.200 0 0 1 4.400 0z"
}

@Composable
fun LineIcon(path: String, modifier: Modifier = Modifier, size: Dp = 20.dp, color: Color = dl.ink3) {
    val drawn = remember(path) { PathParser().parsePathString(path).toPath() }
    Box(modifier) {
        Canvas(Modifier.size(size)) {
            val k = this.size.width / 24f
            withTransform({ scale(k, k, Offset.Zero) }) {
                drawPath(drawn, color, style = Stroke(1.7f, cap = StrokeCap.Round, join = StrokeJoin.Round))
            }
        }
    }
}

/** A button at the foot of a sheet; at most one of them is [filled]. */
@Composable
fun SheetButton(text: String, modifier: Modifier = Modifier, filled: Boolean = false, enabled: Boolean = true, onClick: () -> Unit) {
    val p = dl
    val shape = RoundedCornerShape(14.dp)
    Box(
        modifier
            .heightIn(min = 48.dp)
            .alpha(if (enabled) 1f else 0.4f)
            .clip(shape)
            .then(if (filled) Modifier.background(p.accentFill) else Modifier.background(p.raised).border(1.dp, p.line, shape))
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 6.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(text, fontSize = 16.sp, fontWeight = FontWeight.Medium, color = if (filled) p.onAccent else p.ink, textAlign = TextAlign.Center)
    }
}

// ---- suggestion ---------------------------------------------------------------------------------

/**
 * The one suggestion card (app-beschreibung.md §3): what and when, why, the type's preparations
 * to choose, *Übernehmen* or *Ignorieren*. Nothing happens without consent.
 */
@Composable
fun SuggestionCard(s: Suggestion, onAccept: (List<Int>) -> Unit, onDismiss: () -> Unit) {
    val p = dl
    val chosen = remember(s.uid, s.date) { mutableStateListOf<Int>().apply { addAll(s.preparations.indices) } }
    Column(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(p.accentSoft)
            .border(1.dp, p.accent.copy(alpha = 0.35f), RoundedCornerShape(14.dp))
            .padding(start = 14.dp, end = 10.dp, top = 12.dp, bottom = 8.dp),
    ) {
        Text("Vorschlag · ${s.typeName}", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = p.accentInk)
        Spacer(Modifier.height(2.dp))
        // one text, so a long title wraps with its date behind it instead of squeezing the date
        Text(
            buildAnnotatedString {
                withStyle(SpanStyle(fontSize = 16.sp, fontWeight = FontWeight.SemiBold, color = p.ink)) { append(s.title) }
                withStyle(SpanStyle(fontSize = 14.sp, color = p.ink2)) {
                    append("\u00A0(${Words.shortDate(s.date).replace(",", "").replace(" ", "\u00A0")})")
                }
            },
        )
        Text(Words.reason(s.reason), fontSize = 13.sp, color = p.ink2)
        Spacer(Modifier.height(4.dp))
        s.preparations.forEachIndexed { i, prep ->
            val on = i in chosen
            Row(
                Modifier.fillMaxWidth().padding(start = 0.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(Modifier.padding(start = 0.dp)) {
                    Check(on, prep.title) { if (on) chosen.remove(i) else chosen.add(i) }
                }
                Text(prep.title, fontSize = 15.sp, color = p.ink, modifier = Modifier.weight(1f, fill = false))
                Text("  ${Words.lead(prep.lead)}", fontSize = 12.sp, color = p.ink3)
            }
        }
        Row(
            Modifier.fillMaxWidth().padding(top = 4.dp),
            horizontalArrangement = Arrangement.End,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Quiet("Ignorieren", "Vorschlag ignorieren", onDismiss)
            Spacer(Modifier.width(6.dp))
            Fill("Übernehmen", { onAccept(chosen.sorted()) }, enabled = chosen.isNotEmpty())
        }
    }
}

// ---- free and away ------------------------------------------------------------------------------

/** The two questions about an entry, independent of each other; none chosen beforehand. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun AbsenceToggles(free: Boolean, away: Boolean, modifier: Modifier = Modifier, onChange: (Boolean, Boolean) -> Unit) {
    FlowRow(
        modifier,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        AbsenceToggle("Ich habe frei", free, { Text(SUN, fontSize = 15.sp, color = dl.ink) }) { onChange(it, away) }
        AbsenceToggle("Ich bin weg", away, { LineIcon(Icons.Train, size = 17.dp, color = dl.ink) }) { onChange(free, it) }
    }
}

/** A sun as a letter, not as an emoji. */
const val SUN = "\u2600\uFE0E"

@Composable
private fun AbsenceToggle(text: String, on: Boolean, icon: @Composable () -> Unit, onToggle: (Boolean) -> Unit) {
    val p = dl
    Row(
        Modifier
            .heightIn(min = 40.dp)
            .clip(CircleShape)
            .background(if (on) lerp(p.bg, p.free, 0.16f) else p.bg)
            .border(if (on) 1.5.dp else 1.dp, if (on) p.free else p.lineStrong, CircleShape)
            .toggleable(on, role = Role.Checkbox, onValueChange = onToggle)
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        icon()
        Text(text, fontSize = 15.sp, fontWeight = if (on) FontWeight.SemiBold else FontWeight.Normal, color = p.ink, maxLines = 1)
    }
}

/**
 * Asks about one entry whether the user is free and whether they are away, also to change the answer
 * later (app-beschreibung.md §2, *Frei und weg*). Choosing nothing is an answer as well.
 */
@Composable
fun AbsenceCard(s: AbsenceSpan, today: String, onAnswer: (Boolean, Boolean) -> Unit) {
    val p = dl
    var free by remember(s) { mutableStateOf(s.free) }
    var away by remember(s) { mutableStateOf(s.away) }
    val shape = RoundedCornerShape(14.dp)
    Column(
        Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(lerp(p.bg, p.free, 0.07f))
            .border(1.dp, p.free.copy(alpha = 0.45f), shape)
            .padding(start = 14.dp, end = 10.dp, top = 12.dp, bottom = 8.dp),
    ) {
        if (!s.answered) Text("Kurz gefragt", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = p.free)
        Text(s.title, fontSize = 16.sp, fontWeight = FontWeight.SemiBold, color = p.ink)
        Text(Words.spanDays(s, today), fontSize = 14.sp, color = p.ink2)
        AbsenceToggles(free, away, Modifier.padding(top = 8.dp)) { f, a -> free = f; away = a }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
            val done = if (free || away) "Fertig" else "Nichts davon"
            Quiet(done, done, { onAnswer(free, away) }, color = p.accentInk)
        }
    }
}

// ---- notice -------------------------------------------------------------------------------------

/** The short notice at the bottom, dark in both modes, with *Rückgängig* where there is one. */
@Composable
fun NoticeBar(n: Notice, onUndo: () -> Unit) {
    val p = dl
    Row(
        Modifier
            .clip(RoundedCornerShape(12.dp))
            .background(p.toast)
            .padding(start = 16.dp, end = 6.dp)
            .heightIn(min = 48.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(n.text, fontSize = 14.sp, color = p.onToast, modifier = Modifier.weight(1f, fill = false).padding(vertical = 8.dp).padding(end = 10.dp))
        if (n.undo != null) Quiet("Rückgängig", "Rückgängig", onUndo, color = p.toastAction)
        else Spacer(Modifier.width(10.dp))
    }
}
