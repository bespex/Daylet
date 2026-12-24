package run.bespex.daylet

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.temporal.TemporalAdjusters
import run.bespex.daylet.kit.SHEET_WIDTH
import run.bespex.daylet.kit.formWidth

/** So many weeks at first, and so many more with *Weitere Wochen*. */
private const val WEEKS = 5
private const val MORE_WEEKS = 4

/** What was found, and for which question: an old answer never stands under a new beginning. */
private data class Found(val start: LocalDate, val weeks: Int, val times: List<FreeTime>)

private enum class Asking { Length, From }

/**
 * *Frei*: where something of a length fits (*Wann passt es?*). A list of free times and no calendar:
 * time of day, length and beginning above, a tap on a time opens the sheet of a new event there.
 */
@Composable
fun FreePage(model: DayletModel) {
    val today = LocalDate.parse(model.day?.today ?: LocalDate.now().toString())
    val start = model.freeFrom?.takeIf { it > today } ?: today
    var weeks by remember(start) { mutableIntStateOf(WEEKS) }
    var found by remember { mutableStateOf<Found?>(null) }
    var asking by remember { mutableStateOf<Asking?>(null) }
    val askAccess = LocalAskAccess.current
    val monday = start.with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY))
    val list = rememberLazyListState()

    LaunchedEffect(start, weeks, model.freeWindow, model.freeMinutes, model.version, model.access) {
        val days = monday.plusWeeks(weeks.toLong()).toEpochDay() - start.toEpochDay()
        model.freeTimes(start, days.toInt())?.let { found = Found(start, weeks, it) }
    }
    LaunchedEffect(start, model.freeWindow, model.freeMinutes, model.freeWeekend) { list.scrollToItem(0) }

    BackHandler(enabled = model.invite != null) { model.invite = null }
    // a round coming (back) is put above what is in sight: at the top, show it
    LaunchedEffect(model.rounds.size) { if (list.firstVisibleItemIndex <= model.rounds.size) list.scrollToItem(0) }
    Column(Modifier.fillMaxSize()) {
        Controls(model, today) { asking = it }
        if (model.usesPhone && model.access == false) {
            // without the calendars everything would look free
            Column(Modifier.formWidth().padding(20.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
                Text("Daylet darf die Kalender noch nicht lesen und weiß deshalb nicht, wann du frei hast.", fontSize = 16.sp, lineHeight = 22.sp, color = dl.ink2)
                Fill("Zugriff erlauben", askAccess)
            }
        } else {
            val shown = found?.takeIf { it.start == start }
            if (shown == null) {
                Text("Kalender werden gelesen …", fontSize = 16.sp, color = dl.ink3, modifier = Modifier.formWidth().padding(20.dp))
            } else {
                Box(Modifier.weight(1f)) { Times(model, shown, today, monday, list) { weeks += MORE_WEEKS } }
                model.invite?.let { InviteFoot(it) { model.invite = null } }
            }
        }
    }
    when (asking) {
        Asking.Length -> LengthSheet(model) { asking = null }
        Asking.From -> FromSheet(model, today) { asking = null }
        null -> {}
    }
}

@Composable
private fun Times(
    model: DayletModel, found: Found, today: LocalDate, monday: LocalDate,
    list: LazyListState, onMore: () -> Unit,
) {
    val p = dl
    val times = remember(found, model.freeWeekend) {
        found.times.filter { !model.freeWeekend || Dates.weekend(it.date) }
            .groupBy { LocalDate.parse(it.date).with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY)) }
    }
    val far = found.start >= today.plusMonths(3)
    LazyColumn(Modifier.formWidth().fillMaxSize(), state = list, contentPadding = PaddingValues(start = 20.dp, end = 20.dp, bottom = 24.dp)) {
        val invite = model.invite
        if (invite == null) {
            items(model.rounds, key = { "r" + it.id }) { r -> Box(Modifier.padding(top = 12.dp)) { RoundCard(r, today) { model.viewing = r.id } } }
            if (model.usesPhone) item(key = "several") {
                Row(
                    Modifier
                        .padding(top = 10.dp)
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(12.dp))
                        .clickable(role = Role.Button) { model.invite = Invite() }
                        .heightIn(min = 48.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(Modifier.size(34.dp).clip(CircleShape).background(p.accentFill), contentAlignment = Alignment.Center) {
                        LineIcon(Icons.Ask, size = 20.dp, color = p.onAccent)
                    }
                    Text("Anderen mehrere Zeiten vorschlagen", fontSize = 15.sp, color = p.ink, modifier = Modifier.padding(start = 12.dp))
                }
            }
        } else item(key = "hint") {
            Text(
                if (invite.offers.isEmpty()) "Tippe die Zeiten an, die du anbieten willst." else "Tippe weitere Zeiten an, die du anbieten willst.",
                fontSize = 14.sp, lineHeight = 20.sp, color = p.ink2, modifier = Modifier.padding(top = 14.dp),
            )
        }
        if (far) item(key = "far") {
            Text("So weit voraus steht oft noch wenig im Kalender.", fontSize = 13.sp, lineHeight = 18.sp, color = p.ink3, modifier = Modifier.padding(top = 14.dp))
        }
        for (w in 0 until found.weeks) {
            val first = monday.plusWeeks(w.toLong())
            val here = times[first].orEmpty()
            item(key = "w$first") {
                Text(
                    Words.freeWeek(first, today), fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = p.ink3,
                    modifier = Modifier.padding(top = if (w == 0) 8.dp else 20.dp, bottom = 2.dp),
                )
                if (here.isEmpty()) {
                    Text(Words.nothingFree(model.freeWindow, model.freeMinutes), fontSize = 14.sp, color = p.ink3, modifier = Modifier.padding(vertical = 8.dp))
                }
            }
            items(here, key = { "${it.date}/${it.from}" }) { t ->
                val picked = invite?.let { model.offersIn(it, t, here).isNotEmpty() }
                TimeRow(t, model.freeWindow, today, picked) { if (invite == null) model.newEventIn(t) else model.pick(invite, t, here) }
            }
        }
        item(key = "more") {
            Box(Modifier.padding(top = 10.dp)) { Quiet("Weitere Wochen", "Weitere Wochen zeigen", onMore, color = p.accentInk) }
        }
    }
}

@Composable
private fun TimeRow(t: FreeTime, window: FreeWindow, today: LocalDate, picked: Boolean?, onClick: () -> Unit) {
    val p = dl
    // what is offered already is not offered twice
    val shut = picked != null && t.offered != null
    // grows with the type, so that the times stay in one line
    val days = (92 * LocalDensity.current.fontScale).dp
    Column(
        Modifier.fillMaxWidth()
            .clickable(enabled = !shut, role = if (picked == null) Role.Button else Role.Checkbox, onClickLabel = if (picked == null) "Termin anlegen" else null, onClick = onClick)
            .then(if (picked == null || shut) Modifier else Modifier.semantics { toggleableState = if (picked) ToggleableState.On else ToggleableState.Off })
            .alpha(if (t.offered != null) 0.75f else 1f),
    ) {
        Row(Modifier.fillMaxWidth().heightIn(min = 48.dp).padding(vertical = 10.dp)) {
            Text(
                Words.freeDay(t.date, today), fontSize = 16.sp, maxLines = 1, fontWeight = FontWeight.SemiBold,
                color = if (Dates.weekend(t.date)) p.accentInk else p.ink, modifier = Modifier.width(days),
            )
            Column(Modifier.weight(1f)) {
                Text(Words.freeSpan(t, window), fontSize = 16.sp, color = p.ink)
                val beside = Words.beside(t)
                if (beside.isNotEmpty()) {
                    Text(beside, fontSize = 13.sp, lineHeight = 18.sp, color = p.ink3, maxLines = 2, overflow = TextOverflow.Ellipsis)
                }
            }
            if (picked != null && !shut) Box(Modifier.align(Alignment.CenterVertically).padding(start = 10.dp)) { Tick(picked) }
        }
        HorizontalDivider(color = p.line)
    }
}

// ---- what is asked for --------------------------------------------------------------------------

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Controls(model: DayletModel, today: LocalDate, onAsk: (Asking) -> Unit) {
    val p = dl
    // the band reaches across a wide window, what stands in it is as wide as the list
    Box(Modifier.fillMaxWidth().background(Brush.verticalGradient(listOf(p.band, p.bg)))) {
        Column(Modifier.formWidth().padding(start = 20.dp, end = 20.dp, top = 10.dp, bottom = 4.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for (w in FreeWindow.entries) {
                    // the long words get more room, so that none of them breaks
                    Option(w.label, model.freeWindow == w, Modifier.weight(if (w.label.length > 6) 1.3f else 1f)) { model.freeWindow = w }
                }
            }
            FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, itemVerticalAlignment = Alignment.CenterVertically) {
                Row(
                    Modifier
                        .heightIn(min = 44.dp)
                        .clip(RoundedCornerShape(8.dp))
                        .clickable(role = Role.Checkbox) { model.freeWeekend = !model.freeWeekend }
                        .semantics { toggleableState = if (model.freeWeekend) ToggleableState.On else ToggleableState.Off },
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Tick(model.freeWeekend)
                    Text("Nur Wochenende", fontSize = 14.sp, color = p.ink2, modifier = Modifier.padding(start = 8.dp, end = 4.dp))
                }
                // the whole day has no length to choose
                if (model.freeWindow != FreeWindow.WholeDay) {
                    Ask(Words.shortLength(model.freeMinutes), "Dauer: ${Words.shortLength(model.freeMinutes)}", false) { onAsk(Asking.Length) }
                }
                val from = Words.freeFrom(model.freeFrom?.takeIf { it > today }, today)
                Ask(from, "Zeitraum: $from", model.freeFrom != null) { onAsk(Asking.From) }
            }
        }
    }
}

/** The kit's square check, only to look at: the whole row is what one taps. */
@Composable
private fun Tick(on: Boolean) {
    val p = dl
    val shape = RoundedCornerShape(5.dp)
    Box(
        Modifier.size(20.dp).clip(shape).background(if (on) p.accent else p.bg).border(1.5.dp, if (on) p.accent else p.lineStrong, shape),
        contentAlignment = Alignment.Center,
    ) { if (on) LineIcon("M6 12.500l4 4 8-9", size = 16.dp, color = p.onAccent) }
}

@Composable
private fun Ask(text: String, label: String, set: Boolean, onClick: () -> Unit) {
    val p = dl
    Row(
        Modifier
            .heightIn(min = 44.dp)
            .clip(RoundedCornerShape(8.dp))
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label }
            .padding(horizontal = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text, fontSize = 14.sp, fontWeight = if (set) FontWeight.SemiBold else FontWeight.Normal, color = if (set) p.accentInk else p.ink2)
        Arrow(Modifier.padding(start = 6.dp))
    }
}

@Composable
internal fun Option(text: String, on: Boolean, modifier: Modifier = Modifier, enabled: Boolean = true, onClick: () -> Unit) {
    val p = dl
    val shape = RoundedCornerShape(12.dp)
    Box(
        modifier
            .heightIn(min = 44.dp)
            .alpha(if (enabled) 1f else 0.4f)
            .clip(shape)
            .background(p.bg)
            .border(if (on) 1.5.dp else 1.dp, if (on) p.accent else p.line, shape)
            .clickable(enabled = enabled, role = Role.RadioButton, onClick = onClick)
            .semantics { selected = on }
            .padding(horizontal = 4.dp),
        contentAlignment = Alignment.Center,
    ) {
        // shrinks a little with large type instead of being cut off
        BasicText(
            text, maxLines = 1,
            style = LocalTextStyle.current.merge(
                TextStyle(fontWeight = if (on) FontWeight.SemiBold else FontWeight.Normal, color = if (on) p.accentInk else p.ink2),
            ),
            autoSize = TextAutoSize.StepBased(minFontSize = 8.sp, maxFontSize = 13.sp, stepSize = 0.5.sp),
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun AskSheet(title: String, onClose: () -> Unit, content: @Composable () -> Unit) {
    val p = dl
    ModalBottomSheet(
        onDismissRequest = onClose,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        sheetMaxWidth = SHEET_WIDTH,
        containerColor = p.sheet,
        contentColor = p.ink,
        dragHandle = { BottomSheetDefaults.DragHandle(color = p.lineStrong) },
    ) {
        Column(
            Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(start = 20.dp, end = 20.dp, bottom = 20.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(title, fontSize = 23.sp, fontWeight = FontWeight.Bold, color = p.ink, modifier = Modifier.padding(bottom = 6.dp))
            content()
        }
    }
}

/** [all] in rows of [columns], every cell as wide as the others. */
@Composable
internal fun <T> Grid(all: List<T>, columns: Int, cell: @Composable (T, Modifier) -> Unit) {
    for (row in all.chunked(columns)) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            for (one in row) cell(one, Modifier.weight(1f))
        }
    }
}

@Composable
private fun LengthSheet(model: DayletModel, onClose: () -> Unit) = AskSheet("Wie lange?", onClose) {
    Grid(FREE_LENGTHS, 3) { minutes, cell ->
        Option(Words.shortLength(minutes), model.freeMinutes == minutes, cell) {
            model.freeMinutes = minutes
            onClose()
        }
    }
}

@Composable
private fun FromSheet(model: DayletModel, today: LocalDate, onClose: () -> Unit) = AskSheet("Ab wann suchst du?", onClose) {
    val p = dl
    val choose: (LocalDate?) -> Unit = {
        model.freeFrom = it
        onClose()
    }
    // late in the year the months to come are the next year's
    var year by remember { mutableIntStateOf((model.freeFrom ?: today.plusMonths(1)).year) }
    if (model.freeFrom != null) Option("Ab jetzt", false, Modifier.fillMaxWidth()) { choose(null) }
    Grid(listOf(1L to "In 1 Monat", 3L to "In 3 Monaten", 6L to "In 6 Monaten", 12L to "In 1 Jahr"), 2) { (months, name), cell ->
        Option(name, model.freeFrom == today.plusMonths(months), cell) { choose(today.plusMonths(months)) }
    }
    Row(Modifier.fillMaxWidth().padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        Turn("‹", "Voriges Jahr") { if (year > today.year) year-- }
        Text(
            "$year", fontSize = 18.sp, fontWeight = FontWeight.SemiBold, color = p.ink,
            textAlign = TextAlign.Center, modifier = Modifier.weight(1f),
        )
        Turn("›", "Nächstes Jahr") { year++ }
    }
    Grid((1..12).toList(), 3) { month, cell ->
        val first = LocalDate.of(year, month, 1)
        val current = year == today.year && month == today.monthValue
        Option(Words.monthLong(first.toString()), model.freeFrom == first, cell, enabled = current || first > today) {
            choose(first.takeIf { !current })
        }
    }
}
