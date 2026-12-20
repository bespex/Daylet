package eu.spex.daylet

import eu.spex.daylet.kit.MainRail
import eu.spex.daylet.kit.RailTab

import android.view.HapticFeedbackConstants
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * The bottom bar as in Tasqlet and Maillet: the round "+" in the middle, two tabs on either side, a
 * hairline above. On the left *Tag*, always today, and *Ausblick*; on the right *Typen* and
 * *Einstellungen* ([alert]: the calendars cannot be read).
 */
@Composable
fun BottomBar(page: Page, alert: Boolean, onPage: (Page) -> Unit, onNew: () -> Unit) {
    val p = dl
    Row(
        Modifier
            .fillMaxWidth()
            .background(p.bg)
            .drawBehind { drawLine(p.line, Offset(0f, 0f), Offset(size.width, 0f), 1.dp.toPx()) }
            .navigationBarsPadding()
            .padding(horizontal = 4.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Tab("Tag", "Tag, heute", page == Page.Day || page == Page.Week, Modifier.weight(1f), Icons.Horizon, Icons.HorizonSun) { onPage(Page.Day) }
        Tab("Ausblick", "Ausblick", page == Page.Outlook, Modifier.weight(1f), Icons.Calendar, Icons.CalendarDay) { onPage(Page.Outlook) }
        PlusButton(onNew)
        Tab("Typen", "Typen & Katalog", page == Page.Types, Modifier.weight(1f), Icons.Tag, Icons.TagHole) { onPage(Page.Types) }
        Tab(
            "Einstellungen", "Einstellungen", page == Page.Settings || page.parent == Page.Settings,
            Modifier.weight(1f).then(
                if (!alert) Modifier
                else Modifier
                    .semantics { stateDescription = "Kein Zugriff auf die Kalender" }
                    .drawBehind { drawCircle(p.accent, 4.dp.toPx(), Offset(size.width / 2 + 16.dp.toPx(), 10.dp.toPx())) },
            ),
            Icons.Sliders, Icons.SlidersKnob,
        ) { onPage(Page.Settings) }
    }
}

/**
 * The bottom bar turned on its side for a wide window (kit `BREITE-FENSTER.md`, the kit's `MainRail`): the logo at the top
 * (the search), a clear line, then the same row standing up: Tag, Ausblick, the "+", Typen, Einstellungen.
 */
@Composable
fun SideRail(page: Page, alert: Boolean, onSearch: () -> Unit, onPage: (Page) -> Unit, onNew: () -> Unit) {
    val p = dl
    MainRail(
        mark = { RailLogo(back = false, label = "Suchen", name = true, onClick = onSearch) },
        entries = listOf(
            { RailEntry("Tag", "Tag, heute", page == Page.Day || page == Page.Week, Icons.Horizon, Icons.HorizonSun) { onPage(Page.Day) } },
            { RailEntry("Ausblick", "Ausblick", page == Page.Outlook, Icons.Calendar, Icons.CalendarDay) { onPage(Page.Outlook) } },
            { PlusButton(onNew) },
            { RailEntry("Typen", "Typen & Katalog", page == Page.Types, Icons.Tag, Icons.TagHole) { onPage(Page.Types) } },
            {
                RailEntry(
                    "Einstellungen", "Einstellungen", page == Page.Settings || page.parent == Page.Settings, Icons.Sliders, Icons.SlidersKnob,
                    if (!alert) Modifier
                    else Modifier
                        .semantics { stateDescription = "Kein Zugriff auf die Kalender" }
                        .drawBehind { drawCircle(p.accent, 4.dp.toPx(), Offset(size.width / 2 + 15.dp.toPx(), 7.dp.toPx())) },
                ) { onPage(Page.Settings) }
            },
        ),
    )
}

/** An entry of the rail: the kit's `RailTab` with the drawn symbol of the bar and its springy tap with a tick. */
@Composable
private fun RailEntry(text: String, label: String, on: Boolean, icon: String, mark: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
    val p = dl
    val tick = rememberTick()
    RailTab(
        text, on,
        {
            Box {
                LineIcon(icon, size = 26.dp, color = if (on) p.ink else p.ink3)
                LineIcon(mark, size = 26.dp, color = if (on) p.accent else p.ink3)
            }
        },
        modifier.semantics { contentDescription = label },
        press = { Modifier.springy(it) },
    ) { tick(); onClick() }
}

/** The "+" for a new event, the look of its siblings in the kit. */
@Composable
private fun PlusButton(onClick: () -> Unit) {
    val p = dl
    val press = remember { MutableInteractionSource() }
    val tick = rememberTick()
    val rim = if (p.dark) 0.28f else 0.6f
    Box(
        Modifier
            .springy(press)
            .size(60.dp)
            .dropShadow(CircleShape, Shadow(radius = 18.dp, color = p.accentFill.copy(alpha = 0.45f), offset = DpOffset(0.dp, 6.dp)))
            .clip(CircleShape)
            .background(
                Brush.verticalGradient(
                    listOf(lerp(p.accentFill, Color.White, if (p.dark) 0.12f else 0.22f), lerp(p.accentFill, Color.Black, 0.18f)),
                ),
            )
            .border(1.dp, Brush.verticalGradient(listOf(Color.White.copy(alpha = rim), Color.Transparent)), CircleShape)
            .clickable(interactionSource = press, indication = null, role = Role.Button) { tick(); onClick() }
            .semantics { contentDescription = "Neuer Termin" },
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.size(24.dp)) {
            val w = 3.dp.toPx()
            val c = size.width / 2
            drawLine(p.onAccent, Offset(c, w / 2), Offset(c, size.height - w / 2), w, StrokeCap.Round)
            drawLine(p.onAccent, Offset(w / 2, c), Offset(size.width - w / 2, c), w, StrokeCap.Round)
        }
    }
}

/**
 * A tab: a drawn symbol, grey while closed; open, its line is dark and [mark], the part that lives, in
 * the accent, with the word and the short stroke below it.
 */
@Composable
private fun Tab(text: String, label: String, on: Boolean, modifier: Modifier, icon: String, mark: String, onClick: () -> Unit) {
    val p = dl
    val press = remember { MutableInteractionSource() }
    val tick = rememberTick()
    val stroke by animateFloatAsState(if (on) 1f else 0f, tween(200), label = "stroke")
    Column(
        modifier
            .heightIn(min = 64.dp)
            .springy(press)
            .clickable(interactionSource = press, indication = null, role = Role.Tab) { tick(); onClick() }
            .semantics { selected = on; contentDescription = label },
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Box {
            LineIcon(icon, size = 28.dp, color = if (on) p.ink else p.ink3)
            LineIcon(mark, size = 28.dp, color = if (on) p.accent else p.ink3)
        }
        // one line: "Einstellungen" shrinks a little instead of breaking
        BasicText(
            text,
            maxLines = 1,
            modifier = Modifier.padding(top = 3.dp, start = 2.dp, end = 2.dp),
            style = TextStyle(
                color = if (on) p.accentInk else p.ink3,
                fontWeight = if (on) FontWeight.Bold else FontWeight.Medium,
                textAlign = TextAlign.Center,
            ),
            autoSize = TextAutoSize.StepBased(minFontSize = 7.sp, maxFontSize = 12.sp, stepSize = 0.5.sp),
        )
        Box(Modifier.padding(top = 3.dp).size(width = 18.dp * stroke, height = 2.5.dp).clip(RoundedCornerShape(2.dp)).background(p.accent))
    }
}

/** A light tick for choosing. */
@Composable
private fun rememberTick(): () -> Unit {
    val view = LocalView.current
    return remember(view) { { view.performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK) } }
}

/** Gives a little under the finger and springs back when let go. */
@Composable
private fun Modifier.springy(source: InteractionSource): Modifier {
    val pressed by source.collectIsPressedAsState()
    val scale by animateFloatAsState(if (pressed) 0.93f else 1f, spring(dampingRatio = 0.38f, stiffness = 520f), label = "press")
    return graphicsLayer { scaleX = scale; scaleY = scale }
}
