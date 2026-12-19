package eu.spex.daylet

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.time.LocalDate
import kotlin.math.roundToInt

// Choosing a day and a time (benutzerfuehrung.md §4 and §9): the week to swipe through, the month behind
// every date, and the sun bar along which an event is pushed.

/** One day to choose: its number and a sun line as long as its free time. */
@Composable
private fun DayCell(d: DayChoice, selected: Boolean, modifier: Modifier, weekday: Boolean, onClick: () -> Unit) {
    val p = dl
    val today = LocalDate.now().toString()
    Column(
        modifier
            .clip(RoundedCornerShape(12.dp))
            .background(if (selected) p.accentSoft else Color.Transparent)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics {
                contentDescription = Words.longDay(d.date, today)
                this.selected = selected
            }
            .alpha(if (d.date < today && !selected) 0.5f else 1f)
            .padding(vertical = 5.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        if (weekday) Text(Words.weekday(d.date), fontSize = 13.sp, color = if (d.date == today || Dates.weekend(d.date)) p.accentInk else p.ink3)
        Text(
            Words.dayOfMonth(d.date),
            fontSize = 16.sp,
            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
            color = if (d.date == today) p.accentInk else p.ink,
        )
        Box(Modifier.padding(top = 4.dp).fillMaxWidth(0.6f), contentAlignment = Alignment.Center) {
            Box(Modifier.fillMaxWidth(d.freePercent.coerceIn(15, 100) / 100f).height(3.dp).clip(CircleShape).background(p.sunBrush))
        }
    }
}

/** A quiet band behind the last two of seven columns: the weekend, for orientation. */
@Composable
internal fun Modifier.weekendBand(): Modifier {
    val tint = dl.accentSoft.copy(alpha = 0.45f)
    return drawBehind {
        val w = size.width * 2f / 7f
        drawRoundRect(tint, topLeft = Offset(size.width - w, 0f), size = Size(w, size.height), cornerRadius = CornerRadius(10.dp.toPx()))
    }
}

/** What is shown slides away to the side it is swiped to; [key] orders it. */
@Composable
internal fun <T> Sliding(shown: T, key: (T) -> String, content: @Composable (T) -> Unit) {
    AnimatedContent(
        targetState = shown,
        contentKey = key,
        transitionSpec = {
            val sign = if (key(targetState) > key(initialState)) 1 else -1
            (slideInHorizontally(tween(220)) { sign * it } + fadeIn(tween(220)))
                .togetherWith(slideOutHorizontally(tween(220)) { -sign * it } + fadeOut(tween(160)))
                .using(SizeTransform(clip = true))
        },
        label = "sliding",
    ) { content(it) }
}

/** The week around the chosen day; a swipe leads to the next one, on the same weekday. */
@Composable
fun WeekRow(week: List<DayChoice>, chosen: String, onStep: (Int) -> Unit, onPick: (String) -> Unit) {
    Box(Modifier.fillMaxWidth().swipe(chosen, onPrevious = { onStep(-7) }, onNext = { onStep(7) })) {
        Sliding(week, { it.firstOrNull()?.date.orEmpty() }) { shown ->
            Row(Modifier.fillMaxWidth().weekendBand()) {
                for (d in shown) DayCell(d, d.date == chosen, Modifier.weight(1f), weekday = true) { onPick(d.date) }
            }
        }
    }
}

// ---- month --------------------------------------------------------------------------------------

/** The month over the day: the date in the head leads here. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DaySheet(model: DayletModel) {
    val day = model.day ?: return
    ModalBottomSheet(
        onDismissRequest = { model.choosingDay = false },
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        containerColor = dl.sheet,
        contentColor = dl.ink,
        dragHandle = { BottomSheetDefaults.DragHandle(color = dl.lineStrong) },
    ) {
        Column(Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, bottom = 16.dp)) {
            MonthPicker(model, day.date, onCancel = { model.choosingDay = false }) {
                model.choosingDay = false
                model.load(it)
            }
        }
    }
}

/** A choice of any day, no view of the month: the lines say how much is free, events are not listed. */
@Composable
fun ColumnScope.MonthPicker(model: DayletModel, chosen: String, onCancel: () -> Unit, onPick: (String) -> Unit) {
    val p = dl
    var shown by rememberSaveable { mutableStateOf(LocalDate.parse(chosen).withDayOfMonth(1).toString()) }
    var years by rememberSaveable { mutableStateOf(false) }
    val step: (Long) -> Unit = { shown = LocalDate.parse(shown).let { d -> if (years) d.plusYears(it) else d.plusMonths(it) }.toString() }
    LaunchedEffect(shown) { if (!years) model.reach(shown) }
    Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState())) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Turn("‹", if (years) "Voriges Jahr" else "Voriger Monat") { step(-1) }
            Row(
                Modifier
                    .weight(1f)
                    .heightIn(min = 44.dp)
                    .clip(RoundedCornerShape(10.dp))
                    .clickable(role = Role.Button, onClickLabel = if (years) "Monat zeigen" else "Alle Monate zeigen") { years = !years },
                horizontalArrangement = Arrangement.Center,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(if (years) shown.take(4) else Words.month(shown), fontSize = 18.sp, fontWeight = FontWeight.SemiBold, color = p.ink)
                Arrow(Modifier.padding(start = 8.dp))
            }
            Turn("›", if (years) "Nächstes Jahr" else "Nächster Monat") { step(1) }
        }
        Box(
            Modifier.fillMaxWidth().padding(top = 4.dp).heightIn(min = 320.dp)
                .swipe(shown to years, onPrevious = { step(-1) }, onNext = { step(1) }),
        ) {
            if (years) {
                Sliding(shown.take(4), { it }) { year ->
                    Column(Modifier.padding(top = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        for (row in (1..12).chunked(3)) Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            for (m in row) {
                                val on = chosen.startsWith("%s-%02d".format(year, m))
                                Box(
                                    Modifier
                                        .weight(1f)
                                        .heightIn(min = 60.dp)
                                        .clip(RoundedCornerShape(14.dp))
                                        .background(if (on) p.accentSoft else Color.Transparent)
                                        .clickable(role = Role.Button) { shown = "%s-%02d-01".format(year, m); years = false },
                                    contentAlignment = Alignment.Center,
                                ) { Text(Words.monthShort(m), fontSize = 16.sp, fontWeight = if (on) FontWeight.Bold else FontWeight.Normal, color = p.ink) }
                            }
                        }
                    }
                }
            } else {
                Sliding(shown, { it }) { month -> MonthGrid(model, month, chosen, onPick) }
            }
        }
    }
    Row(Modifier.fillMaxWidth().padding(top = 12.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        SheetButton("Abbrechen", Modifier.weight(1f), onClick = onCancel)
        SheetButton("Heute", Modifier.weight(1f)) { onPick(LocalDate.now().toString()) }
    }
}

@Composable
private fun MonthGrid(model: DayletModel, month: String, chosen: String, onPick: (String) -> Unit) {
    val days = remember(month, model.version) { model.month(month) }
    val before = LocalDate.parse(month).dayOfWeek.value - 1
    Column(Modifier.weekendBand(), verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Row(Modifier.padding(bottom = 4.dp)) {
            for (i in 0L..6L) Text(
                Words.weekday(LocalDate.of(2024, 1, 1).plusDays(i).toString()),
                fontSize = 13.sp, color = if (i >= 5) dl.accentInk else dl.ink3, textAlign = androidx.compose.ui.text.style.TextAlign.Center, modifier = Modifier.weight(1f),
            )
        }
        for (week in (List(before) { null } + days).chunked(7)) Row(Modifier.fillMaxWidth()) {
            for (i in 0..6) {
                val d = week.getOrNull(i)
                if (d == null) Spacer(Modifier.weight(1f))
                else DayCell(d, d.date == chosen, Modifier.weight(1f).heightIn(min = 42.dp), weekday = false) { onPick(d.date) }
            }
        }
    }
}

@Composable
private fun Turn(sign: String, label: String, onClick: () -> Unit) {
    Box(
        Modifier
            .size(44.dp)
            .clip(CircleShape)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) { Text(sign, fontSize = 24.sp, color = dl.ink2) }
}

// ---- sun bar ------------------------------------------------------------------------------------

private const val GRID = 15

private fun minuteOf(time: String) = time.take(2).toInt() * 60 + time.takeLast(2).toInt()

/**
 * The day's sun with the event on it. The finger can take hold anywhere on the bar: on the event it
 * is pushed along, elsewhere it comes to the finger. The bubble above shows where it starts.
 */
@Composable
fun PlaceBar(room: Room, t: EventTime, modifier: Modifier = Modifier, onFrom: (String) -> Unit) {
    val p = dl
    val haptic = LocalHapticFeedback.current
    val from = minuteOf(t.from)
    val length = t.minutes.toInt()
    // while the finger holds it, the stretch shown stays the same
    var held by remember { mutableStateOf<IntRange?>(null) }
    val shown = held ?: room.start..room.end
    val now by rememberUpdatedState(Triple(room.start..room.end, from, length))
    val move by rememberUpdatedState(onFrom)
    val span = (shown.last - shown.first).coerceAtLeast(1).toFloat()
    fun part(m: Int) = ((m - shown.first) / span).coerceIn(0f, 1f)

    Column(
        modifier
            .fillMaxWidth()
            .pointerInput(Unit) {
                awaitEachGesture {
                    val down = awaitFirstDown()
                    down.consume()
                    val (frame, start, long) = now
                    val perPx = (frame.last - frame.first) / size.width.toFloat()
                    val at = { x: Float -> frame.first + x * perPx }
                    val near = 24.dp.toPx() * perPx
                    val grip = at(down.position.x).let { if (it > start - near && it < start + long + near) it - start else long / 2f }
                    // an event that runs past the end may stay where it is
                    val latest = maxOf(frame.last - long, start, frame.first)
                    var last = start
                    held = frame
                    fun slide(x: Float) {
                        val to = (((at(x) - grip) / GRID).roundToInt() * GRID).coerceIn(frame.first, latest)
                        // held without moving it keeps its odd minute
                        if (to == last || last == start && kotlin.math.abs(at(x) - grip - start) < GRID / 2f) return
                        last = to
                        haptic.performHapticFeedback(HapticFeedbackType.SegmentFrequentTick)
                        move(Words.clockOf(to))
                    }
                    slide(down.position.x)
                    while (true) {
                        val change = awaitPointerEvent().changes.firstOrNull { it.id == down.id } ?: break
                        change.consume()
                        if (!change.pressed) break
                        slide(change.position.x)
                    }
                    held = null
                }
            }
            .semantics {
                contentDescription = "Beginn auf dem Tag verschieben"
                stateDescription = t.from
                fun by(m: Int) = { onFrom(Words.clockOf((from + m).coerceIn(0, 24 * 60 - GRID))); true }
                customActions = listOf(
                    CustomAccessibilityAction("15 Minuten früher", by(-GRID)),
                    CustomAccessibilityAction("15 Minuten später", by(GRID)),
                )
            },
    ) {
        At(listOf(part(from) / 2 + part(from + length) / 2)) {
            Box(Modifier.clip(RoundedCornerShape(10.dp)).background(p.ink).padding(horizontal = 11.dp, vertical = 4.dp)) {
                Text(t.from, fontSize = 16.sp, fontWeight = FontWeight.Medium, color = p.bg)
            }
        }
        Canvas(Modifier.fillMaxWidth().padding(top = 3.dp).height(58.dp)) {
            val inset = 5.dp.toPx()
            val high = size.height - 2 * inset
            val round = CornerRadius(12.dp.toPx())
            val outline = Path().apply { addRoundRect(androidx.compose.ui.geometry.RoundRect(0f, inset, size.width, inset + high, round)) }
            clipPath(outline) {
                drawRect(p.sunBrush)
                for (b in room.taken) {
                    val a = part(b[0]) * size.width
                    drawRect(p.busy, Offset(a, inset), Size((part(b[1]) * size.width - a).coerceAtLeast(0f), high))
                }
            }
            // never narrower than can be seen, and always whole on the bar
            val wide = ((part(from + length) - part(from)) * size.width).coerceAtLeast(12.dp.toPx())
            val x = (part(from) * size.width).coerceAtMost(size.width - wide)
            val r = CornerRadius(8.dp.toPx())
            val ring = 2.dp.toPx()
            if (held != null) drawRoundRect(p.glow, Offset(x - 4.dp.toPx(), 0f), Size(wide + 8.dp.toPx(), size.height), CornerRadius(11.dp.toPx()))
            drawRoundRect(p.bg, Offset(x, 1.dp.toPx()), Size(wide, size.height - 2.dp.toPx()), r)
            drawRoundRect(
                p.ink, Offset(x + ring / 2, 1.dp.toPx() + ring / 2), Size(wide - ring, size.height - 2.dp.toPx() - ring), r, style = Stroke(ring),
            )
        }
        val hours = (shown.first / 60..shown.last / 60).let { all -> all.filter { (it - all.first) % 3 == 0 && all.last - it >= 2 } + all.last }
        At(hours.map { part(it * 60) }) { for (h in hours) Text("$h", fontSize = 13.sp, color = p.ink3) }
    }
}

/** Each child centred over its part of the width, moved inwards at the edges. */
@Composable
private fun At(parts: List<Float>, content: @Composable () -> Unit) {
    Layout(content, Modifier.fillMaxWidth().padding(top = 2.dp)) { measurables, constraints ->
        val placed = measurables.map { it.measure(constraints.copy(minWidth = 0)) }
        layout(constraints.maxWidth, placed.maxOfOrNull { it.height } ?: 0) {
            placed.forEachIndexed { i, c ->
                c.place((parts[i] * constraints.maxWidth - c.width / 2f).roundToInt().coerceIn(0, (constraints.maxWidth - c.width).coerceAtLeast(0)), 0)
            }
        }
    }
}

/** The small arrow behind a date: there is a choice. */
@Composable
fun Arrow(modifier: Modifier = Modifier) {
    val p = dl
    Canvas(modifier.size(width = 11.dp, height = 8.dp)) {
        val path = Path().apply {
            moveTo(size.width * 0.15f, size.height * 0.25f); lineTo(size.width * 0.5f, size.height * 0.75f); lineTo(size.width * 0.85f, size.height * 0.25f)
        }
        drawPath(path, p.accentInk, style = Stroke(2.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
    }
}
