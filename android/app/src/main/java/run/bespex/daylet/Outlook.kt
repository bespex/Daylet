package run.bespex.daylet

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.PlatformTextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.temporal.IsoFields
import java.time.temporal.TemporalAdjusters

private const val OUTLOOK_WEEKS = 14
private const val FRAME_START = 7 * 60
private const val FRAME_END = 22 * 60
private const val FRAME_SPAN = (FRAME_END - FRAME_START).toFloat()

/** The windows of the time filters, from the core. */
private val LocalWindows = compositionLocalOf<List<OutlookWindow>> { emptyList() }

/** The chosen filter's window as minutes, to draw it. */
@Composable
private fun minutesOf(filter: OutlookFilter?): Pair<Int, Int>? =
    filter?.window(LocalWindows.current)?.let { clockToMin(it.from) to clockToMin(it.until) }

private fun clockToMin(hhmm: String): Int {
    val parts = hhmm.split(":")
    if (parts.size != 2) return FRAME_START
    return (parts[0].toIntOrNull() ?: 7) * 60 + (parts[1].toIntOrNull() ?: 0)
}

private fun matchesTimeFilter(wd: WeekDay, filter: OutlookFilter?): Boolean = filter != null && filter.fits(wd)

/**
 * Outlook view ("Wann passt es?" & 3-month horizon): three distinct zoom levels switchable by
 * pinch or pill bar (`Tage · Wochen · Monate`), all scrollable, with time-of-day filters
 * (`Morgen`, `Nachmittag`, `Abend`, `Ganzer Tag`) plus `Nur Wochenende`.
 */
@Composable
fun OutlookPage(model: DayletModel) {
    val p = dl
    val today = model.day?.today ?: LocalDate.now().toString()
    val startMonday = remember(today) {
        LocalDate.parse(today).with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY))
    }
    var data by remember { mutableStateOf(OutlookData()) }
    val weeks = data.weeks
    var selectedDate by remember { mutableStateOf<String?>(null) }
    var dayOffset by remember { mutableIntStateOf(0) }

    LaunchedEffect(startMonday, model.version) {
        model.reach(startMonday.plusWeeks(OUTLOOK_WEEKS.toLong()).toString())
        data = model.outlook(startMonday, OUTLOOK_WEEKS)
    }

    val allDays = remember(weeks) { weeks.flatten() }
    val dayByIso = remember(allDays) { allDays.associateBy { it.date } }

    val zoom = model.outlookZoom
    val filter = model.outlookFilter
    val onlyWe = model.outlookWeekendOnly

    val upcomingWeekends = remember(weeks, today) {
        weeks.mapNotNull { wk ->
            val we = wk.filter { Dates.weekend(it.date) }
            we.takeIf { it.isNotEmpty() && it.last().date >= today }
        }
    }

    // Compute visible hits for the inline summary in the top band
    val visibleDays = remember(zoom, allDays, weeks, upcomingWeekends, today, dayOffset, onlyWe) {
        when (zoom) {
            OutlookZoom.Days -> if (onlyWe) {
                upcomingWeekends.getOrNull(dayOffset.coerceIn(0, (upcomingWeekends.size - 1).coerceAtLeast(0))).orEmpty()
            } else {
                val base = LocalDate.parse(today).plusDays(dayOffset.toLong())
                (0L..2L).mapNotNull { dayByIso[base.plusDays(it).toString()] }
            }
            OutlookZoom.Weeks -> if (onlyWe) {
                weeks.flatten().filter { Dates.weekend(it.date) }
            } else {
                weeks.take(4).flatten()
            }
            OutlookZoom.Months -> if (onlyWe) allDays.filter { Dates.weekend(it.date) } else allDays
        }
    }
    val hits = remember(visibleDays, today, filter) {
        if (filter == null) emptyList()
        else visibleDays.filter { matchesTimeFilter(it, filter) }
    }

    val contentBg = if (p.dark) lerp(p.bg, Color.Black, 0.22f) else lerp(p.bg, p.panel, 0.6f)
    val askAccess = LocalAskAccess.current

    CompositionLocalProvider(LocalWindows provides data.windows) {
        Column(
            Modifier
                .fillMaxSize()
                .background(contentBg)
                .pinch(onOut = { model.outlookZoomOut() }, onIn = { model.outlookZoomIn() }),
        ) {
            OutlookTopBand(
                zoom = zoom,
                filter = filter,
                onlyWe = onlyWe,
                hits = hits,
                today = today,
                onZoom = {
                    model.outlookZoom = it
                    selectedDate = null
                },
                onFilter = { f ->
                    model.outlookFilter = if (model.outlookFilter == f) null else f
                    selectedDate = null
                },
                onToggleWe = {
                    model.outlookWeekendOnly = !model.outlookWeekendOnly
                    dayOffset = 0
                    selectedDate = null
                },
            )

            Box(Modifier.weight(1f).fillMaxWidth()) {
                AnimatedContent(
                    targetState = zoom,
                    transitionSpec = { fadeIn(tween(200)) togetherWith fadeOut(tween(160)) },
                    label = "outlookZoom",
                ) { level ->
                    when (level) {
                        OutlookZoom.Days -> OutlookDaysView(
                            today = today,
                            dayOffset = dayOffset,
                            dayByIso = dayByIso,
                            upcomingWeekends = upcomingWeekends,
                            filter = filter,
                            onlyWe = onlyWe,
                            selectedDate = selectedDate,
                            onStep = { delta ->
                                val maxOffset = if (onlyWe) (upcomingWeekends.size - 1).coerceAtLeast(0) else (OUTLOOK_WEEKS * 7 - 7).coerceAtLeast(0)
                                dayOffset = (dayOffset + delta).coerceIn(0, maxOffset)
                                selectedDate = null
                            },
                            onSelect = { d -> selectedDate = if (selectedDate == d) null else d },
                        )
                        OutlookZoom.Weeks -> OutlookWeeksView(
                            weeks = if (onlyWe) weeks else weeks.take(4),
                            today = today,
                            filter = filter,
                            onlyWe = onlyWe,
                            selectedDate = selectedDate,
                            onSelect = { d -> selectedDate = if (selectedDate == d) null else d },
                        )
                        OutlookZoom.Months -> OutlookMonthsView(
                            weeks = weeks,
                            today = today,
                            filter = filter,
                            onlyWe = onlyWe,
                            selectedDate = selectedDate,
                            routine = data.routine,
                            onSelect = { d -> selectedDate = if (selectedDate == d) null else d },
                        )
                    }
                }
            }

            val picked = selectedDate?.let { dayByIso[it] }
            AnimatedVisibility(
                visible = picked != null,
                enter = slideInVertically { it } + fadeIn(),
                exit = slideOutVertically { it } + fadeOut(),
            ) {
                if (picked != null) {
                    OutlookDayPeek(
                        wd = picked,
                        today = today,
                        filter = filter,
                        onClose = { selectedDate = null },
                        onOpenDay = {
                            selectedDate = null
                            model.load(picked.date)
                            model.zoomTo(Zoom.Week)
                            model.page = Page.Day
                        },
                        onNewHere = {
                            selectedDate = null
                            when {
                                !model.usesPhone -> model.notice = Notice("Daylet zeigt Beispieldaten, Termine lassen sich nicht anlegen.")
                                model.access == false -> askAccess()
                                else -> model.newEventAt(picked.date, filter?.window(data.windows)?.suggest)
                            }
                        },
                    )
                }
            }
        }
    }
}

/** Subtle three-dot zoom indicator for Outlook in the header. */
@Composable
fun OutlookZoomDots(zoom: OutlookZoom, activeColor: Color, mutedColor: Color, modifier: Modifier = Modifier) {
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.CenterVertically) {
        for (z in OutlookZoom.entries) {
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

@Composable
private fun OutlookTopBand(
    zoom: OutlookZoom,
    filter: OutlookFilter?,
    onlyWe: Boolean,
    hits: List<WeekDay>,
    today: String,
    onZoom: (OutlookZoom) -> Unit,
    onFilter: (OutlookFilter) -> Unit,
    onToggleWe: () -> Unit,
) {
    val p = dl
    val hasTimeFilter = filter != null
    Column(
        Modifier
            .fillMaxWidth()
            .background(Brush.verticalGradient(listOf(p.band, lerp(p.band, p.bg, 0.42f))))
            .padding(start = 12.dp, end = 12.dp, top = 6.dp, bottom = 9.dp),
    ) {
        // Row 1: active level title + Tage | Wochen | Monate pills
        Row(
            Modifier.fillMaxWidth().height(28.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(zoom.title, fontSize = 13.5.sp, fontWeight = FontWeight.Bold, color = p.accentInk)
                Text(zoom.sub, fontSize = 11.5.sp, color = p.ink3)
            }
            Row(
                Modifier
                    .clip(CircleShape)
                    .background(p.ink.copy(alpha = 0.08f))
                    .padding(2.dp),
                horizontalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                for (z in OutlookZoom.entries) {
                    val on = z == zoom
                    Box(
                        Modifier
                            .height(22.dp)
                            .clip(CircleShape)
                            .background(if (on) p.bg else Color.Transparent)
                            .clickable(role = Role.Tab) { onZoom(z) }
                            .semantics {
                                contentDescription = z.title
                                selected = on
                            }
                            .padding(horizontal = 8.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            z.short,
                            fontSize = 11.sp,
                            lineHeight = 11.sp,
                            fontWeight = if (on) FontWeight.Bold else FontWeight.SemiBold,
                            color = if (on) p.accentInk else p.ink3,
                            style = LocalTextStyle.current.copy(platformStyle = PlatformTextStyle(includeFontPadding = false)),
                        )
                    }
                }
            }
        }

        Spacer(Modifier.height(7.dp))

        // Row 2: Morgen · Nachmittag · Abend · Ganzer Tag
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(5.dp)) {
            for (f in OutlookFilter.entries) {
                val on = f == filter
                Box(
                    Modifier
                        .weight(1f)
                        .height(32.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(if (on) p.bg else p.bg.copy(alpha = 0.68f))
                        .border(1.dp, if (on) p.accent else p.line, RoundedCornerShape(10.dp))
                        .clickable(role = Role.Checkbox) { onFilter(f) }
                        .semantics { selected = on; contentDescription = f.label },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        f.label,
                        fontSize = 11.5.sp,
                        fontWeight = if (on) FontWeight.Bold else FontWeight.Medium,
                        color = if (on) p.accentInk else p.ink2,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }

        Spacer(Modifier.height(7.dp))

        // Row 3: "Nur Wochenende" modifier + inline hit summary
        Row(
            Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(
                Modifier
                    .height(28.dp)
                    .clip(CircleShape)
                    .background(if (onlyWe) p.accentSoft else p.bg.copy(alpha = 0.68f))
                    .border(1.dp, if (onlyWe) p.accent else p.line, CircleShape)
                    .clickable(role = Role.Checkbox, onClick = onToggleWe)
                    .semantics { selected = onlyWe; contentDescription = "Nur Wochenende" }
                    .padding(horizontal = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Box(
                    Modifier
                        .size(7.dp)
                        .clip(CircleShape)
                        .then(
                            if (onlyWe) Modifier.background(p.accent)
                            else Modifier.border(1.5.dp, p.ink3, CircleShape),
                        ),
                )
                Text(
                    "Nur Wochenende",
                    fontSize = 11.5.sp,
                    fontWeight = if (onlyWe) FontWeight.Bold else FontWeight.Medium,
                    color = if (onlyWe) p.accentInk else p.ink2,
                )
            }

            val summary = when {
                hasTimeFilter && hits.isNotEmpty() -> {
                    val first = hits.first().date
                    "${hits.size} Treffer · ab ${Words.dayAndMonth(first, today)}"
                }
                hasTimeFilter -> "Kein Treffer in der Ansicht"
                onlyWe -> "Nur Wochenenden"
                zoom == OutlookZoom.Days -> "7–22 Uhr · wischen"
                else -> "7–22 Uhr · scrollbar"
            }
            Text(
                summary,
                fontSize = 11.5.sp,
                color = if (hasTimeFilter && hits.isNotEmpty()) p.ink else p.ink2,
                fontWeight = if (hasTimeFilter && hits.isNotEmpty()) FontWeight.SemiBold else FontWeight.Normal,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                textAlign = TextAlign.End,
                modifier = Modifier.weight(1f).padding(start = 8.dp),
            )
        }
    }
    HorizontalDivider(color = p.line)
}

// =================================================================================================
// ZOOM 1 · TAGE (3-day side-by-side timeline with hour grid & event blocks)
// =================================================================================================

@Composable
private fun OutlookDaysView(
    today: String,
    dayOffset: Int,
    dayByIso: Map<String, WeekDay>,
    upcomingWeekends: List<List<WeekDay>>,
    filter: OutlookFilter?,
    onlyWe: Boolean,
    selectedDate: String?,
    onStep: (Int) -> Unit,
    onSelect: (String) -> Unit,
) {
    val p = dl
    val window = minutesOf(filter)
    val hasTimeFilter = filter != null
    val stepSize = if (onlyWe) 1 else 3
    val shownDates = remember(today, dayOffset, onlyWe, upcomingWeekends) {
        if (onlyWe) {
            upcomingWeekends
                .getOrNull(dayOffset.coerceIn(0, (upcomingWeekends.size - 1).coerceAtLeast(0)))
                ?.map { it.date }
                .orEmpty()
        } else {
            val base = LocalDate.parse(today).plusDays(dayOffset.toLong())
            (0L..2L).map { base.plusDays(it).toString() }
        }
    }
    val hours = listOf(7, 9, 11, 13, 15, 17, 19, 21)
    val gridHeight = 450.dp

    Column(
        Modifier
            .fillMaxSize()
            .swipe(dayOffset to onlyWe, onPrevious = { onStep(-stepSize) }, onNext = { onStep(stepSize) }),
    ) {
        // Day column header row with ‹ › steppers
        Row(
            Modifier
                .fillMaxWidth()
                .padding(start = 6.dp, end = 6.dp, top = 6.dp, bottom = 5.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                Modifier
                    .size(28.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(enabled = dayOffset > 0, role = Role.Button) { onStep(-stepSize) }
                    .alpha(if (dayOffset > 0) 1f else 0.3f),
                contentAlignment = Alignment.Center,
            ) {
                Text("‹", fontSize = 20.sp, color = p.ink2)
            }
            Row(Modifier.weight(1f), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for (iso in shownDates) {
                    val wd = dayByIso[iso]
                    val isToday = iso == today
                    val isWe = Dates.weekend(iso)
                    val isSel = iso == selectedDate
                    val isHit = wd != null && matchesTimeFilter(wd, filter)
                    Column(
                        Modifier
                            .weight(1f)
                            .clip(RoundedCornerShape(10.dp))
                            .background(if (isSel) p.accentSoft else Color.Transparent)
                            .alpha(if (hasTimeFilter && !isHit) 0.35f else 1f)
                            .clickable(role = Role.Button) { onSelect(iso) }
                            .padding(vertical = 3.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Text(
                            Words.weekday(iso),
                            fontSize = 11.sp,
                            fontWeight = if (isToday || isWe) FontWeight.SemiBold else FontWeight.Normal,
                            color = if (isToday || isWe) p.accentInk else p.ink3,
                        )
                        Text(
                            Words.headDate(iso, today),
                            fontSize = 14.sp,
                            fontWeight = if (isToday || isSel) FontWeight.Bold else FontWeight.SemiBold,
                            color = if (isToday) p.accentInk else p.ink,
                            maxLines = 1,
                        )
                    }
                }
            }
            Box(
                Modifier
                    .size(28.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(role = Role.Button) { onStep(stepSize) },
                contentAlignment = Alignment.Center,
            ) {
                Text("›", fontSize = 20.sp, color = p.ink2)
            }
        }
        HorizontalDivider(color = p.line)

        // Scrollable 07:00–22:00 grid
        Row(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(start = 6.dp, end = 10.dp, top = 10.dp, bottom = 20.dp),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            // Left hour labels
            Box(Modifier.width(28.dp).height(gridHeight)) {
                for (h in hours) {
                    val frac = ((h * 60 - FRAME_START) / FRAME_SPAN).coerceIn(0f, 1f)
                    Text(
                        "%02d".format(h),
                        fontSize = 10.sp,
                        color = p.ink3,
                        modifier = Modifier
                            .align(Alignment.TopEnd)
                            .offset(y = (gridHeight * frac) - 6.dp)
                            .padding(end = 3.dp),
                    )
                }
            }

            // Day columns (3 days normally, or Sa + So when onlyWe is active)
            for (iso in shownDates) {
                val wd = dayByIso[iso]
                val isSel = iso == selectedDate
                val isFreeDay = wd?.free == true
                val isHit = wd != null && matchesTimeFilter(wd, filter)
                val colBg = when {
                    isFreeDay -> lerp(p.bg, p.free, if (p.dark) 0.18f else 0.12f)
                    else -> lerp(p.bg, p.accentSoft, if (p.dark) 0.45f else 0.55f)
                }
                val colBorder = when {
                    isSel -> p.accent
                    isFreeDay -> p.free.copy(alpha = 0.55f)
                    else -> p.line
                }

                BoxWithConstraints(
                    Modifier
                        .weight(1f)
                        .height(gridHeight)
                        .alpha(if (hasTimeFilter && !isHit) 0.32f else 1f)
                        .clip(RoundedCornerShape(12.dp))
                        .background(colBg)
                        .border(if (isSel) 2.dp else 1.dp, colBorder, RoundedCornerShape(12.dp))
                        .clickable(role = Role.Button) { onSelect(iso) },
                ) {
                    val hDp = maxHeight
                    // Hour grid lines & active filter band
                    Canvas(Modifier.fillMaxSize()) {
                        for (h in hours) {
                            val y = ((h * 60 - FRAME_START) / FRAME_SPAN) * size.height
                            drawLine(p.line.copy(alpha = 0.7f), Offset(0f, y), Offset(size.width, y), 1.dp.toPx())
                        }
                        if (window != null && isHit) {
                            val top = ((window.first - FRAME_START) / FRAME_SPAN).coerceIn(0f, 1f) * size.height
                            val bot = ((window.second - FRAME_START) / FRAME_SPAN).coerceIn(0f, 1f) * size.height
                            drawRect(
                                Brush.verticalGradient(listOf(p.accent.copy(alpha = 0.24f), p.noon.copy(alpha = 0.34f))),
                                topLeft = Offset(0f, top),
                                size = Size(size.width, (bot - top).coerceAtLeast(0f)),
                            )
                            val dash = PathEffect.dashPathEffect(floatArrayOf(8f, 6f))
                            drawLine(p.accent, Offset(0f, top), Offset(size.width, top), 1.5.dp.toPx(), pathEffect = dash)
                            drawLine(p.accent, Offset(0f, bot), Offset(size.width, bot), 1.5.dp.toPx(), pathEffect = dash)
                        }
                    }

                    // Events in this day column
                    val events = wd?.entries?.filterIsInstance<SheetEntry.Event>().orEmpty()
                    val allDayEvents = events.filter { it.slot == null }
                    val timedEvents = events.filter { it.slot != null }

                    if (allDayEvents.isNotEmpty()) {
                        Column(
                            Modifier
                                .align(Alignment.TopCenter)
                                .fillMaxWidth()
                                .padding(3.dp),
                            verticalArrangement = Arrangement.spacedBy(2.dp),
                        ) {
                            for (e in allDayEvents.take(2)) {
                                Box(
                                    Modifier
                                        .fillMaxWidth()
                                        .clip(RoundedCornerShape(6.dp))
                                        .background(if (isFreeDay) p.free.copy(alpha = 0.18f) else p.raised)
                                        .border(1.dp, if (isFreeDay) p.free.copy(alpha = 0.45f) else p.line, RoundedCornerShape(6.dp))
                                        .padding(horizontal = 5.dp, vertical = 2.dp),
                                ) {
                                    Text(
                                        e.title,
                                        fontSize = 10.sp,
                                        fontWeight = FontWeight.SemiBold,
                                        color = if (isFreeDay) p.free else p.ink,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                        }
                    }

                    for (e in timedEvents) {
                        val slot = e.slot ?: continue
                        val startM = clockToMin(slot.start).coerceIn(FRAME_START, FRAME_END - 30)
                        val endM = clockToMin(slot.end).let { if (it <= startM) startM + 45 else it }.coerceIn(startM + 30, FRAME_END)
                        val topFrac = (startM - FRAME_START) / FRAME_SPAN
                        val heightFrac = ((endM - startM) / FRAME_SPAN).coerceAtLeast(0.075f)
                        val stripe = when {
                            e.birthday -> p.accent
                            e.color != null -> runCatching { Color(android.graphics.Color.parseColor(e.color)) }.getOrDefault(p.busy)
                            else -> p.busy
                        }
                        Row(
                            Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 3.dp)
                                .offset(y = hDp * topFrac)
                                .height((hDp * heightFrac).coerceAtLeast(26.dp))
                                .alpha(if (e.paused) 0.45f else 1f)
                                .clip(RoundedCornerShape(7.dp))
                                .background(p.raised)
                                .border(1.dp, p.line, RoundedCornerShape(7.dp)),
                        ) {
                            Box(Modifier.width(3.dp).fillMaxHeight().background(stripe))
                            Column(Modifier.padding(horizontal = 4.dp, vertical = 2.dp)) {
                                Text(
                                    e.title,
                                    fontSize = 10.5.sp,
                                    lineHeight = 12.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = p.ink,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    textDecoration = if (e.paused) TextDecoration.LineThrough else null,
                                )
                                Text(
                                    "${slot.start}–${slot.end}",
                                    fontSize = 9.sp,
                                    lineHeight = 11.sp,
                                    color = p.ink3,
                                    maxLines = 1,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

// =================================================================================================
// ZOOM 2 · WOCHEN (Horizontal sun bars per day, grouped by KW, scrollable)
// =================================================================================================

@Composable
private fun OutlookWeeksView(
    weeks: List<List<WeekDay>>,
    today: String,
    filter: OutlookFilter?,
    onlyWe: Boolean,
    selectedDate: String?,
    onSelect: (String) -> Unit,
) {
    val p = dl
    val window = minutesOf(filter)
    val hasTimeFilter = filter != null

    LazyColumn(
        Modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 12.dp, end = 12.dp, top = 4.dp, bottom = 28.dp),
    ) {
        for (week in weeks) {
            val shownDays = if (onlyWe) week.filter { Dates.weekend(it.date) } else week
            val first = shownDays.firstOrNull()?.date ?: continue
            val last = shownDays.last().date
            val kw = LocalDate.parse(week.first().date).get(IsoFields.WEEK_OF_WEEK_BASED_YEAR)
            item(key = "kw-${week.first().date}") {
                Row(
                    Modifier
                        .fillMaxWidth()
                        .padding(start = 4.dp, end = 4.dp, top = 10.dp, bottom = 4.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text("KW $kw", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = p.accentInk)
                    Text(Words.weekRange(first, last), fontSize = 11.sp, color = p.ink3)
                }
                HorizontalDivider(color = p.line)
            }
            items(shownDays, key = { "w-${it.date}" }) { wd ->
                val past = wd.date < today
                val isToday = wd.date == today
                val isWe = Dates.weekend(wd.date)
                val isSel = wd.date == selectedDate
                val isHit = matchesTimeFilter(wd, filter)
                val events = wd.entries.filterIsInstance<SheetEntry.Event>()

                Row(
                    Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(10.dp))
                        .background(if (isSel) p.raised else Color.Transparent)
                        .then(if (isSel) Modifier.border(1.5.dp, p.accent, RoundedCornerShape(10.dp)) else Modifier)
                        .alpha(if (hasTimeFilter && !isHit) 0.32f else if (past) 0.48f else 1f)
                        .clickable(role = Role.Button) { onSelect(wd.date) }
                        .padding(horizontal = 4.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.width(44.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                        Text(
                            Words.weekdayMarked(wd.date),
                            fontSize = 10.5.sp,
                            fontWeight = if (isToday || isWe) FontWeight.SemiBold else FontWeight.Normal,
                            color = if (isToday || isWe) p.accentInk else p.ink3,
                        )
                        Text(
                            "${Words.dayOfMonth(wd.date)}.",
                            fontSize = 16.sp,
                            lineHeight = 20.sp,
                            fontWeight = if (isToday) FontWeight.Bold else FontWeight.SemiBold,
                            color = if (isToday) p.accentInk else p.ink,
                        )
                    }
                    Column(Modifier.weight(1f).padding(start = 8.dp)) {
                        // Horizontal sun bar 07:00–22:00
                        Canvas(
                            Modifier
                                .fillMaxWidth()
                                .height(13.dp)
                                .clip(RoundedCornerShape(7.dp)),
                        ) {
                            val r = CornerRadius(size.height / 2)
                            val bg = when {
                                past -> p.lineStrong.copy(alpha = 0.32f)
                                isHit -> null
                                wd.free -> p.free.copy(alpha = 0.24f)
                                else -> p.accentSoft
                            }
                            if (bg != null) {
                                drawRoundRect(bg, Offset.Zero, size, r)
                            } else {
                                drawRoundRect(p.sunBrush, Offset.Zero, size, r)
                            }
                            for (b in wd.sun.busy) {
                                if (b.size < 2) continue
                                val l = ((b[0] - FRAME_START) / FRAME_SPAN).coerceIn(0f, 1f) * size.width
                                val e = ((b[1] - FRAME_START) / FRAME_SPAN).coerceIn(0f, 1f) * size.width
                                val w = (e - l).coerceAtLeast(3.dp.toPx())
                                drawRoundRect(
                                    if (past) p.ink3.copy(alpha = 0.5f) else p.busy,
                                    Offset(l, 0f),
                                    Size(w, size.height),
                                    CornerRadius(2.dp.toPx()),
                                )
                            }
                            if (window != null && isHit) {
                                val fl = ((window.first - FRAME_START) / FRAME_SPAN).coerceIn(0f, 1f) * size.width
                                val fr = ((window.second - FRAME_START) / FRAME_SPAN).coerceIn(0f, 1f) * size.width
                                val dash = PathEffect.dashPathEffect(floatArrayOf(6f, 4f))
                                drawLine(p.bg.copy(alpha = 0.85f), Offset(fl, 0f), Offset(fl, size.height), 1.5.dp.toPx(), pathEffect = dash)
                                drawLine(p.bg.copy(alpha = 0.85f), Offset(fr, 0f), Offset(fr, size.height), 1.5.dp.toPx(), pathEffect = dash)
                            }
                        }

                        Spacer(Modifier.height(3.dp))

                        Row(verticalAlignment = Alignment.CenterVertically) {
                            val phrase = when {
                                wd.free -> "$SUN Frei"
                                else -> Words.phrase(wd.sun.phrase, isToday).ifEmpty { "Vorbei" }
                            }
                            Text(
                                phrase,
                                fontSize = 11.5.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = if (wd.free) p.free else p.accentInk,
                                maxLines = 1,
                            )
                            if (events.isNotEmpty()) {
                                Text(
                                    " · " + events.joinToString(", ") { it.title },
                                    fontSize = 11.5.sp,
                                    color = p.ink2,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.weight(1f),
                                )
                            }
                        }
                    }
                }
                HorizontalDivider(color = p.line.copy(alpha = 0.7f))
            }
        }
    }
}

// =================================================================================================
// ZOOM 3 · MONATE (3-month horizon, comfortable vertical sun bars, scrollable)
// =================================================================================================

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun OutlookMonthsView(
    weeks: List<List<WeekDay>>,
    today: String,
    filter: OutlookFilter?,
    onlyWe: Boolean,
    selectedDate: String?,
    routine: Set<String>,
    onSelect: (String) -> Unit,
) {
    val p = dl
    val window = minutesOf(filter)
    val hasTimeFilter = filter != null
    val dayRange = if (onlyWe) 5L..6L else 0L..6L

    Column(Modifier.fillMaxSize()) {
        // Fixed weekday header
        Row(
            Modifier
                .fillMaxWidth()
                .padding(start = 8.dp, end = 12.dp, top = 6.dp, bottom = 5.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Text("KW", fontSize = 10.sp, color = p.ink3, textAlign = TextAlign.Center, modifier = Modifier.width(24.dp))
            for (i in dayRange) {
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
        HorizontalDivider(color = p.line)

        LazyColumn(
            Modifier.weight(1f).fillMaxWidth(),
            contentPadding = PaddingValues(start = 8.dp, end = 12.dp, top = 4.dp, bottom = 28.dp),
        ) {
            weeks.forEachIndexed { idx, week ->
                val shownDays = if (onlyWe) week.filter { Dates.weekend(it.date) } else week
                val thu = week.getOrNull(3)?.date ?: week.first().date
                val prevThu = weeks.getOrNull(idx - 1)?.let { it.getOrNull(3)?.date ?: it.first().date }
                val thuDate = LocalDate.parse(thu)
                val showMonth = prevThu == null || LocalDate.parse(prevThu).monthValue != thuDate.monthValue

                if (showMonth) {
                    item(key = "m-hdr-$thu") {
                        Row(
                            Modifier
                                .fillMaxWidth()
                                .padding(start = 28.dp, end = 2.dp, top = 12.dp, bottom = 4.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.Bottom,
                        ) {
                            Text(Words.monthLong(thu), fontSize = 13.sp, fontWeight = FontWeight.Bold, color = p.accentInk)
                            Text(thuDate.year.toString(), fontSize = 11.sp, color = p.ink3)
                        }
                    }
                }

                item(key = "m-wk-${week.first().date}") {
                    val kw = LocalDate.parse(week.first().date).get(IsoFields.WEEK_OF_WEEK_BASED_YEAR)
                    Column(Modifier.fillMaxWidth().padding(vertical = 6.dp)) {
                        Row(
                            Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(4.dp),
                            verticalAlignment = Alignment.Top,
                        ) {
                            Box(
                                Modifier.width(24.dp).padding(top = 3.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    kw.toString(),
                                    fontSize = 10.sp,
                                    lineHeight = 14.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = p.ink3,
                                    textAlign = TextAlign.Center,
                                    style = LocalTextStyle.current.copy(platformStyle = PlatformTextStyle(includeFontPadding = false)),
                                )
                            }
                            for (wd in shownDays) {
                                val past = wd.date < today
                                val isToday = wd.date == today
                                val isWe = Dates.weekend(wd.date)
                                val isSel = wd.date == selectedDate
                                val isHit = matchesTimeFilter(wd, filter)
                                val hasShadow = !past && wd.open > 0

                                Box(
                                    Modifier
                                        .weight(1f)
                                        .clip(RoundedCornerShape(9.dp))
                                        .alpha(if (hasTimeFilter && !isHit) 0.28f else if (past) 0.44f else 1f)
                                        .clickable(role = Role.Button) { onSelect(wd.date) }
                                        .padding(horizontal = 1.dp, vertical = 2.dp),
                                ) {
                                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                                        Box(
                                            Modifier
                                                .clip(CircleShape)
                                                .background(if (isToday) p.accentSoft else Color.Transparent)
                                                .padding(horizontal = 4.dp, vertical = 1.dp),
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            Text(
                                                Words.dayOfMonth(wd.date),
                                                fontSize = 11.sp,
                                                lineHeight = 14.sp,
                                                fontWeight = if (isToday || isHit) FontWeight.Bold else FontWeight.Medium,
                                                color = if (isToday || isWe || isHit) p.accentInk else p.ink,
                                                style = LocalTextStyle.current.copy(platformStyle = PlatformTextStyle(includeFontPadding = false)),
                                            )
                                        }
                                        Spacer(Modifier.height(3.dp))
                                        // Comfortable 38.dp vertical sun bar (07:00–22:00)
                                        Canvas(
                                            Modifier
                                                .fillMaxWidth()
                                                .height(38.dp)
                                                .clip(RoundedCornerShape(6.dp))
                                                .then(
                                                    if (isSel) Modifier.border(2.dp, p.ink, RoundedCornerShape(6.dp))
                                                    else if (wd.free && !isHit) Modifier.border(1.dp, p.free.copy(alpha = 0.5f), RoundedCornerShape(6.dp))
                                                    else Modifier.border(1.dp, p.accent.copy(alpha = if (isHit) 0.85f else 0.18f), RoundedCornerShape(6.dp)),
                                                ),
                                        ) {
                                            val r = CornerRadius(6.dp.toPx())
                                            when {
                                                past -> drawRoundRect(p.lineStrong.copy(alpha = 0.28f), Offset.Zero, size, r)
                                                isHit -> drawRoundRect(
                                                    Brush.verticalGradient(listOf(p.accent, p.noon, p.accent)),
                                                    Offset.Zero,
                                                    size,
                                                    r,
                                                )
                                                wd.free -> drawRoundRect(p.free.copy(alpha = 0.20f), Offset.Zero, size, r)
                                                else -> drawRoundRect(p.accentSoft, Offset.Zero, size, r)
                                            }
                                            for (b in wd.sun.busy) {
                                                if (b.size < 2) continue
                                                val t = ((b[0] - FRAME_START) / FRAME_SPAN).coerceIn(0f, 1f) * size.height
                                                val e = ((b[1] - FRAME_START) / FRAME_SPAN).coerceIn(0f, 1f) * size.height
                                                val h = (e - t).coerceAtLeast(3.dp.toPx())
                                                drawRoundRect(
                                                    if (past) p.ink3.copy(alpha = 0.5f) else p.busy,
                                                    Offset(0f, t),
                                                    Size(size.width, h),
                                                    CornerRadius(1.5.dp.toPx()),
                                                )
                                            }
                                            if (window != null && window.first > FRAME_START && isHit) {
                                                val y = ((window.first - FRAME_START) / FRAME_SPAN).coerceIn(0f, 1f) * size.height
                                                val dash = PathEffect.dashPathEffect(floatArrayOf(5f, 4f))
                                                drawLine(p.bg.copy(alpha = 0.8f), Offset(0f, y), Offset(size.width, y), 1.dp.toPx(), pathEffect = dash)
                                            }
                                        }
                                    }
                                    if (hasShadow) {
                                        Box(
                                            Modifier
                                                .align(Alignment.TopEnd)
                                                .size(4.5.dp)
                                                .clip(CircleShape)
                                                .background(p.shadow),
                                        )
                                    }
                                }
                            }
                        }

                        // Multi-day "free" petrol strip if any shown days in this week are marked free
                        val freeIndices = shownDays.mapIndexedNotNull { i, wd -> if (wd.free) i else null }
                        if (freeIndices.isNotEmpty()) {
                            val firstFree = freeIndices.first()
                            val lastFree = freeIndices.last()
                            val label = shownDays[firstFree].entries
                                .filterIsInstance<SheetEntry.Event>()
                                .firstOrNull { it.slot == null }
                                ?.title ?: "Frei"
                            Row(
                                Modifier.fillMaxWidth().padding(top = 4.dp),
                                horizontalArrangement = Arrangement.spacedBy(4.dp),
                            ) {
                                Spacer(Modifier.width(24.dp))
                                if (firstFree > 0) Spacer(Modifier.weight(firstFree.toFloat()))
                                Box(
                                    Modifier
                                        .weight((lastFree - firstFree + 1).toFloat())
                                        .clip(RoundedCornerShape(5.dp))
                                        .background(p.free.copy(alpha = 0.16f))
                                        .border(1.dp, p.free.copy(alpha = 0.5f), RoundedCornerShape(5.dp))
                                        .padding(horizontal = 6.dp, vertical = 1.dp),
                                ) {
                                    Text(
                                        "$SUN $label",
                                        fontSize = 10.5.sp,
                                        fontWeight = FontWeight.SemiBold,
                                        color = p.free,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                                if (lastFree < shownDays.lastIndex) Spacer(Modifier.weight((shownDays.lastIndex - lastFree).toFloat()))
                            }
                        }

                        // Special highlights (non-recurring events & birthdays)
                        val specials = shownDays.flatMap { wd ->
                            wd.entries.filterIsInstance<SheetEntry.Event>()
                                .filter { e -> !e.paused && (e.birthday || e.title !in routine) }
                                .map { wd.date to it }
                        }.take(5)
                        if (specials.isNotEmpty()) {
                            FlowRow(
                                Modifier.fillMaxWidth().padding(start = 28.dp, top = 5.dp),
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                                verticalArrangement = Arrangement.spacedBy(2.dp),
                            ) {
                                for ((date, e) in specials) {
                                    Row(horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.CenterVertically) {
                                        Text(Words.weekday(date), fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = p.ink3)
                                        Text(
                                            (if (e.birthday) "$SUN " else "") + e.title,
                                            fontSize = 11.sp,
                                            color = if (e.birthday) p.accentInk else p.ink2,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }
                                }
                            }
                        }
                    }
                    HorizontalDivider(color = p.line)
                }
            }
        }
    }
}

// =================================================================================================
// DAY PEEK SHEET (flat Daylet style, "Tag öffnen" + "Termin hier")
// =================================================================================================

@Composable
private fun OutlookDayPeek(
    wd: WeekDay,
    today: String,
    filter: OutlookFilter?,
    onClose: () -> Unit,
    onOpenDay: () -> Unit,
    onNewHere: () -> Unit,
) {
    val p = dl
    val isToday = wd.date == today
    val events = wd.entries.filterIsInstance<SheetEntry.Event>()
    val freeText = if (wd.free) "$SUN Frei" else Words.phrase(wd.sun.phrase, isToday)

    Column(
        Modifier
            .fillMaxWidth()
            .background(p.raised)
            .border(1.dp, p.line)
            .padding(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 14.dp),
    ) {
        Row(
            Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(
                Modifier.weight(1f),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Text(Words.dayAndMonth(wd.date, today), fontSize = 16.sp, fontWeight = FontWeight.Bold, color = p.ink)
                if (freeText.isNotEmpty()) {
                    Text(
                        "· $freeText",
                        fontSize = 12.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = if (wd.free) p.free else p.accentInk,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
            Box(
                Modifier
                    .size(32.dp)
                    .clip(CircleShape)
                    .clickable(role = Role.Button, onClick = onClose)
                    .semantics { contentDescription = "Schließen" },
                contentAlignment = Alignment.Center,
            ) {
                Text("×", fontSize = 20.sp, color = p.ink3)
            }
        }

        Spacer(Modifier.height(6.dp))

        if (events.isEmpty()) {
            Text(
                "$SUN Keine Termine – ganz frei",
                fontSize = 14.sp,
                color = p.ink2,
                modifier = Modifier.padding(vertical = 4.dp),
            )
        } else {
            for (e in events.take(4)) {
                Row(
                    Modifier
                        .fillMaxWidth()
                        .padding(vertical = 3.dp)
                        .alpha(if (e.past || e.paused) 0.5f else 1f),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        e.slot?.start ?: "ganzt.",
                        fontSize = 13.5.sp,
                        color = p.ink3,
                        modifier = Modifier.width(52.dp),
                    )
                    Text(
                        e.title,
                        fontSize = 14.5.sp,
                        fontWeight = FontWeight.Medium,
                        color = p.ink,
                        textDecoration = if (e.paused) TextDecoration.LineThrough else null,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    if (e.open > 0) {
                        Box(Modifier.padding(start = 6.dp, end = 4.dp).size(6.dp).clip(CircleShape).background(p.shadow))
                        Text("${e.open}", fontSize = 12.sp, color = p.ink3)
                    }
                }
            }
            if (events.size > 4) {
                Text("+ ${events.size - 4} weitere", fontSize = 12.sp, color = p.ink3, modifier = Modifier.padding(start = 52.dp, top = 2.dp))
            }
        }

        Spacer(Modifier.height(10.dp))

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            SheetButton("Tag öffnen", Modifier.weight(1f), onClick = onOpenDay)
            SheetButton(
                filter?.window(LocalWindows.current)?.let { "Termin (${it.suggest})" } ?: "Termin hier",
                Modifier.weight(1f),
                filled = true,
                onClick = onNewHere,
            )
        }
    }
}
