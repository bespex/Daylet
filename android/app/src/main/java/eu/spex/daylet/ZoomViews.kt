package eu.spex.daylet

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.Text
import androidx.compose.ui.text.PlatformTextStyle
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.temporal.IsoFields
import java.time.temporal.TemporalAdjusters

/** Constant height of the upper calendar band across all three zoom levels (T · W · M). */
val ZOOM_BAND_HEIGHT = 226.dp

/** Subtle three-dot zoom indicator ordered T · W · M. */
@Composable
fun ZoomDots(zoom: Zoom, activeColor: Color, mutedColor: Color, modifier: Modifier = Modifier) {
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.CenterVertically) {
        for (z in Zoom.entries) {
            val on = z == zoom
            Box(
                Modifier
                    .size(width = if (on) 14.dp else 5.dp, height = 5.dp)
                    .clip(CircleShape)
                    .background(if (on) activeColor else mutedColor.copy(alpha = 0.45f)),
            )
        }
    }
}

/** Shared header row inside every top band: arrows + period label on the left, T | W | M pills on the right. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun BandNavRow(
    label: AnnotatedString,
    prevLabel: String,
    nextLabel: String,
    zoom: Zoom,
    inkColor: Color,
    mutedColor: Color,
    pillBg: Color,
    pillActiveBg: Color,
    pillActiveInk: Color,
    onPrev: () -> Unit,
    onNext: () -> Unit,
    onDoubleTapLabel: () -> Unit,
    onZoom: (Zoom) -> Unit,
) {
    Row(
        Modifier
            .fillMaxWidth()
            .height(34.dp)
            .padding(horizontal = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Quiet("‹", prevLabel, onPrev, color = mutedColor)
            Box(
                Modifier
                    .clip(RoundedCornerShape(8.dp))
                    .combinedClickable(
                        role = Role.Button,
                        onClick = {},
                        onDoubleClick = onDoubleTapLabel,
                    )
                    .padding(horizontal = 6.dp, vertical = 4.dp),
            ) {
                Text(label, fontSize = 13.sp, color = inkColor, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            Quiet("›", nextLabel, onNext, color = mutedColor)
        }
        // T · W · M pill switcher (closest -> widest)
        Row(
            Modifier
                .clip(CircleShape)
                .background(pillBg)
                .padding(2.dp),
            horizontalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            val items = listOf(
                Triple(Zoom.Day, "T", "Tagesansicht"),
                Triple(Zoom.Week, "W", "Wochenansicht"),
                Triple(Zoom.Month, "M", "Monatsansicht"),
            )
            for ((z, short, desc) in items) {
                val on = z == zoom
                Box(
                    Modifier
                        .height(22.dp)
                        .clip(CircleShape)
                        .background(if (on) pillActiveBg else Color.Transparent)
                        .clickable(role = Role.Tab) { onZoom(z) }
                        .semantics {
                            contentDescription = desc
                            selected = on
                        }
                        .padding(horizontal = 8.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        short,
                        fontSize = 11.sp,
                        lineHeight = 11.sp,
                        fontWeight = if (on) FontWeight.Bold else FontWeight.SemiBold,
                        color = if (on) pillActiveInk else mutedColor,
                        style = LocalTextStyle.current.copy(platformStyle = PlatformTextStyle(includeFontPadding = false)),
                    )
                }
            }
        }
    }
}

// =================================================================================================
// LEVEL 0 · MONTH (Zoomed out: max 5 weeks above, selected week's events & preps below)
// =================================================================================================

/** Returns all Mondays of calendar weeks touching [monthFirstIso] (4, 5, or 6 weeks). */
private fun monthMondays(monthFirstIso: String): List<LocalDate> {
    val first = LocalDate.parse(monthFirstIso).withDayOfMonth(1)
    val month = first.monthValue
    val firstMon = first.with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY))
    return (0L..5L).map { firstMon.plusWeeks(it) }.filter { mon ->
        mon.monthValue == month || mon.plusDays(6).monthValue == month
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun MonthTopBand(model: DayletModel, day: Day) {
    val p = dl
    val monthFirst = model.shownMonth
    LaunchedEffect(monthFirst) { model.reach(monthFirst) }

    val weeks = remember(monthFirst) { monthMondays(monthFirst) }
    val bandHeight by animateDpAsState(
        targetValue = if (weeks.size > 5) ZOOM_BAND_HEIGHT + 28.dp else ZOOM_BAND_HEIGHT,
        animationSpec = tween(220),
        label = "monthBandHeight",
    )
    val monthChoices = remember(monthFirst, model.version) {
        val m = LocalDate.parse(monthFirst)
        val all = model.month(m.minusMonths(1).toString()) +
            model.month(m.toString()) +
            model.month(m.plusMonths(1).toString())
        all.associateBy { it.date }
    }
    val selectedWeekByDate = remember(day.week) { day.week.associateBy { it.date } }
    val selectedMon = remember(day.date) {
        LocalDate.parse(day.date).with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY))
    }
    val shownMonthNum = LocalDate.parse(monthFirst).monthValue
    val shownYear = LocalDate.parse(monthFirst).year

    val openWeek = day.week.sumOf { it.open }
    val eventCount = day.week.sumOf { wd -> wd.entries.count { it is SheetEntry.Event } }
    val airyDays = day.week.count { wd -> wd.free || wd.entries.none { it is SheetEntry.Event } }

    Column(
        Modifier
            .fillMaxWidth()
            .height(bandHeight)
            .background(Brush.verticalGradient(listOf(p.band, lerp(p.band, p.bg, 0.42f))))
            .swipe(monthFirst, onPrevious = { model.stepMonth(-1) }, onNext = { model.stepMonth(1) }),
    ) {
        BandNavRow(
            label = buildAnnotatedString {
                withStyle(SpanStyle(fontWeight = FontWeight.Bold, color = p.accentInk)) {
                    append(Words.monthLong(monthFirst))
                }
                append(" $shownYear")
            },
            prevLabel = "Voriger Monat",
            nextLabel = "Nächster Monat",
            zoom = Zoom.Month,
            inkColor = p.ink2,
            mutedColor = p.ink3,
            pillBg = p.ink.copy(alpha = 0.08f),
            pillActiveBg = p.bg,
            pillActiveInk = p.accentInk,
            onPrev = { model.stepMonth(-1) },
            onNext = { model.stepMonth(1) },
            onDoubleTapLabel = {},
            onZoom = { model.zoomTo(it) },
        )

        Box(Modifier.weight(1f).fillMaxWidth()) {
            Sliding(monthFirst, { it }) { _ ->
                Column(
                    Modifier
                        .fillMaxSize()
                        .padding(horizontal = 12.dp, vertical = 2.dp),
                ) {
                    Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp, vertical = 2.dp)) {
                        Text("KW", fontSize = 10.sp, color = p.ink3, textAlign = TextAlign.Center, modifier = Modifier.width(24.dp))
                        for (i in 0L..6L) {
                            val wd = LocalDate.of(2024, 1, 1).plusDays(i).toString()
                            Text(
                                Words.weekday(wd),
                                fontSize = 10.sp,
                                color = if (i >= 5) p.accentInk else p.ink3,
                                textAlign = TextAlign.Center,
                                modifier = Modifier.weight(1f),
                            )
                        }
                    }
                    for (mon in weeks) {
                        val isSel = mon == selectedMon
                        val kw = mon.get(IsoFields.WEEK_OF_WEEK_BASED_YEAR)
                        Row(
                            Modifier
                                .weight(1f)
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(10.dp))
                                .background(if (isSel) p.bg else Color.Transparent)
                                .then(
                                    if (isSel) Modifier.border(1.dp, lerp(p.accent, p.line, 0.55f), RoundedCornerShape(10.dp))
                                    else Modifier,
                                )
                                .drawBehind {
                                    if (isSel) {
                                        drawRoundRect(
                                            p.accent,
                                            Offset(2.dp.toPx(), 4.dp.toPx()),
                                            Size(3.dp.toPx(), size.height - 8.dp.toPx()),
                                            CornerRadius(2.dp.toPx()),
                                        )
                                    }
                                }
                                .combinedClickable(
                                    role = Role.Button,
                                    onClick = {
                                        val today = LocalDate.parse(day.today)
                                        val pick = if (!today.isBefore(mon) && !today.isAfter(mon.plusDays(6))) day.today else mon.toString()
                                        model.load(pick)
                                        model.shownMonth = monthFirst
                                    },
                                    onDoubleClick = {
                                        val today = LocalDate.parse(day.today)
                                        val pick = if (!today.isBefore(mon) && !today.isAfter(mon.plusDays(6))) day.today else mon.toString()
                                        model.load(pick)
                                        model.zoomTo(Zoom.Week)
                                    },
                                )
                                .padding(horizontal = 4.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                kw.toString(),
                                fontSize = 10.sp,
                                fontWeight = if (isSel) FontWeight.Bold else FontWeight.Medium,
                                color = if (isSel) p.accentInk else p.ink3,
                                textAlign = TextAlign.Center,
                                modifier = Modifier.width(24.dp),
                            )
                            for (i in 0L..6L) {
                                val d = mon.plusDays(i)
                                val iso = d.toString()
                                val out = d.monthValue != shownMonthNum
                                val past = iso < day.today
                                val isToday = iso == day.today
                                val we = i >= 5L
                                val wd = selectedWeekByDate[iso]
                                val pct = (wd?.sun?.freePercent ?: monthChoices[iso]?.freePercent ?: 100).coerceIn(20, 100)
                                val hasShadow = wd != null && wd.open > 0 && !past
                                val isFree = wd?.free == true
                                Box(
                                    Modifier
                                        .weight(1f)
                                        .fillMaxHeight()
                                        .alpha(if (out) 0.36f else if (past && !isToday) 0.55f else 1f),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                        Box(
                                            Modifier
                                                .clip(CircleShape)
                                                .background(if (isToday) p.accentSoft else Color.Transparent)
                                                .padding(horizontal = 4.dp, vertical = 1.dp),
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            Text(
                                                d.dayOfMonth.toString(),
                                                fontSize = 11.5.sp,
                                                lineHeight = 12.sp,
                                                fontWeight = if (isToday) FontWeight.Bold else FontWeight.Medium,
                                                color = if (isToday || we) p.accentInk else p.ink,
                                                style = LocalTextStyle.current.copy(platformStyle = PlatformTextStyle(includeFontPadding = false)),
                                            )
                                        }
                                        Box(Modifier.fillMaxWidth(0.64f).height(2.5.dp), contentAlignment = Alignment.Center) {
                                            Box(
                                                Modifier
                                                    .fillMaxWidth(pct / 100f)
                                                    .height(2.5.dp)
                                                    .clip(CircleShape)
                                                    .then(if (past) Modifier.background(p.lineStrong) else Modifier.background(p.sunBrush)),
                                            )
                                        }
                                    }
                                    if (hasShadow || isFree) {
                                        Box(
                                            Modifier
                                                .align(Alignment.TopEnd)
                                                .padding(top = 2.dp, end = 4.dp)
                                                .size(4.dp)
                                                .clip(CircleShape)
                                                .background(if (hasShadow) p.shadow else p.free),
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Row(
            Modifier
                .fillMaxWidth()
                .padding(start = 16.dp, end = 16.dp, bottom = 7.dp, top = 2.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(
                "KW ${day.weekNumber} · $eventCount Termine · $airyDays luftige Tage",
                fontSize = 12.5.sp,
                fontWeight = FontWeight.SemiBold,
                color = p.ink,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            if (openWeek > 0) {
                Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(start = 8.dp)) {
                    Box(Modifier.size(7.dp).clip(CircleShape).background(p.shadow))
                    Spacer(Modifier.width(5.dp))
                    Text("$openWeek offen", fontSize = 12.5.sp, color = p.ink2)
                }
            } else {
                Text("\u2600\uFE0E vorbereitet", fontSize = 12.sp, color = p.ink2, modifier = Modifier.padding(start = 8.dp))
            }
        }
        HorizontalDivider(color = p.line)
    }
}

/** Bottom view in [Zoom.Month]: compact week preps card + 7-day week list; swipe changes week. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun MonthWeekList(model: DayletModel, day: Day) {
    val p = dl
    val weekStart = day.week.firstOrNull()?.date.orEmpty()
    val weekEnd = day.week.lastOrNull()?.date.orEmpty()

    // Gather preparations relevant to the selected week (due on viewed day + ahead events inside this week).
    data class WeekPrepItem(val id: String, val title: String, val done: Boolean, val subtitle: String)
    val weekPreps = remember(day.due, day.ahead, weekStart, weekEnd) {
        val seen = LinkedHashSet<String>()
        val list = mutableListOf<WeekPrepItem>()
        for (d in day.due) {
            if (seen.add(d.id)) {
                val whenStr = Words.dayAndMonth(d.eventDate, day.today)
                list += WeekPrepItem(d.id, d.title, d.done, "${d.event} · $whenStr")
            }
        }
        for (g in day.ahead) {
            if (g.date in weekStart..weekEnd) {
                val whenStr = Words.dayAndMonth(g.date, day.today)
                for (pr in g.preparations) {
                    if (seen.add(pr.id)) {
                        list += WeekPrepItem(pr.id, pr.title, pr.done, "${g.title} · $whenStr")
                    }
                }
            }
        }
        list
    }

    val contentBg = if (p.dark) lerp(p.bg, Color.Black, 0.22f) else lerp(p.bg, p.panel, 0.6f)
    WeekSlide(day, Modifier.fillMaxSize().background(contentBg).swipe(day.date, onPrevious = { model.step(-7) }, onNext = { model.step(7) })) { shown ->
        LazyColumn(
            Modifier.fillMaxSize(),
            contentPadding = PaddingValues(start = 14.dp, end = 16.dp, top = 8.dp, bottom = 36.dp),
        ) {
            item(key = "wk-head") {
                Row(
                    Modifier.fillMaxWidth().padding(bottom = 8.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        "KW ${shown.weekNumber} · ${Words.weekRange(shown.week.first().date, shown.week.last().date)}".uppercase(),
                        fontSize = 11.5.sp,
                        fontWeight = FontWeight.Bold,
                        color = p.ink3,
                    )
                    Text("Wischen: Woche", fontSize = 11.5.sp, color = p.ink3)
                }
            }
            if (weekPreps.isNotEmpty()) {
                item(key = "wk-preps") {
                    val openCount = weekPreps.count { !it.done }
                    Column(
                        Modifier
                            .fillMaxWidth()
                            .padding(bottom = 10.dp)
                            .clip(RoundedCornerShape(14.dp))
                            .background(p.raised)
                            .border(1.dp, p.line, RoundedCornerShape(14.dp))
                            .padding(horizontal = 12.dp, vertical = 9.dp),
                    ) {
                        Row(
                            Modifier.fillMaxWidth().padding(bottom = 4.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Text("Vorab-Aufgaben · KW ${shown.weekNumber}", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = p.ink2)
                            Text(if (openCount > 0) "$openCount offen" else "alles erledigt", fontSize = 12.sp, color = p.ink3)
                        }
                        for (pr in weekPreps.take(4)) {
                            PrepRow(
                                title = pr.title,
                                done = pr.done,
                                note = pr.subtitle,
                                box = 28.dp,
                                onToggle = { model.toggle(pr.id) },
                            )
                        }
                        if (weekPreps.size > 4) {
                            Text(
                                "+ ${weekPreps.size - 4} weitere in den Tagen unten",
                                fontSize = 11.sp,
                                color = p.ink3,
                                modifier = Modifier.padding(start = 28.dp, top = 2.dp),
                            )
                        }
                    }
                }
            }
            items(shown.week, key = { it.date }) { wd ->
                MonthWeekDayRow(
                    d = wd,
                    today = shown.today,
                    onClick = { model.load(wd.date) },
                    onDoubleClick = {
                        model.load(wd.date)
                        model.zoomTo(Zoom.Week)
                    },
                )
                HorizontalDivider(color = p.line)
            }
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun MonthWeekDayRow(d: WeekDay, today: String, onClick: () -> Unit, onDoubleClick: () -> Unit) {
    val p = dl
    val past = d.date < today
    val isToday = d.date == today
    Row(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(10.dp))
            .combinedClickable(onClick = onClick, onDoubleClick = onDoubleClick)
            .alpha(if (past) 0.52f else 1f)
            .padding(vertical = 8.dp),
    ) {
        Column(Modifier.width(44.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Text(Words.weekdayMarked(d.date), fontSize = 11.5.sp, color = if (isToday || Dates.weekend(d.date)) p.accentInk else p.ink3)
            Text(
                Words.dayOfMonth(d.date),
                fontSize = 19.sp,
                lineHeight = 23.sp,
                fontWeight = if (isToday) FontWeight.Bold else FontWeight.Medium,
                color = if (isToday) p.accentInk else p.ink,
            )
            if (d.open > 0 && !past) {
                Box(Modifier.padding(top = 3.dp).size(5.dp).clip(CircleShape).background(p.shadow))
            }
        }
        Column(Modifier.weight(1f).padding(start = 8.dp)) {
            if (d.entries.isEmpty()) {
                Text("\u2600\uFE0E den ganzen Tag frei", fontSize = 12.sp, color = p.accentInk, modifier = Modifier.padding(top = 4.dp))
            }
            for (e in d.entries) {
                when (e) {
                    is SheetEntry.Event -> MonthSheetEvent(e)
                    is SheetEntry.Free -> Text(
                        "\u2600\uFE0E " + Words.free(e.from, e.until, d.sun.frameStart, d.sun.frameEnd),
                        fontSize = 12.sp,
                        color = p.accentInk,
                        modifier = Modifier.padding(start = 11.dp, top = 1.dp, bottom = 1.dp),
                    )
                    is SheetEntry.Now -> MonthNowLine(e.time)
                }
            }
        }
    }
}

@Composable
private fun MonthSheetEvent(e: SheetEntry.Event) {
    val p = dl
    val stroke = when {
        e.birthday -> p.accent
        e.color != null -> runCatching { Color(android.graphics.Color.parseColor(e.color)) }.getOrDefault(p.lineStrong)
        else -> p.lineStrong
    }
    Row(
        Modifier.fillMaxWidth().padding(vertical = 2.dp).height(IntrinsicSize.Min).alpha(if (e.past || e.paused) 0.5f else 1f),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.width(3.dp).fillMaxHeight().clip(RoundedCornerShape(2.dp)).background(stroke))
        Text(e.slot?.start ?: "ganzt.", fontSize = 12.sp, color = p.ink3, modifier = Modifier.padding(start = 8.dp).width(44.dp))
        Text(
            e.title,
            fontSize = 14.sp,
            textDecoration = if (e.paused) TextDecoration.LineThrough else null,
            color = p.ink,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f, fill = false).padding(vertical = 2.dp),
        )
        if (e.open > 0) {
            Box(Modifier.padding(start = 6.dp, end = 4.dp).size(6.dp).clip(CircleShape).background(p.shadow))
            Text("${e.open}", fontSize = 12.sp, color = p.ink3, maxLines = 1)
        }
    }
}

@Composable
private fun MonthNowLine(time: String) {
    val p = dl
    Row(Modifier.fillMaxWidth().padding(vertical = 5.dp), verticalAlignment = Alignment.CenterVertically) {
        Canvas(Modifier.weight(1f).height(8.dp)) {
            val y = size.height / 2
            drawCircle(p.ink, 4.dp.toPx(), Offset(4.dp.toPx(), y))
            drawLine(p.ink, Offset(4.dp.toPx(), y), Offset(size.width, y), 2.dp.toPx())
        }
        Text(time, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold, color = p.ink, modifier = Modifier.padding(start = 6.dp))
    }
}

// =================================================================================================
// LEVEL 2 · DAY / TAGESZEITEN (Zoomed in: Morning sun, Afternoon/Evening sun, Night & Moon)
// =================================================================================================

private fun minuteOfClock(hhmm: String): Int {
    val parts = hhmm.split(":")
    if (parts.size != 2) return 0
    return (parts[0].toIntOrNull() ?: 0) * 60 + (parts[1].toIntOrNull() ?: 0)
}

private fun entriesInPhase(day: Day, phase: DayPhase): List<AgendaEntry> = day.agenda.filter { a ->
    val slot = a.slot
    if (slot == null) {
        phase == DayPhase.Morning
    } else {
        val m = minuteOfClock(slot.start)
        if (phase == DayPhase.Evening) m >= phase.fromMin || m < 4 * 60
        else m in phase.fromMin until phase.toMin
    }
}

@Composable
fun DayTopBand(model: DayletModel, day: Day) {
    val phase = model.phase
    val target = dl.phaseColors(phase)
    val bandTop by animateColorAsState(target.bandTop, tween(420), label = "bandTop")
    val bandMid by animateColorAsState(target.bandMid, tween(420), label = "bandMid")
    val bandBottom by animateColorAsState(target.bandBottom, tween(420), label = "bandBottom")
    val accent by animateColorAsState(target.accent, tween(350), label = "phaseAccent")
    val ink by animateColorAsState(target.ink, tween(350), label = "phaseInk")
    val ink2 by animateColorAsState(target.ink2, tween(350), label = "phaseInk2")
    val ink3 by animateColorAsState(target.ink3, tween(350), label = "phaseInk3")
    val card by animateColorAsState(target.card, tween(350), label = "phaseCard")
    val cardBorder by animateColorAsState(target.cardBorder, tween(350), label = "phaseBorder")
    val accentSoft by animateColorAsState(target.accentSoft, tween(350), label = "phaseSoft")

    val activeEvents = remember(day.agenda, phase) { entriesInPhase(day, phase) }
    val moodPhrase = remember(activeEvents.size, phase) {
        if (activeEvents.isEmpty()) when (phase) {
            DayPhase.Morning -> "Ruhige Morgensonne"
            DayPhase.Afternoon -> "Goldener Nachmittag"
            DayPhase.Evening -> "Stiller Mondabend"
        } else {
            val count = if (activeEvents.size == 1) "1 Termin" else "${activeEvents.size} Termine"
            "${phase.mood} · $count"
        }
    }

    Box(
        Modifier
            .fillMaxWidth()
            .height(ZOOM_BAND_HEIGHT)
            .background(Brush.verticalGradient(listOf(bandTop, bandMid, bandBottom)))
            .swipe(day.date, onPrevious = { model.step(-1) }, onNext = { model.step(1) }),
    ) {
        // Atmospheric celestial backdrop (rising sun / golden low sun / crescent moon & stars)
        CelestialBackdrop(phase, Modifier.fillMaxSize())

        Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.SpaceBetween) {
            BandNavRow(
                label = buildAnnotatedString {
                    withStyle(SpanStyle(fontWeight = FontWeight.Bold, color = accent)) {
                        append(Words.weekdayLong(day.date))
                    }
                    append(", ${Words.headDate(day.date, day.today)}")
                },
                prevLabel = "Voriger Tag",
                nextLabel = "Nächster Tag",
                zoom = Zoom.Day,
                inkColor = ink2,
                mutedColor = ink3,
                pillBg = ink.copy(alpha = 0.12f),
                pillActiveBg = card,
                pillActiveInk = accent,
                onPrev = { model.step(-1) },
                onNext = { model.step(1) },
                onDoubleTapLabel = { model.zoomOut() },
                onZoom = { model.zoomTo(it) },
            )

            Sliding(day.date, { it }) { _ ->
                Row(
                    Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 8.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    for (ph in DayPhase.entries) {
                        val isSel = ph == phase
                        val phEvents = entriesInPhase(day, ph)
                        PhaseCard(
                            phase = ph,
                            selected = isSel,
                            events = phEvents,
                            cardColor = if (isSel) card else card.copy(alpha = 0.58f),
                            borderColor = if (isSel) accent.copy(alpha = 0.72f) else Color.Transparent,
                            accent = accent,
                            accentSoft = accentSoft,
                            ink = ink,
                            ink2 = ink2,
                            ink3 = ink3,
                            modifier = Modifier.weight(1f),
                            onClick = { model.phase = ph },
                        )
                    }
                }
            }

            Column {
                Row(
                    Modifier
                        .fillMaxWidth()
                        .padding(start = 16.dp, end = 16.dp, bottom = 9.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(moodPhrase, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text("${phase.rangeLabel} Uhr", fontSize = 12.sp, color = ink2)
                }
                HorizontalDivider(color = cardBorder)
            }
        }
    }
}

@Composable
private fun PhaseCard(
    phase: DayPhase,
    selected: Boolean,
    events: List<AgendaEntry>,
    cardColor: Color,
    borderColor: Color,
    accent: Color,
    accentSoft: Color,
    ink: Color,
    ink2: Color,
    ink3: Color,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val span = (phase.toMin - phase.fromMin).coerceAtLeast(1).toFloat()
    Column(
        modifier
            .clip(RoundedCornerShape(16.dp))
            .background(cardColor)
            .border(1.5.dp, borderColor, RoundedCornerShape(16.dp))
            .clickable(role = Role.Tab, onClick = onClick)
            .semantics { this.selected = selected; contentDescription = "${phase.label}, ${phase.rangeLabel} Uhr" }
            .padding(horizontal = 10.dp, vertical = 11.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            PhaseGlyph(phase, if (selected) accent else ink2, Modifier.size(21.dp))
            Box(
                Modifier
                    .clip(CircleShape)
                    .background(if (selected) accentSoft else ink.copy(alpha = 0.08f))
                    .padding(horizontal = 6.dp, vertical = 1.dp),
            ) {
                Text(
                    if (events.isEmpty()) "frei" else events.size.toString(),
                    fontSize = 10.5.sp,
                    fontWeight = FontWeight.Bold,
                    color = if (selected) accent else ink3,
                )
            }
        }
        Text(phase.label, fontSize = 13.sp, fontWeight = FontWeight.Bold, color = ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Text("${phase.rangeLabel} Uhr", fontSize = 10.5.sp, color = ink3)
        // Mini timeline bar for this phase
        Canvas(Modifier.fillMaxWidth().padding(top = 3.dp).height(4.dp)) {
            val r = CornerRadius(size.height / 2)
            drawRoundRect(accent.copy(alpha = 0.28f), Offset.Zero, size, r)
            for (e in events) {
                val slot = e.slot ?: continue
                var s = minuteOfClock(slot.start)
                var en = minuteOfClock(slot.end)
                if (phase == DayPhase.Evening && s < 4 * 60) { s += 24 * 60; en += 24 * 60 }
                if (en <= s) en = s + 45
                val left = ((s - phase.fromMin) / span).coerceIn(0f, 1f) * size.width
                val width = (((en - s) / span) * size.width).coerceAtLeast(size.width * 0.12f).coerceAtMost(size.width - left)
                drawRoundRect(if (selected) accent else ink2.copy(alpha = 0.75f), Offset(left, 0f), Size(width, size.height), r)
            }
        }
    }
}

@Composable
private fun PhaseGlyph(phase: DayPhase, color: Color, modifier: Modifier = Modifier) {
    Canvas(modifier) {
        val w = size.width
        val h = size.height
        val stroke = Stroke(width = 1.7.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round)
        when (phase) {
            DayPhase.Morning -> {
                val y = h * 0.74f
                drawLine(color, Offset(w * 0.12f, y), Offset(w * 0.88f, y), stroke.width, StrokeCap.Round)
                drawArc(color.copy(alpha = 0.25f), 180f, 180f, true, Offset(w * 0.28f, y - w * 0.22f), Size(w * 0.44f, w * 0.44f))
                drawArc(color, 180f, 180f, false, Offset(w * 0.28f, y - w * 0.22f), Size(w * 0.44f, w * 0.44f), style = stroke)
                drawLine(color, Offset(w * 0.5f, h * 0.20f), Offset(w * 0.5f, h * 0.34f), stroke.width, StrokeCap.Round)
                drawLine(color, Offset(w * 0.24f, h * 0.36f), Offset(w * 0.33f, h * 0.45f), stroke.width, StrokeCap.Round)
                drawLine(color, Offset(w * 0.76f, h * 0.36f), Offset(w * 0.67f, h * 0.45f), stroke.width, StrokeCap.Round)
            }
            DayPhase.Afternoon -> {
                val c = Offset(w * 0.5f, h * 0.5f)
                val r = w * 0.20f
                drawCircle(color.copy(alpha = 0.28f), r, c)
                drawCircle(color, r, c, style = stroke)
                for (i in 0 until 8) {
                    val rad = Math.toRadians(i * 45.0)
                    val dx = kotlin.math.cos(rad).toFloat()
                    val dy = kotlin.math.sin(rad).toFloat()
                    drawLine(color, Offset(c.x + dx * w * 0.32f, c.y + dy * w * 0.32f), Offset(c.x + dx * w * 0.42f, c.y + dy * w * 0.42f), stroke.width, StrokeCap.Round)
                }
            }
            DayPhase.Evening -> {
                val path = Path().apply {
                    moveTo(w * 0.72f, h * 0.62f)
                    cubicTo(w * 0.50f, h * 0.76f, w * 0.24f, h * 0.54f, w * 0.38f, h * 0.26f)
                    cubicTo(w * 0.18f, h * 0.34f, w * 0.18f, h * 0.76f, w * 0.52f, h * 0.80f)
                    cubicTo(w * 0.66f, h * 0.82f, w * 0.76f, h * 0.72f, w * 0.72f, h * 0.62f)
                    close()
                }
                drawPath(path, color.copy(alpha = 0.26f))
                drawPath(path, color, style = stroke)
                drawCircle(color, 1.3.dp.toPx(), Offset(w * 0.72f, h * 0.28f))
                drawCircle(color, 0.9.dp.toPx(), Offset(w * 0.84f, h * 0.42f))
            }
        }
    }
}

@Composable
private fun CelestialBackdrop(phase: DayPhase, modifier: Modifier = Modifier) {
    Canvas(modifier) {
        val w = size.width
        val h = size.height
        when (phase) {
            DayPhase.Morning -> {
                val sun = Offset(w * 0.23f, h * 0.90f)
                drawCircle(
                    Brush.radialGradient(listOf(Color(0x6BFFB83C), Color(0x24FFD585), Color.Transparent), center = sun, radius = w * 0.55f),
                    radius = w * 0.55f,
                    center = sun,
                )
                drawCircle(Color(0x2EFFB32C), w * 0.14f, sun)
                drawCircle(Color(0x42FFBE44), w * 0.08f, sun)
                val arc = Path().apply {
                    moveTo(0f, h * 0.90f)
                    quadraticTo(w * 0.5f, h * 0.79f, w, h * 0.90f)
                }
                drawPath(arc, Color(0x26CC6F00), style = Stroke(1.2.dp.toPx()))
            }
            DayPhase.Afternoon -> {
                val sun = Offset(w * 0.55f, h * 0.84f)
                drawCircle(
                    Brush.radialGradient(listOf(Color(0x70F27A24), Color(0x2EF7B254), Color.Transparent), center = sun, radius = w * 0.58f),
                    radius = w * 0.58f,
                    center = sun,
                )
                drawCircle(Color(0x26E67322), w * 0.17f, sun)
                drawCircle(Color(0x40F59A38), w * 0.095f, sun)
                val arc = Path().apply {
                    moveTo(0f, h * 0.89f)
                    quadraticTo(w * 0.5f, h * 0.76f, w, h * 0.89f)
                }
                drawPath(arc, Color(0x2EB54E0B), style = Stroke(1.2.dp.toPx()))
            }
            DayPhase.Evening -> {
                val glow = Offset(w * 0.72f, h * 0.24f)
                drawCircle(
                    Brush.radialGradient(listOf(Color(0x45ECC46C), Color(0x244D6099), Color.Transparent), center = glow, radius = w * 0.52f),
                    radius = w * 0.52f,
                    center = glow,
                )
                // Delicate stars
                val stars = listOf(
                    Triple(0.12f, 0.16f, 1.3f), Triple(0.26f, 0.11f, 1.0f), Triple(0.40f, 0.20f, 1.4f),
                    Triple(0.54f, 0.12f, 1.1f), Triple(0.66f, 0.22f, 1.0f), Triple(0.91f, 0.42f, 1.2f),
                    Triple(0.08f, 0.37f, 1.0f),
                )
                for ((sx, sy, sr) in stars) {
                    drawCircle(Color(0xB8F7E7BD), sr.dp.toPx(), Offset(w * sx, h * sy))
                }
                // Crescent moon peeking calmly above the cards
                val cx = w * 0.62f
                val cy = h * 0.19f
                val r = 14.dp.toPx()
                val moon = Path().apply {
                    moveTo(cx + r * 0.8f, cy + r * 0.4f)
                    cubicTo(cx - r * 0.1f, cy + r * 0.9f, cx - r * 0.9f, cy + r * 0.1f, cx - r * 0.3f, cy - r * 0.8f)
                    cubicTo(cx - r * 1.1f, cy - r * 0.5f, cx - r * 1.0f, cy + r * 0.9f, cx + r * 0.2f, cy + r * 1.0f)
                    cubicTo(cx + r * 0.6f, cy + r * 1.0f, cx + r * 0.9f, cy + r * 0.7f, cx + r * 0.8f, cy + r * 0.4f)
                    close()
                }
                drawPath(moon, Color(0x75ECC46C))
                val arc = Path().apply {
                    moveTo(0f, h * 0.92f)
                    quadraticTo(w * 0.5f, h * 0.82f, w, h * 0.92f)
                }
                drawPath(arc, Color(0x26ECC46C), style = Stroke(1.dp.toPx()))
            }
        }
    }
}

/** Bottom view in [Zoom.Day]: atmospheric appointment detail cards & free light islands; swipe changes phase. */
@Composable
fun DayPhaseDetails(model: DayletModel, day: Day, nowMinutes: Int) {
    val phase = model.phase
    val target = dl.phaseColors(phase)
    val canvas by animateColorAsState(target.canvas, tween(420), label = "detailCanvas")
    val card by animateColorAsState(target.card, tween(350), label = "detailCard")
    val cardBorder by animateColorAsState(target.cardBorder, tween(350), label = "detailBorder")
    val accent by animateColorAsState(target.accent, tween(350), label = "detailAccent")
    val accentSoft by animateColorAsState(target.accentSoft, tween(350), label = "detailSoft")
    val ink by animateColorAsState(target.ink, tween(350), label = "detailInk")
    val ink2 by animateColorAsState(target.ink2, tween(350), label = "detailInk2")
    val ink3 by animateColorAsState(target.ink3, tween(350), label = "detailInk3")

    val colorByUid = remember(day.week, day.date) {
        day.week.find { it.date == day.date }?.entries
            ?.filterIsInstance<SheetEntry.Event>()
            ?.associate { it.uid to it.color }
            .orEmpty()
    }
    val events = remember(day.agenda, phase) { entriesInPhase(day, phase) }
    val freeWord = when (phase) {
        DayPhase.Morning -> "freie Morgensonne"
        DayPhase.Afternoon -> "freie Abendsonne"
        DayPhase.Evening -> "ruhiger Abend"
    }
    val prevName = when (phase) {
        DayPhase.Morning -> "Vortag"
        DayPhase.Afternoon -> "Morgens"
        DayPhase.Evening -> "Nachmittags"
    }
    val nextName = when (phase) {
        DayPhase.Morning -> "Nachmittags"
        DayPhase.Afternoon -> "Abends"
        DayPhase.Evening -> "Nächster Tag"
    }

    Box(
        Modifier
            .fillMaxSize()
            .background(canvas)
            .swipe(day.date to phase, onPrevious = { model.stepPhase(-1) }, onNext = { model.stepPhase(1) }),
    ) {
        AnimatedContent(
            targetState = day.date to phase,
            transitionSpec = {
                val forward = targetState.first > initialState.first ||
                    (targetState.first == initialState.first && targetState.second.ordinal > initialState.second.ordinal)
                val sign = if (forward) 1 else -1
                (slideInHorizontally(tween(240)) { sign * it / 3 } + fadeIn(tween(220)))
                    .togetherWith(slideOutHorizontally(tween(220)) { -sign * it / 3 } + fadeOut(tween(180)))
                    .using(SizeTransform(clip = true))
            },
            label = "phaseSlide",
        ) { (_, shownPhase) ->
            val shownEvents = entriesInPhase(day, shownPhase)
            LazyColumn(
                Modifier.fillMaxSize(),
                contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 28.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                item(key = "hdr") {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text(
                            "${shownPhase.mood} · ${shownPhase.label}".uppercase(),
                            fontSize = 11.5.sp,
                            fontWeight = FontWeight.Bold,
                            letterSpacing = 0.8.sp,
                            color = ink3,
                        )
                        Text("${shownPhase.rangeLabel} Uhr", fontSize = 12.sp, color = ink2)
                    }
                }
                if (shownEvents.isEmpty()) {
                    item(key = "calm") {
                        val (title, body) = when (shownPhase) {
                            DayPhase.Morning -> "Offene Morgensonne" to "Kein Termin am Morgen — Zeit für einen ruhigen Start."
                            DayPhase.Afternoon -> "Goldener Nachmittag" to "Zwischen 12 und 18 Uhr steht nichts im Kalender. Viel Licht und Raum für Spontanes."
                            DayPhase.Evening -> "Stille Nacht & Mond" to "Keine Termine am Abend — der Tag darf ruhig ausklingen."
                        }
                        Column(
                            Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(20.dp))
                                .background(card.copy(alpha = 0.78f))
                                .border(1.dp, cardBorder, RoundedCornerShape(20.dp))
                                .padding(horizontal = 20.dp, vertical = 28.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            PhaseGlyph(shownPhase, accent, Modifier.size(42.dp))
                            Spacer(Modifier.height(10.dp))
                            Text(title, fontSize = 16.sp, fontWeight = FontWeight.Bold, color = ink)
                            Spacer(Modifier.height(4.dp))
                            Text(body, fontSize = 13.5.sp, color = ink2, textAlign = TextAlign.Center, lineHeight = 19.sp)
                        }
                    }
                } else {
                    var cursor = if (shownPhase == DayPhase.Morning) 8 * 60 else shownPhase.fromMin
                    shownEvents.forEachIndexed { idx, entry ->
                        val slot = entry.slot
                        if (slot != null) {
                            val startMin = minuteOfClock(slot.start).let { if (shownPhase == DayPhase.Evening && it < 4 * 60) it + 24 * 60 else it }
                            val gap = startMin - cursor
                            if (gap >= 60) {
                                val fromStr = Words.clockOf(cursor % (24 * 60))
                                val untilStr = slot.start
                                item(key = "free-before-$idx") {
                                    FreeIsland(
                                        icon = if (shownPhase == DayPhase.Evening) "☾" else "\u2600\uFE0E",
                                        bold = "$fromStr–$untilStr",
                                        rest = "· ${Words.length(gap.toLong())} $freeWord",
                                        accent = accent,
                                        accentSoft = accentSoft,
                                        ink = ink,
                                        ink2 = ink2,
                                    )
                                }
                            }
                            val endMin = minuteOfClock(slot.end).let { if (it <= startMin) startMin + 45 else it }
                            cursor = maxOf(cursor, endMin)
                        }
                        item(key = "ev-$idx-${entry.uid}") {
                            val hex = colorByUid[entry.uid]
                            val stripe = hex?.let { runCatching { Color(android.graphics.Color.parseColor(it)) }.getOrNull() } ?: accent
                            val preps = day.due.filter { it.uid == entry.uid && it.eventDate == day.date }
                            PhaseDetailCard(
                                entry = entry,
                                day = day,
                                nowMinutes = nowMinutes,
                                stripeColor = stripe,
                                cardColor = card,
                                borderColor = cardBorder,
                                accent = accent,
                                accentSoft = accentSoft,
                                ink = ink,
                                ink2 = ink2,
                                ink3 = ink3,
                                preps = preps,
                                onOpen = {
                                    if (model.usesPhone) model.openEvent(entry.calendar, entry.uid, entry.date, entry.own, entry.title)
                                },
                                onTogglePrep = { model.toggle(it) },
                            )
                        }
                    }
                    val endLimit = if (shownPhase == DayPhase.Evening) 23 * 60 else shownPhase.toMin
                    val trailingGap = endLimit - cursor
                    if (shownEvents.any { it.slot != null } && trailingGap >= 60) {
                        val fromStr = Words.clockOf(cursor % (24 * 60))
                        item(key = "free-after") {
                            FreeIsland(
                                icon = if (shownPhase == DayPhase.Evening) "☾" else "\u2600\uFE0E",
                                bold = "Ab $fromStr Uhr",
                                rest = "· ${Words.length(trailingGap.toLong())} $freeWord",
                                accent = accent,
                                accentSoft = accentSoft,
                                ink = ink,
                                ink2 = ink2,
                            )
                        }
                    }
                }
                item(key = "footer") {
                    Row(
                        Modifier.fillMaxWidth().padding(top = 4.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Quiet("← $prevName", prevName, { model.stepPhase(-1) }, color = ink2)
                        Text("Wischen", fontSize = 11.5.sp, color = ink3)
                        Quiet("$nextName →", nextName, { model.stepPhase(1) }, color = ink2)
                    }
                }
            }
        }
    }
}

@Composable
private fun PhaseDetailCard(
    entry: AgendaEntry,
    day: Day,
    nowMinutes: Int,
    stripeColor: Color,
    cardColor: Color,
    borderColor: Color,
    accent: Color,
    accentSoft: Color,
    ink: Color,
    ink2: Color,
    ink3: Color,
    preps: List<DueEntry>,
    onOpen: () -> Unit,
    onTogglePrep: (String) -> Unit,
) {
    val slot = entry.slot
    val timeLabel = if (slot == null) {
        "Ganztägig"
    } else {
        val s = minuteOfClock(slot.start)
        val e = minuteOfClock(slot.end).let { if (it <= s) s + 60 else it }
        "${slot.start} – ${slot.end} · ${Words.length((e - s).toLong())}"
    }
    val badge = when {
        slot == null -> "Ganztägig"
        day.date == day.today -> {
            val s = minuteOfClock(slot.start)
            val e = minuteOfClock(slot.end)
            when {
                nowMinutes in s..e -> "Läuft gerade"
                nowMinutes > e -> "Vorbei"
                s - nowMinutes in 1..180 -> "In ${Words.length((s - nowMinutes).toLong())}"
                else -> "Heute"
            }
        }
        entry.past -> "Vorbei"
        else -> null
    }

    Column(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(18.dp))
            .background(cardColor)
            .border(1.dp, borderColor, RoundedCornerShape(18.dp))
            .drawBehind {
                drawRoundRect(
                    stripeColor,
                    Offset(0f, 12.dp.toPx()),
                    Size(3.5.dp.toPx(), size.height - 24.dp.toPx()),
                    CornerRadius(4.dp.toPx()),
                )
            }
            .clickable(role = Role.Button, onClick = onOpen)
            .padding(start = 18.dp, end = 15.dp, top = 14.dp, bottom = 14.dp),
    ) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Text(timeLabel, fontSize = 13.sp, fontWeight = FontWeight.Bold, color = accent)
            if (badge != null) {
                Box(Modifier.clip(CircleShape).background(accentSoft).padding(horizontal = 8.dp, vertical = 2.dp)) {
                    Text(badge, fontSize = 10.5.sp, fontWeight = FontWeight.SemiBold, color = accent)
                }
            }
        }
        Spacer(Modifier.height(5.dp))
        Text(
            entry.title,
            fontSize = 17.sp,
            fontWeight = FontWeight.Bold,
            color = ink,
            textDecoration = if (entry.paused) TextDecoration.LineThrough else null,
        )
        if (entry.place.isNotBlank()) {
            Spacer(Modifier.height(5.dp))
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                MapPinIcon(ink2.copy(alpha = 0.8f), Modifier.size(13.dp))
                Text(entry.place, fontSize = 12.5.sp, color = ink2, maxLines = 2, overflow = TextOverflow.Ellipsis)
            }
        }
        if (preps.isNotEmpty()) {
            Spacer(Modifier.height(10.dp))
            HorizontalDivider(color = borderColor.copy(alpha = 0.7f))
            Spacer(Modifier.height(6.dp))
            for (pr in preps) {
                Row(
                    Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(8.dp))
                        .clickable { onTogglePrep(pr.id) }
                        .padding(vertical = 5.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Box(
                        Modifier
                            .size(20.dp)
                            .clip(RoundedCornerShape(6.dp))
                            .background(if (pr.done) accent else Color.Transparent)
                            .border(1.7.dp, if (pr.done) accent else ink3, RoundedCornerShape(6.dp)),
                        contentAlignment = Alignment.Center,
                    ) {
                        if (pr.done) Text("✓", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = cardColor)
                    }
                    Text(
                        pr.title,
                        fontSize = 14.sp,
                        color = if (pr.done) ink3 else ink,
                        textDecoration = if (pr.done) TextDecoration.LineThrough else null,
                    )
                }
            }
        }
    }
}

@Composable
private fun FreeIsland(
    icon: String,
    bold: String,
    rest: String,
    accent: Color,
    accentSoft: Color,
    ink: Color,
    ink2: Color,
) {
    val dash = PathEffect.dashPathEffect(floatArrayOf(10f, 8f))
    Row(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(accentSoft.copy(alpha = 0.34f))
            .drawBehind {
                drawRoundRect(
                    accent.copy(alpha = 0.48f),
                    cornerRadius = CornerRadius(14.dp.toPx()),
                    style = Stroke(width = 1.dp.toPx(), pathEffect = dash),
                )
            }
            .padding(horizontal = 14.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(9.dp),
    ) {
        Text(icon, fontSize = 14.sp, color = accent)
        Text(
            buildAnnotatedString {
                withStyle(SpanStyle(fontWeight = FontWeight.SemiBold, color = ink)) { append(bold) }
                append(" ")
                withStyle(SpanStyle(color = ink2)) { append(rest) }
            },
            fontSize = 13.sp,
        )
    }
}

@Composable
private fun MapPinIcon(color: Color, modifier: Modifier = Modifier) {
    Canvas(modifier) {
        val w = size.width
        val h = size.height
        val stroke = Stroke(width = 1.6.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round)
        val path = Path().apply {
            moveTo(w * 0.5f, h * 0.90f)
            cubicTo(w * 0.2f, h * 0.64f, w * 0.16f, h * 0.45f, w * 0.16f, h * 0.38f)
            cubicTo(w * 0.16f, h * 0.19f, w * 0.31f, h * 0.08f, w * 0.5f, h * 0.08f)
            cubicTo(w * 0.69f, h * 0.08f, w * 0.84f, h * 0.19f, w * 0.84f, h * 0.38f)
            cubicTo(w * 0.84f, h * 0.45f, w * 0.8f, h * 0.64f, w * 0.5f, h * 0.90f)
            close()
        }
        drawPath(path, color, style = stroke)
        drawCircle(color, w * 0.12f, Offset(w * 0.5f, h * 0.38f), style = stroke)
    }
}
