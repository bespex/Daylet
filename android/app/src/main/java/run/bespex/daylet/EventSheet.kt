package run.bespex.daylet

import run.bespex.daylet.kit.SHEET_WIDTH

import android.app.TimePickerDialog
import android.content.ActivityNotFoundException
import android.content.Context
import androidx.activity.compose.BackHandler
import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.LocalTime
import java.util.Locale

/** What the sheet of an event shows (benutzerfuehrung.md §3–§9). */
enum class Step {
    /** What it is and what it still needs. */
    View,
    Move,
    Edit,

    /** A new one: a name and its place. */
    New,

    /** The month, to choose a day. */
    Day,

    /** This one or the whole series. */
    Which,

    /** Guests may hear of it. */
    Guests,

    /** Which calendar, asked once. */
    Where,
}

/**
 * An event on the sheet; [new] is what was changed so far. [event] is missing for a birthday from the
 * contacts, which has only its [key], and for a new event, which has neither.
 */
class EventEdit(val event: PhoneEvent?, val key: Pair<String, String>?, val content: EventContent, first: Step) {
    var new by mutableStateOf(content)

    /** Why it could not be saved. */
    var problem by mutableStateOf<String?>(null)

    /** [Step.Which] and [Step.Guests] are about deleting. */
    var deleting by mutableStateOf(false)

    /** [Step.Day] sets the last day instead of the first. */
    var lastDay by mutableStateOf(false)

    // a new one only: its calendar, its RRULE, whether it gets its type's preparations
    var target by mutableStateOf<Long?>(null)
    var rule by mutableStateOf<String?>(null)
    var offerTaken by mutableStateOf(false)

    // a new one of a whole day or longer: is the user free, are they away
    var free by mutableStateOf(false)
    var away by mutableStateOf(false)
    /** The round whose time this one takes. */
    var round: Round? = null

    val asks get() = fresh && (new.time.allDay || new.time.minutes >= 24 * 60)

    private val way = mutableStateListOf(first)
    val step get() = way.last()
    val deeper get() = way.size > 1

    fun go(next: Step) {
        problem = null
        way += next
    }

    /** One level back; *Abbrechen* leaves the event as it was. */
    fun back() {
        if (!deeper) return
        problem = null
        way.removeAt(way.lastIndex)
        if (step == Step.View) new = content
    }

    val fresh get() = event == null && key == null
    val changed get() = new != content

    /** Title, time and place are the user's to change. */
    val own get() = fresh || event != null && event.writable && event.invitedBy == null

    /** This occurrence alone can become what is on the sheet. */
    val mayOne get() = event != null && (!event.series || event.singleFree)

    /** So can the whole series. */
    val mayAll get() = event != null && event.series && EventStore.wholeSeriesPossible(event, new)

    /** What could not be saved is not offered. */
    val mayDay get() = fresh || own && mayOne
    val mayTime get() = mayDay || own && event?.seriesTimeFree == true
}

/** The steps for a reminder at the event; `null`: the general one. */
private val TIMED = listOf(null, 0, 5, 10, 15, 30, 60, 120, 1440)

/** For all-day events, before the midnight they begin with: 18:00 and 9:00 the day before, 9:00 a week before. */
private val ALL_DAY = listOf(null, 360, 900, 6 * 1440 + 900)

private val RULES = listOf(null, "FREQ=DAILY", "FREQ=WEEKLY", "FREQ=MONTHLY", "FREQ=YEARLY")

private fun today() = LocalDate.now().toString()

/**
 * The sheet of an event. A tap shows it and changes nothing; *Verschieben* and *Bearbeiten* are steps
 * of their own. Nothing is written to the calendar before *Sichern*, always at the lower right.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun EventSheet(model: DayletModel, edit: EventEdit) {
    val p = dl
    ModalBottomSheet(
        onDismissRequest = { model.closeEdit() },
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        sheetMaxWidth = SHEET_WIDTH,
        containerColor = p.sheet,
        contentColor = p.ink,
        dragHandle = { BottomSheetDefaults.DragHandle(color = p.lineStrong) },
    ) {
        BackHandler(enabled = edit.deeper) { edit.back() }
        Column(
            Modifier
                .fillMaxWidth()
                .padding(start = 20.dp, end = 20.dp, bottom = 16.dp)
                .animateContentSize(),
        ) {
            when (edit.step) {
                Step.View -> ViewStep(model, edit)
                Step.Move -> MoveStep(model, edit)
                Step.Edit -> EditStep(model, edit)
                Step.New -> NewStep(model, edit)
                Step.Day -> MonthPicker(
                    model, if (edit.lastDay) edit.new.time.last else edit.new.time.first,
                    onCancel = { edit.back() },
                ) {
                    model.change(if (edit.lastDay) "lastDay" else "day", "date" to it)
                    edit.back()
                }
                Step.Which -> WhichStep(model, edit)
                Step.Guests -> GuestsStep(model, edit)
                Step.Where -> WhereStep(model, edit)
            }
        }
    }
}

// ---- view ---------------------------------------------------------------------------------------

@Composable
private fun ColumnScope.ViewStep(model: DayletModel, edit: EventEdit) {
    val p = dl
    val context = LocalContext.current
    val c = edit.content
    val t = c.time
    Body {
        Title(c.title)
        Marked(Icons.Clock) {
            // a birthday says what it is in its title
            Text(if (edit.event == null) Words.spokenDay(t.first, today()) else Words.when_(t, today()), fontSize = 16.sp, color = p.ink)
            val more = listOfNotNull(
                Words.whichDay(t.first, today()),
                Words.length(t.minutes).takeIf { !t.allDay && t.minutes > 0 },
                edit.event?.repeat?.let { Words.repeats(it, t.first) },
            )
            Small(more.joinToString(" · "))
            edit.event?.invitedBy?.let { Small("Eingeladen von $it") }
        }
        if (c.place.isNotBlank()) {
            Marked(Icons.Pin, after = routeTo(c.place)?.let { route ->
                {
                    // its text ends at the edge
                    Box(Modifier.offset(x = 10.dp)) {
                        Quiet("Route", "Route nach ${c.place}", {
                        try {
                            context.startActivity(route)
                        } catch (_: ActivityNotFoundException) {
                            edit.problem = "Auf dem Handy ist keine Karten-App."
                        }
                    }, color = p.accentInk)
                    }
                }
            }) { Text(c.place, fontSize = 16.sp, color = p.ink) }
        }
        if (c.place.isBlank() && edit.own) {
            // written like every change of the event: with *Sichern*
            PlaceIdea(model, edit) {
                edit.go(Step.Edit)
                edit.new = edit.new.copy(place = it)
            }
        }
        if (c.notes.isNotBlank()) {
            Marked(Icons.Note) { Text(c.notes.trim(), fontSize = 16.sp, color = p.ink, maxLines = 6, overflow = TextOverflow.Ellipsis) }
        }
        val chip = remember(edit, model.version) { model.chip(edit) }
        if (chip != null) EventChip(model, chip, Modifier.padding(vertical = 4.dp))
        if (chip?.span == null) remember(edit, model.version) { model.absence(edit) }?.let { s ->
            AbsenceToggles(s.free, s.away, Modifier.padding(vertical = 6.dp)) { free, away -> model.answer(s, free, away, quiet = true) }
        }
        Line()
        val preparations = remember(edit, model.version) { model.preparations(edit) }
        for (prep in preparations) {
            PrepRow(
                title = prep.title, done = prep.done, box = 34.dp,
                note = if (prep.done || prep.lead == Lead.SameDay) "" else Words.lead(prep.lead),
                onToggle = { model.toggle(prep.id) }, onOpen = { model.openPrep(prep.id) },
            )
        }
        var adding by remember(edit) { mutableStateOf(false) }
        if (adding) {
            var lead by remember(edit) { mutableStateOf(Lead.SameDay) }
            InlineAdd { model.addPreparation(edit, it, lead); adding = false }
            // on the day itself there is nothing to choose
            if (t.first > today()) Box(Modifier.padding(top = 4.dp)) { LeadChips(lead) { lead = it } }
        } else {
            Row(
                Modifier
                    .fillMaxWidth()
                    .heightIn(min = 44.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(role = Role.Button) { adding = true }
                    .semantics { contentDescription = "Vorbereitung hinzufügen" },
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("+", fontSize = 20.sp, color = p.ink3, modifier = Modifier.width(34.dp).padding(start = 4.dp))
                Text("Vorbereitung", fontSize = 16.sp, color = p.ink3)
            }
        }
        Problem(edit)
    }
    when {
        edit.event?.writable != true -> {}
        !edit.own -> Foot { SheetButton("Erinnerung ändern", Modifier.weight(1f).fillMaxHeight()) { edit.go(Step.Edit) } }
        else -> Foot {
            if (edit.mayTime) SheetButton("Verschieben", Modifier.weight(1f).fillMaxHeight()) { edit.go(Step.Move) }
            SheetButton("Bearbeiten", Modifier.weight(1f).fillMaxHeight()) { edit.go(Step.Edit) }
        }
    }
}

// ---- move ---------------------------------------------------------------------------------------

@Composable
private fun ColumnScope.MoveStep(model: DayletModel, edit: EventEdit) {
    Body {
        Title("${edit.content.title} verschieben", gap = 4)
        Placing(model, edit)
        Scope(edit)
        Problem(edit)
    }
    SaveFoot(model, edit)
}

/** Day and time, the week to choose the day in, the sun bar to push the event along. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Placing(model: DayletModel, edit: EventEdit, short: Boolean = false) {
    val p = dl
    val t = edit.new.time
    FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, itemVerticalAlignment = Alignment.CenterVertically) {
        // a new one: its last day can be chosen right here
        val both = edit.fresh && t.allDay
        Value("${Words.dayAndMonth(t.first, today())}${if (t.allDay && !both && t.last != t.first) " – ${Words.dayAndMonth(t.last, today())}" else ""}", "Tag", edit.mayDay, arrow = true) {
            edit.lastDay = false
            edit.go(Step.Day)
        }
        if (both) Value("– ${Words.dayAndMonth(t.last, today())}", "Letzter Tag", true, arrow = true) {
            edit.lastDay = true
            edit.go(Step.Day)
        }
        else if (t.allDay) Text("ganztägig", fontSize = 16.sp, color = p.ink2)
        else Row(verticalAlignment = Alignment.CenterVertically) {
            Clock(t.from, "Beginn", edit.mayTime) { model.change("from", "time" to it) }
            Text(" – ", fontSize = 18.sp, color = p.ink3)
            Clock(t.until, "Ende", edit.mayTime) { model.change("until", "time" to it) }
        }
    }
    // the keyboard leaves room for title, time and buttons only
    if (short) return
    val room = remember(t, edit, model.version) { model.room(edit) } ?: return
    if (edit.mayDay) {
        WeekRow(room.week, t.first, onStep = { model.change("shiftDay", "days" to it) }) { model.change("day", "date" to it) }
    }
    val bar = !t.allDay && t.minutes in 0 until 24 * 60
    if (bar) PlaceBar(room, t, Modifier.padding(top = 4.dp)) { model.change("from", "time" to it) }
    Text(
        Words.fit(t, room.clashes, LocalDateTime.now()),
        fontSize = 16.sp, color = p.ink2, modifier = Modifier.padding(top = 8.dp).heightIn(min = 22.dp),
    )
}

/** Where only this one or only the whole series can change, it says so before *Sichern*. */
@Composable
private fun Scope(edit: EventEdit) {
    val e = edit.event ?: return
    if (!edit.changed) return
    val day = edit.content.time.first
    val text = listOfNotNull(
        when {
            !e.series || edit.mayOne && edit.mayAll -> null
            edit.mayOne -> "Ändert nur ${Words.longDay(day, today())}."
            else -> "Ändert ${Words.wholeSeries(e.repeat.orEmpty(), day).replaceFirstChar { it.lowercase() }}."
        },
        "Die Gäste können davon erfahren.".takeIf { e.guests > 0 && edit.own },
    ).joinToString(" ")
    if (text.isNotEmpty()) Text(text, fontSize = 13.sp, color = dl.ink3, modifier = Modifier.padding(top = 4.dp))
}

// ---- new ----------------------------------------------------------------------------------------

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.NewStep(model: DayletModel, edit: EventEdit) {
    val p = dl
    val t = edit.new.time
    val focus = remember { FocusRequester() }
    // the keyboard is on its way: the sheet opens as small as it will be with it
    var opening by remember { mutableStateOf(edit.new.title.isEmpty()) }
    LaunchedEffect(Unit) {
        if (!opening) return@LaunchedEffect
        focus.requestFocus()
        delay(700)
        opening = false
    }
    val typing = opening || WindowInsets.isImeVisible
    Body {
        TitleField(model, edit, focus)
        if (!typing) {
            val offer = remember(edit.new.title) { model.offer(edit.new.title) }
            if (offer != null) {
                Row(Modifier.fillMaxWidth().heightIn(min = 40.dp), verticalAlignment = Alignment.CenterVertically) {
                    val what = offer.preparations.joinToString(", ") { it.title }
                    Text(
                        if (edit.offerTaken) "Mit Vorbereitung: $what" else "Vorher: $what",
                        fontSize = 16.sp, color = p.ink2, modifier = Modifier.weight(1f),
                    )
                    Box(Modifier.offset(x = 10.dp)) {
                        if (edit.offerTaken) Quiet("Ohne", "Ohne Vorbereitung", { edit.offerTaken = false })
                        else Quiet("Dazu", "Vorbereitung dazu: $what", { edit.offerTaken = true }, color = p.accentInk)
                    }
                }
            }
            if (edit.new.place.isBlank()) {
                PlaceIdea(model, edit) { edit.new = edit.new.copy(place = it) }
            } else {
                Marked(Icons.Pin, after = {
                    Box(Modifier.offset(x = 10.dp)) { Quiet("Ohne", "Ohne Ort", { edit.new = edit.new.copy(place = "") }) }
                }) { Text(edit.new.place, fontSize = 16.sp, color = p.ink) }
            }
        }
        Placing(model, edit, short = typing)
        if (!typing) {
            FlowRow(
                Modifier.fillMaxWidth().padding(top = 10.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                for (minutes in listOf(15) + FREE_LENGTHS) {
                    Chip(Words.shortLength(minutes), !t.allDay && t.minutes == minutes.toLong()) { model.change("length", "minutes" to minutes) }
                }
                Chip("Ganztägig", t.allDay) { model.change("allDay", "on" to !t.allDay) }
            }
            if (edit.asks) AbsenceToggles(edit.free, edit.away, Modifier.padding(top = 10.dp)) { f, a -> edit.free = f; edit.away = a }
        }
        // who comes from the free times sees it beside the keyboard too
        if (edit.round == null && model.usesPhone && (!typing || model.page == Page.Free)) {
            Box(Modifier.offset(x = (-10).dp).padding(top = 4.dp)) {
                Quiet("Erst andere fragen, ob es passt", "Erst andere fragen, ob es passt", { model.invite(edit) })
            }
        }
        Problem(edit)
    }
    Foot {
        SheetButton("Mehr angeben", Modifier.weight(1f).fillMaxHeight()) { edit.go(Step.Edit) }
        SheetButton("Sichern", Modifier.weight(1f).fillMaxHeight(), filled = true, enabled = edit.new.title.isNotBlank()) { model.save(edit) }
    }
}

@Composable
private fun Chip(text: String, on: Boolean, role: Role = Role.RadioButton, onClick: () -> Unit) {
    val p = dl
    val shape = RoundedCornerShape(12.dp)
    Box(
        Modifier
            .heightIn(min = 40.dp)
            .clip(shape)
            .border(if (on) 1.5.dp else 1.dp, if (on) p.ink else p.line, shape)
            .clickable(role = role, onClick = onClick)
            .padding(horizontal = 12.dp),
        contentAlignment = Alignment.Center,
    ) { Text(text, fontSize = 16.sp, color = if (on) p.ink else p.ink2, maxLines = 1) }
}

// ---- edit ---------------------------------------------------------------------------------------

@Composable
private fun ColumnScope.EditStep(model: DayletModel, edit: EventEdit) {
    val p = dl
    val c = edit.new
    val t = c.time
    LaunchedEffect(Unit) { if (edit.fresh) model.loadTargets() }
    Body {
        if (edit.own) {
            TitleField(model, edit)
            Marked(Icons.Clock, top = if (edit.mayDay) 20 else 22) {
                if (edit.mayDay) {
                    Row(
                        Modifier
                            .fillMaxWidth()
                            .heightIn(min = 40.dp)
                            .toggleable(t.allDay, role = Role.Switch) { model.change("allDay", "on" to it) },
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text("Ganztägig", fontSize = 16.sp, color = p.ink, modifier = Modifier.weight(1f))
                        Switch(t.allDay)
                    }
                }
                Moment("Beginn", t.first, t.from.takeIf { !t.allDay }, edit, last = false) { model.change("from", "time" to it) }
                Moment("Ende", t.last, t.until.takeIf { !t.allDay }, edit, last = true) { model.change("until", "time" to it) }
            }
            Line()
            Marked(Icons.Pin) { Written(c.place, "Ort") { edit.new = c.copy(place = it.replace("\n", " ")) } }
            if (c.place.isBlank()) PlaceIdea(model, edit, icon = false) { edit.new = edit.new.copy(place = it) }
        } else {
            Title(c.title)
        }
        val usual = model.notify?.let { n ->
            if (t.allDay) "${Words.noticeDay(n.allDay.on)}${if (n.allDay.on == "never") "" else ", ${n.allDay.at}"}" else Words.before(n.timed)
        }
        fun name(m: Int?) = when {
            m == null -> "wie üblich" + (usual?.let { " ($it)" } ?: "")
            t.allDay -> Words.beforeDay(m)
            else -> Words.before(m)
        }
        Marked(Icons.Bell) {
            val value = if (c.reminders.isEmpty()) name(null) else c.reminders.joinToString(", ") { name(it) }
            Pick("Erinnerung", value, if (t.allDay) ALL_DAY else TIMED, { name(it) }) { edit.new = c.copy(reminders = listOfNotNull(it)) }
        }
        if (edit.fresh) {
            Marked(Icons.Again) {
                Pick("Wiederholung", Words.rule(edit.rule), RULES, { Words.rule(it) }) { edit.rule = it }
            }
            if (model.targets.size > 1) {
                Marked(Icons.Calendar) {
                    val target = model.target(edit)
                    Pick("Kalender", target?.second?.name ?: "Kalender wählen", model.targets, { it.second.name }) { edit.target = it.first }
                }
            }
        }
        if (edit.own) {
            Marked(Icons.Note) { Written(c.notes, "Notiz") { edit.new = c.copy(notes = it) } }
        }
        if (edit.own && !edit.fresh) {
            Line()
            Box(
                Modifier
                    .heightIn(min = 44.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(role = Role.Button) { model.delete(edit) }
                    .padding(end = 12.dp),
                contentAlignment = Alignment.CenterStart,
            ) { Text("Termin löschen", fontSize = 16.sp, color = p.ink2) }
        }
        Scope(edit)
        Problem(edit)
    }
    SaveFoot(model, edit)
}

/**
 * An offer for the place, recognised from the title: the address of a contact, or where it was the
 * last time. *Dazu* takes it; if several fit equally well, *Wählen* lists them.
 */
@Composable
private fun PlaceIdea(model: DayletModel, edit: EventEdit, icon: Boolean = true, onTake: (String) -> Unit) {
    val p = dl
    val title = edit.new.title
    val found = model.placesFor(title) ?: return
    val first = found.offers.first()
    var open by remember(title) { mutableStateOf(false) }
    Marked(if (icon) Icons.Pin else "", after = {
        Box(Modifier.offset(x = 10.dp)) {
            if (found.sure) Quiet("Dazu", "Ort dazu: ${first.place}", { onTake(first.place) }, color = p.accentInk)
            else Quiet("Wählen", "Ort wählen", { open = true }, color = p.accentInk)
            DropdownMenu(open, onDismissRequest = { open = false }, containerColor = p.raised) {
                for (o in found.offers) DropdownMenuItem(
                    text = {
                        Column(Modifier.padding(vertical = 4.dp)) {
                            Text(o.place, fontSize = 16.sp, color = p.ink)
                            Small(Words.placeSource(o))
                        }
                    },
                    onClick = { open = false; onTake(o.place) },
                )
            }
        }
    }) {
        val more = found.offers.size - 1
        Column(if (more > 0) Modifier.fillMaxWidth().clickable(role = Role.Button, onClickLabel = "Orte zeigen") { open = true } else Modifier) {
            Text(if (found.sure) "${first.place}?" else "Welcher Ort?", fontSize = 16.sp, color = p.ink2)
            Small(
                if (!found.sure) "${found.offers.size} Orte passen zum Titel"
                else Words.placeSource(first) + if (more > 0) " · $more weitere" else "",
            )
        }
    }
}

/** *Beginn* or *Ende*: its day and its time, each opens its own choice. */
@Composable
private fun Moment(label: String, day: String, time: String?, edit: EventEdit, last: Boolean, onTime: (String) -> Unit) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text(label, fontSize = 16.sp, color = dl.ink, modifier = Modifier.weight(1f))
        Value(Words.dayAndMonth(day, today()), "$label, Tag", edit.mayDay, size = 16, start = 10) {
            edit.lastDay = last
            edit.go(Step.Day)
        }
        if (time != null) Clock(time, "$label, Uhrzeit", edit.mayTime, size = 16, start = 12, onPick = onTime)
    }
}

/** On or off, drawn in Daylet's accent; the row around it is what is tapped. */
@Composable
private fun Switch(on: Boolean) {
    val p = dl
    Box(
        Modifier.size(width = 42.dp, height = 24.dp).clip(CircleShape).background(if (on) p.accentFill else p.line).padding(3.dp),
        contentAlignment = if (on) Alignment.CenterEnd else Alignment.CenterStart,
    ) { Box(Modifier.size(18.dp).clip(CircleShape).background(if (on) p.onAccent else p.lineStrong)) }
}

/** A value whose choices open in a list. */
@Composable
private fun <T> Pick(label: String, value: String, options: List<T>, name: (T) -> String, onChoose: (T) -> Unit) {
    val p = dl
    var open by remember { mutableStateOf(false) }
    Box {
        Box(
            Modifier
                .fillMaxWidth()
                .heightIn(min = 24.dp)
                .clickable(role = Role.Button) { open = true }
                .semantics { contentDescription = "$label: $value" },
        ) { Text(value, fontSize = 16.sp, color = p.ink) }
        DropdownMenu(open, onDismissRequest = { open = false }, containerColor = p.raised) {
            for (o in options) {
                DropdownMenuItem(
                    text = { Text(name(o), fontSize = 16.sp, color = if (name(o) == value) p.accentInk else p.ink) },
                    onClick = { open = false; onChoose(o) },
                )
            }
        }
    }
}

// ---- questions ----------------------------------------------------------------------------------

/** The one question of a series, the same for changing and deleting, with the real date. */
@Composable
private fun ColumnScope.WhichStep(model: DayletModel, edit: EventEdit) {
    val e = edit.event ?: return
    val day = edit.content.time.first
    Body {
        Title(if (edit.deleting) "Was möchtest du löschen?" else "Was soll sich ändern?", gap = 2)
        Text(
            if (e.repeat == "other") "${edit.content.title} wiederholt sich." else "${edit.content.title} ist ${Words.repeats(e.repeat.orEmpty(), day)}.",
            fontSize = 16.sp, color = dl.ink3,
        )
        Problem(edit)
    }
    Column(Modifier.padding(top = 16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        fun act(whole: Boolean, following: Boolean = false) =
            if (edit.deleting) model.deleteEvent(edit, whole, following) else model.saveEvent(edit, whole, following)
        if (edit.mayOne) SheetButton("Nur ${Words.longDay(day, today())}", Modifier.fillMaxWidth(), filled = !edit.deleting) { act(false) }
        SheetButton("Ab ${Words.longDay(day, today())} alle folgenden", Modifier.fillMaxWidth()) { act(whole = false, following = true) }
        if (edit.deleting || edit.mayAll) SheetButton(Words.wholeSeries(e.repeat.orEmpty(), day), Modifier.fillMaxWidth()) { act(true) }
        Cancel(edit)
    }
}

@Composable
private fun ColumnScope.GuestsStep(model: DayletModel, edit: EventEdit) {
    val n = edit.event?.guests ?: 0
    Body {
        Title("Termin mit ${if (n == 1) "einem Gast" else "$n Gästen"} löschen?", gap = 2)
        Text("Dein Kalender kann eine Absage schicken.", fontSize = 16.sp, color = dl.ink3)
    }
    Foot {
        SheetButton("Abbrechen", Modifier.weight(1f).fillMaxHeight()) { edit.back() }
        SheetButton("Löschen", Modifier.weight(1f).fillMaxHeight()) { model.delete(edit) }
    }
}

@Composable
private fun ColumnScope.WhereStep(model: DayletModel, edit: EventEdit) {
    val p = dl
    Body {
        Title("In welchen Kalender?", gap = 2)
        Text("Daylet merkt ihn sich für das nächste Mal.", fontSize = 16.sp, color = p.ink3, modifier = Modifier.padding(bottom = 8.dp))
        for ((id, calendar) in model.targets) {
            Row(
                Modifier
                    .fillMaxWidth()
                    .heightIn(min = 52.dp)
                    .clip(RoundedCornerShape(10.dp))
                    .clickable(role = Role.Button) { edit.target = id; model.save(edit) },
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(Modifier.width(34.dp)) { Box(Modifier.size(10.dp).clip(CircleShape).background(calendar.color?.let { Color(it) } ?: p.ink3)) }
                Column {
                    Text(calendar.name, fontSize = 16.sp, color = p.ink)
                    if (calendar.account.isNotBlank() && calendar.account != calendar.name) Small(calendar.account)
                }
            }
        }
        Problem(edit)
    }
    Cancel(edit)
}

@Composable
private fun Cancel(edit: EventEdit) {
    Box(
        Modifier.fillMaxWidth().heightIn(min = 48.dp).clip(RoundedCornerShape(14.dp)).clickable(role = Role.Button) { edit.back() },
        contentAlignment = Alignment.Center,
    ) { Text("Abbrechen", fontSize = 16.sp, color = dl.ink2) }
}

// ---- pieces -------------------------------------------------------------------------------------

/** What scrolls if it has to; the buttons below always stay. */
@Composable
private fun ColumnScope.Body(content: @Composable ColumnScope.() -> Unit) {
    Column(Modifier.fillMaxWidth().weight(1f, fill = false).verticalScroll(rememberScrollState()), content = content)
}

@Composable
private fun Foot(content: @Composable RowScope.() -> Unit) {
    // equally high, also when one of them breaks its line
    Row(Modifier.fillMaxWidth().padding(top = 16.dp).height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(12.dp), content = content)
}

@Composable
private fun SaveFoot(model: DayletModel, edit: EventEdit) = Foot {
    SheetButton(if (edit.fresh) "Zurück" else "Abbrechen", Modifier.weight(1f).fillMaxHeight()) { edit.back() }
    SheetButton("Sichern", Modifier.weight(1f).fillMaxHeight(), filled = true, enabled = edit.new.title.isNotBlank() && (edit.fresh || edit.changed)) {
        model.save(edit)
    }
}

private val TITLE = TextStyle(fontSize = 23.sp, lineHeight = 29.sp, fontWeight = FontWeight.SemiBold)

@Composable
private fun Title(text: String, gap: Int = 8) =
    Text(text, style = TITLE, color = dl.ink, modifier = Modifier.padding(bottom = gap.dp))

@Composable
private fun TitleField(model: DayletModel, edit: EventEdit, focus: FocusRequester? = null) {
    WithNames(model, title = true, onChange = {
        // the offer taken belongs to the type the old title had
        if (edit.offerTaken && model.offer(it)?.name != model.offer(edit.new.title)?.name) edit.offerTaken = false
        edit.new = edit.new.copy(title = it.replace("\n", " "))
    }) { change ->
        Written(edit.new.title, if (edit.fresh) "Was hast du vor?" else "Titel", TITLE, last = true, focus = focus, onChange = change)
        edit.new.title
    }
    Spacer(Modifier.height(8.dp))
}

@Composable
private fun Small(text: String) = Text(text, fontSize = 13.sp, lineHeight = 18.sp, color = dl.ink3)

@Composable
private fun Line() = HorizontalDivider(Modifier.padding(vertical = 8.dp), color = dl.line)

@Composable
private fun Problem(edit: EventEdit) {
    edit.problem?.let { Text(it, fontSize = 16.sp, color = dl.accentInk, modifier = Modifier.padding(top = 8.dp)) }
}

/** One line of the sheet: a sign on the left edge, what it stands for beside it. */
@Composable
private fun Marked(icon: String, top: Int = 12, after: (@Composable () -> Unit)? = null, content: @Composable ColumnScope.() -> Unit) {
    Row(Modifier.fillMaxWidth().heightIn(min = 44.dp), verticalAlignment = Alignment.CenterVertically) {
        if (icon.isEmpty()) Spacer(Modifier.width(34.dp))
        else LineIcon(icon, Modifier.align(Alignment.Top).padding(top = top.dp).width(34.dp))
        Column(Modifier.weight(1f).padding(vertical = 10.dp), content = content)
        after?.invoke()
    }
}

/**
 * A field that is [Written], and below it contacts that finish what is typed. Only while typing: a
 * text that stood there before is left alone. [field] draws it and returns its text.
 */
@Composable
internal fun WithNames(
    model: DayletModel, title: Boolean, except: List<String> = emptyList(),
    onChange: (String) -> Unit, field: @Composable (change: (String) -> Unit) -> String,
) {
    LaunchedEffect(Unit) { model.loadNames() }
    var typed by remember { mutableStateOf<String?>(null) }
    val text = field { onChange(it); typed = it }
    if (text != typed) return
    val offers = model.namesFor(text, title).filter { it.name !in except }
    if (offers.isEmpty()) return
    Row(
        Modifier.fillMaxWidth().padding(top = 8.dp).horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        for (o in offers) Chip(o.name, false, Role.Button) { typed = null; onChange(o.text) }
    }
}

/** Text that is written where it stands. */
@Composable
internal fun Written(text: String, hint: String, style: TextStyle? = null, last: Boolean = false, focus: FocusRequester? = null, onChange: (String) -> Unit) {
    val p = dl
    val s = (style ?: TextStyle(fontSize = 16.sp, lineHeight = 22.sp)).copy(color = p.ink)
    val keyboard = LocalFocusManager.current
    // a text put there by something else, such as a name that was offered, is written on at its end
    var field by remember { mutableStateOf(TextFieldValue(text, TextRange(text.length))) }
    val shown = if (field.text == text) field else TextFieldValue(text, TextRange(text.length))
    BasicTextField(
        shown,
        {
            val new = it.text
            // the enter key of a keyboard that does not know "done"
            if (last && new.length == text.length + 1 && new.count { c -> c == '\n' } > text.count { c -> c == '\n' }) keyboard.clearFocus()
            else {
                field = it
                if (new != text) onChange(new)
            }
        },
        textStyle = s,
        cursorBrush = SolidColor(p.accent),
        keyboardOptions = KeyboardOptions(
            capitalization = KeyboardCapitalization.Sentences,
            imeAction = if (last) ImeAction.Done else ImeAction.Default,
        ),
        keyboardActions = KeyboardActions(onDone = { keyboard.clearFocus() }),
        modifier = Modifier
            .fillMaxWidth()
            .then(if (focus != null) Modifier.focusRequester(focus) else Modifier)
            .semantics { contentDescription = hint },
        decorationBox = { inner ->
            Box {
                if (text.isEmpty()) Text(hint, style = s.copy(color = p.ink3))
                inner()
            }
        },
    )
}

/** Day or time, dark like every value; an arrow where it opens the month. */
@Composable
private fun Value(text: String, label: String, enabled: Boolean, size: Int = 18, start: Int = 0, arrow: Boolean = false, onClick: () -> Unit) {
    Row(
        Modifier
            .heightIn(min = 44.dp)
            .clip(RoundedCornerShape(8.dp))
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = "$label: $text" }
            .padding(start = start.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text, fontSize = size.sp, fontWeight = if (size > 16) FontWeight.Medium else FontWeight.Normal,
            color = if (enabled) dl.ink else dl.ink3, maxLines = 1,
        )
        if (arrow && enabled) Arrow(Modifier.padding(start = 7.dp))
    }
}

@Composable
internal fun Clock(time: String, label: String, enabled: Boolean, size: Int = 18, start: Int = 0, onPick: (String) -> Unit) {
    val context = LocalContext.current
    Value(time, label, enabled, size, start) { pickTime(context, time, onPick) }
}

/** The system's clock in Daylet's accent, for the exact minute. */
private fun pickTime(context: Context, now: String, onPick: (String) -> Unit) {
    val t = LocalTime.parse(now)
    TimePickerDialog(
        context, R.style.TimeDialog,
        { _, hour, minute -> onPick("%02d:%02d".format(Locale.ROOT, hour, minute)) }, t.hour, t.minute, true,
    ).show()
}
