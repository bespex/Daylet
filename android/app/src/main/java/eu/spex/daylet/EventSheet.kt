package eu.spex.daylet

import android.app.DatePickerDialog
import android.app.TimePickerDialog
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.time.LocalDate
import java.util.Calendar as JavaCalendar
import java.util.Locale

/** An event while it is edited; [new] is what is on the sheet. */
class EventEdit(val event: PhoneEvent) {
    var new by mutableStateOf(event.content)

    /** Why it could not be saved. */
    var problem by mutableStateOf<String?>(null)

    /** *Mehr* is open. */
    var more by mutableStateOf(false)
    val changed get() = new != event.content
}

/** The steps for a reminder at the event; `null`: the general one. */
private val TIMED = listOf(null, 0, 5, 10, 15, 30, 60, 120, 1440)

/** For all-day events, before the midnight they begin with: 18:00 and 9:00 the day before, 9:00 a week before. */
private val ALL_DAY = listOf(null, 360, 900, 6 * 1440 + 900)

/**
 * The sheet of an event (termine-bearbeiten.md): title, day and time lie open, to be changed in place;
 * the rest is under *Mehr*. Nothing is written before *Sichern*.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun EventSheet(model: DayletModel, edit: EventEdit) {
    val p = dl
    val e = edit.event
    val own = e.writable && e.invitedBy == null
    ModalBottomSheet(
        onDismissRequest = { model.closeEdit() },
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        containerColor = p.bg,
        contentColor = p.ink,
    ) {
        Column(
            Modifier
                .fillMaxWidth()
                .imePadding()
                .verticalScroll(rememberScrollState())
                .padding(start = 20.dp, end = 20.dp, bottom = 20.dp)
                .animateContentSize(),
        ) {
            Line(
                edit.new.title, "Titel", own,
                TextStyle(fontSize = 22.sp, lineHeight = 28.sp, fontWeight = FontWeight.SemiBold, color = p.ink),
            ) { edit.new = edit.new.copy(title = it.replace("\n", " ")) }
            Row(Modifier.padding(top = 2.dp, bottom = 14.dp), verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.size(8.dp).clip(CircleShape).background(e.color?.let { Color(it) } ?: p.ink3))
                Text(
                    listOfNotNull(e.calendar, "wiederholt sich".takeIf { e.series }).joinToString(" · "),
                    fontSize = 13.sp, color = p.ink3, modifier = Modifier.padding(start = 8.dp),
                )
            }
            HorizontalDivider(color = p.line)
            When(model, edit, own)
            if (edit.more && own || edit.new.place.isNotEmpty() || e.content.place.isNotEmpty()) {
                Field("Ort") {
                    Line(edit.new.place, "Ort ergänzen", own) { edit.new = edit.new.copy(place = it.replace("\n", " ")) }
                }
            }
            hint(e)?.let { Text(it, fontSize = 13.sp, lineHeight = 18.sp, color = p.ink3, modifier = Modifier.padding(vertical = 8.dp)) }
            AnimatedVisibility(edit.more) { More(model, edit, own) }
            edit.problem?.let { Text(it, fontSize = 14.sp, color = p.accentInk, modifier = Modifier.padding(top = 8.dp)) }
            Actions(model, edit)
        }
    }
}

private fun hint(e: PhoneEvent): String? = when {
    !e.writable -> "Dieser Kalender lässt sich nicht ändern."
    e.invitedBy != null -> "Eingeladen von ${e.invitedBy}. Titel, Zeit und Ort kann nur ändern, wer eingeladen hat."
    !e.singleFree -> "Diese Serie wird mit keinem Konto abgeglichen. Ändern oder löschen lässt sie sich nur als Ganzes."
    e.guests > 0 -> "${if (e.guests == 1) "1 Gast" else "${e.guests} Gäste"}. Ob sie von einer Änderung erfahren, entscheidet dein Kalender-Anbieter."
    else -> null
}

/** Day with ‹ ›, from and until; what lies on another day says so. */
@Composable
private fun When(model: DayletModel, edit: EventEdit, own: Boolean) {
    val p = dl
    val pick = rememberPickers()
    val t = edit.new.time
    // what could not be saved is not offered
    val day = own && edit.event.singleFree
    val hours = day || own && edit.event.seriesTimeFree
    Row(Modifier.fillMaxWidth().padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        if (day) Step("‹", "Einen Tag früher") { model.change("shiftDay", "days" to -1) }
        Value(
            "${Words.weekdayLong(t.first)}, ${Words.headDate(t.first, LocalDate.now().toString())}",
            "Tag", day, Modifier.weight(1f), center = day,
        ) { pick.day(t.first) { model.change("day", "date" to it) } }
        if (day) Step("›", "Einen Tag später") { model.change("shiftDay", "days" to 1) }
    }
    if (!t.allDay) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Value(t.from, "Beginn", hours) { pick.time(t.from) { model.change("from", "time" to it) } }
            Text("–", fontSize = 18.sp, color = p.ink3, modifier = Modifier.padding(end = 8.dp))
            Value(t.until, "Ende", hours) { pick.time(t.until) { model.change("until", "time" to it) } }
            if (t.last != t.first) Text(Words.shortDate(t.last), fontSize = 13.sp, color = p.ink2)
            Spacer(Modifier.weight(1f))
            Text(Words.length(t.minutes), fontSize = 14.sp, color = p.ink3)
        }
    } else {
        Text(
            if (t.last == t.first) "ganztägig" else "ganztägig bis ${Words.shortDate(t.last)}",
            fontSize = 14.sp, color = p.ink3, modifier = Modifier.padding(vertical = 10.dp),
        )
    }
}

/** What is needed less often. */
@Composable
private fun More(model: DayletModel, edit: EventEdit, own: Boolean) {
    val pick = rememberPickers()
    val c = edit.new
    Column {
        if (edit.event.writable) {
            val usual = model.notify?.let { n ->
                if (c.time.allDay) "${Words.noticeDay(n.allDay.on)}${if (n.allDay.on == "never") "" else ", ${n.allDay.at}"}" else Words.before(n.timed)
            }
            fun name(m: Int?) = when {
                m == null -> "wie üblich" + (usual?.let { " ($it)" } ?: "")
                c.time.allDay -> Words.beforeDay(m)
                else -> Words.before(m)
            }
            val value = if (c.reminders.isEmpty()) name(null) else c.reminders.joinToString(", ") { name(it) }
            Choice("Erinnerung", value, if (c.time.allDay) ALL_DAY else TIMED, { name(it) }) {
                edit.new = c.copy(reminders = listOfNotNull(it))
            }
        }
        if (own && edit.event.singleFree) {
            Setting("Ganztägig", if (c.time.allDay) "ja" else "nein") { model.change("allDay", "on" to !c.time.allDay) }
            Setting("Letzter Tag", Words.shortDate(c.time.last)) { pick.day(c.time.last, from = c.time.first) { model.change("lastDay", "date" to it) } }
        }
        if (own || c.notes.isNotBlank()) {
            Field("Notiz") { Line(c.notes, "Notiz ergänzen", own) { edit.new = c.copy(notes = it) } }
        }
        if (own) Delete(model, edit)
    }
}

/** *Termin löschen* asks once more in its place; a series asks which. */
@Composable
private fun Delete(model: DayletModel, edit: EventEdit) {
    val p = dl
    var sure by remember { mutableStateOf(false) }
    Row(Modifier.fillMaxWidth().heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
        if (!sure) {
            Flat("Termin löschen", p.ink2, start = true) { sure = true }
        } else {
            Text("Löschen?", fontSize = 15.sp, color = p.ink, modifier = Modifier.weight(1f))
            Flat("Nein", p.ink2) { sure = false }
            if (edit.event.series) {
                Flat("Ganze Serie", p.accentInk) { model.deleteEvent(edit, whole = true) }
                if (edit.event.singleFree) Flat("Nur diesen", p.accentInk) { model.deleteEvent(edit, whole = false) }
            } else {
                Flat("Ja, löschen", p.accentInk) { model.deleteEvent(edit, whole = false) }
            }
        }
    }
}

/** *Mehr* on the left; on the right *Sichern*, once there is something to save. */
@Composable
private fun Actions(model: DayletModel, edit: EventEdit) {
    val p = dl
    val ready = edit.changed && edit.new.title.isNotBlank()
    Row(Modifier.fillMaxWidth().padding(top = 8.dp).heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
        // of a calendar that cannot be changed there is only a note to see
        if (edit.event.writable || edit.event.content.notes.isNotBlank()) {
            Flat(if (edit.more) "Weniger" else "Mehr", p.ink2, start = true) { edit.more = !edit.more }
        }
        Spacer(Modifier.weight(1f))
        if (!ready) return@Row
        if (edit.event.series) {
            val whole = EventStore.wholeSeriesPossible(edit.event, edit.new)
            val save = { model.saveEvent(edit, whole = true) }
            if (edit.event.singleFree) {
                if (whole) Flat("Ganze Serie", p.accentInk, onClick = save)
                Spacer(Modifier.width(4.dp))
                Fill("Nur diesen sichern", { model.saveEvent(edit, whole = false) })
            } else if (whole) {
                Fill("Ganze Serie sichern", save)
            }
        } else {
            Fill("Sichern", { model.saveEvent(edit, whole = false) })
        }
    }
}

// ---- pieces -------------------------------------------------------------------------------------

/** A label in its column and what belongs to it, in line with the other rows. */
@Composable
private fun Field(label: String, content: @Composable () -> Unit) {
    Row(Modifier.fillMaxWidth().heightIn(min = 44.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(label, fontSize = 15.sp, color = dl.ink3, modifier = Modifier.width(64.dp).padding(vertical = 10.dp).align(Alignment.Top))
        Box(Modifier.weight(1f).padding(vertical = 10.dp)) { content() }
    }
}

/** Text that is edited where it stands. */
@Composable
private fun Line(text: String, hint: String, enabled: Boolean, style: TextStyle? = null, onChange: (String) -> Unit) {
    val p = dl
    val s = style ?: TextStyle(fontSize = 15.sp, lineHeight = 21.sp, color = p.ink)
    BasicTextField(
        text,
        onChange,
        readOnly = !enabled,
        textStyle = s,
        cursorBrush = SolidColor(p.accent),
        keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences, imeAction = ImeAction.Default),
        modifier = Modifier.fillMaxWidth().semantics { contentDescription = hint },
        decorationBox = { inner ->
            Box {
                if (text.isEmpty()) Text(hint, style = s.copy(color = p.ink3))
                inner()
            }
        },
    )
}

/** Day or time: large, opens its picker. */
@Composable
private fun Value(text: String, label: String, enabled: Boolean, modifier: Modifier = Modifier, center: Boolean = false, onClick: () -> Unit) {
    Box(
        modifier
            .heightIn(min = 44.dp)
            .clip(RoundedCornerShape(10.dp))
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = "$label: $text" }
            .padding(start = if (center) 8.dp else 0.dp, end = 8.dp),
        contentAlignment = if (center) Alignment.Center else Alignment.CenterStart,
    ) { Text(text, fontSize = 18.sp, fontWeight = FontWeight.Medium, color = dl.ink) }
}

@Composable
private fun Step(sign: String, label: String, onClick: () -> Unit) {
    Box(
        Modifier
            .size(44.dp)
            .clip(CircleShape)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) { Text(sign, fontSize = 22.sp, color = dl.accentInk) }
}

@Composable
private fun Flat(text: String, color: Color, start: Boolean = false, onClick: () -> Unit) {
    Box(
        Modifier
            .heightIn(min = 44.dp)
            .clip(RoundedCornerShape(10.dp))
            .clickable(role = Role.Button, onClick = onClick)
            .padding(start = if (start) 0.dp else 10.dp, end = 10.dp),
        contentAlignment = Alignment.Center,
    ) { Text(text, fontSize = 15.sp, color = color) }
}

/** The system's pickers in Daylet's accent. */
private class Pickers(val day: (String, String?, (String) -> Unit) -> Unit, val time: (String, (String) -> Unit) -> Unit) {
    fun day(now: String, from: String? = null, onPick: (String) -> Unit) = day.invoke(now, from, onPick)
}

@Composable
private fun rememberPickers(): Pickers {
    val context = LocalContext.current
    return remember(context) {
        Pickers(
            day = { now, from, onPick ->
                val d = LocalDate.parse(now)
                DatePickerDialog(
                    context, R.style.TimeDialog,
                    { _, y, m, day -> onPick(LocalDate.of(y, m + 1, day).toString()) },
                    d.year, d.monthValue - 1, d.dayOfMonth,
                ).apply {
                    datePicker.firstDayOfWeek = JavaCalendar.MONDAY
                    from?.let {
                        val f = LocalDate.parse(it)
                        datePicker.minDate = JavaCalendar.getInstance().apply { clear(); set(f.year, f.monthValue - 1, f.dayOfMonth) }.timeInMillis
                    }
                }.show()
            },
            time = { now, onPick ->
                val (h, m) = now.split(":").map { it.toInt() }
                TimePickerDialog(
                    context, R.style.TimeDialog,
                    { _, hour, minute -> onPick("%02d:%02d".format(Locale.ROOT, hour, minute)) }, h, m, true,
                ).show()
            },
        )
    }
}
