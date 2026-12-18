package eu.spex.daylet

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import android.app.Application
import android.util.Log
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import eu.spex.daylet.core.changeDraft
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import java.time.LocalDate

// What the core hands over for one day: the JSON of `crates/daylet-view` (DayDto), the same the
// desktop's webview reads (`desktop/src/lib/types.ts`). Dates are YYYY-MM-DD, times HH:MM, sun
// times minutes since midnight.

@Serializable
data class Slot(val start: String, val end: String)

@Serializable
enum class Lead {
    @SerialName("sameDay") SameDay,
    @SerialName("dayBefore") DayBefore,
    @SerialName("threeDays") ThreeDays,
    @SerialName("oneWeek") OneWeek,
}

@Serializable
sealed interface Hint {
    @Serializable @SerialName("none") data object None : Hint
    @Serializable @SerialName("intended") data class Intended(val date: String) : Hint
    @Serializable @SerialName("dueOnDay") data object DueOnDay : Hint
    @Serializable @SerialName("possible") data object Possible : Hint
    @Serializable @SerialName("lead") data class ByLead(val lead: Lead) : Hint
}

@Serializable
sealed interface Phrase {
    @Serializable @SerialName("wholeDay") data object WholeDay : Phrase
    @Serializable @SerialName("mostlyFree") data object MostlyFree : Phrase
    @Serializable @SerialName("freeFrom") data class FreeFrom(val from: String, val part: String) : Phrase
    @Serializable @SerialName("freeUntil") data class FreeUntil(val until: String, val part: String) : Phrase
    @Serializable @SerialName("freeBetween")
    data class FreeBetween(val from: String, val until: String, val part: String) : Phrase
    @Serializable @SerialName("busy") data object Busy : Phrase
    @Serializable @SerialName("dayOver") data object DayOver : Phrase
}

@Serializable
data class Sun(
    val frameStart: Int,
    val frameEnd: Int,
    val busy: List<List<Int>>,
    val freePercent: Int,
    val phrase: Phrase,
)

@Serializable
data class WeekDay(
    val date: String,
    val sun: Sun,
    val open: Int,
    val agenda: List<String>,
    /** The day in the week list: appointments, free stretches, today the line for now. */
    val entries: List<SheetEntry> = emptyList(),
)

@Serializable
sealed interface SheetEntry {
    @Serializable @SerialName("event")
    data class Event(
        val uid: String,
        val title: String,
        val slot: Slot? = null,
        /** `#rrggbb` of its calendar, if known. */
        val color: String? = null,
        val birthday: Boolean = false,
        val open: Int = 0,
        val past: Boolean = false,
    ) : SheetEntry

    @Serializable @SerialName("free") data class Free(val from: String, val until: String) : SheetEntry
    @Serializable @SerialName("now") data class Now(val time: String) : SheetEntry
}

@Serializable
data class AgendaEntry(val uid: String = "", val calendar: String? = null, val title: String, val slot: Slot? = null, val past: Boolean)

@Serializable
data class DueEntry(
    val id: String,
    val title: String,
    val done: Boolean,
    val event: String,
    val eventDate: String,
    val intended: Boolean,
)

@Serializable
data class AheadPrep(val id: String, val title: String, val done: Boolean, val hint: Hint)

@Serializable
data class AheadGroup(
    val uid: String,
    /** Ask in passing whether to remember this event as a type. */
    val learn: Boolean,
    val title: String,
    val date: String,
    val slot: Slot? = null,
    val open: Int,
    val preparations: List<AheadPrep>,
)

@Serializable
sealed interface Reason {
    @Serializable @SerialName("contacts") data object Contacts : Reason
    @Serializable @SerialName("calendar") data class Calendar(val calendar: String) : Reason
    @Serializable @SerialName("keyword") data class Keyword(val word: String) : Reason
}

@Serializable
data class TypePrep(val title: String, val lead: Lead)

@Serializable
data class Suggestion(
    val uid: String,
    val date: String,
    val title: String,
    val typeName: String,
    val reason: Reason,
    val preparations: List<TypePrep>,
)

@Serializable
data class Day(
    /** Where the events come from: `example` or `phone`. */
    val source: String = "example",
    val date: String,
    val today: String,
    val weekNumber: Int,
    val week: List<WeekDay>,
    val agenda: List<AgendaEntry>,
    val due: List<DueEntry>,
    val ahead: List<AheadGroup>,
    val open: Int,
    val sun: Sun,
    val suggestion: Suggestion? = null,
)

@Serializable
data class EventType(val id: String, val name: String, val cues: List<String>, val preparations: List<TypePrep>)

@Serializable
data class Types(val own: List<EventType>, val catalog: List<EventType>)

/** A calendar of the phone and whether it counts (*Kalender, die zählen*). */
@Serializable
data class PhoneCalendar(
    val address: String,
    val name: String,
    val account: String = "",
    val color: Long? = null,
    val chosen: Boolean,
)

@Serializable
data class Calendars(val source: String, val calendars: List<PhoneCalendar>)

/** When all-day events or birthdays are announced: `eve`, `day` or `never`, at `HH:MM`. */
@Serializable
data class DayRule(val on: String, val at: String)

/** *Einstellungen → Benachrichtigungen*; [timed] in minutes before, `null` for none. */
@Serializable
data class NotifySettings(val enabled: Boolean, val timed: Int?, val allDay: DayRule, val birthday: DayRule)

internal val json = Json {
    classDiscriminator = "kind"
    ignoreUnknownKeys = true
}

/** The views of the app; the menu leads to the last three. */
enum class Page { Day, Week, Search, Connections, Settings, Types }

/** A short notice at the bottom, with an undo where there is one. */
data class Notice(val text: String, val undo: (() -> Unit)? = null)

/**
 * The app's state over the core: the viewed day, the page, the notice. Every change goes to the
 * core and the day is read anew, so the phone shows exactly what the desktop would.
 */
class DayletModel(app: Application) : AndroidViewModel(app) {
    private val daylet = app as DayletApp
    private val core = daylet.core

    var day by mutableStateOf<Day?>(null)
        private set
    var types by mutableStateOf<Types?>(null)
        private set
    var page by mutableStateOf(Page.Day)
    var notice by mutableStateOf<Notice?>(null)
    var error by mutableStateOf<String?>(null)
        private set

    private var viewed: String? = null

    /** Whether the events come from the phone (not the example in memory). */
    val usesPhone get() = daylet.usesPhone

    /** Whether Daylet may read calendars and contacts; `null` until asked. */
    var access by mutableStateOf<Boolean?>(null)
        private set
    var calendars by mutableStateOf<Calendars?>(null)
        private set
    var notify by mutableStateOf<NotifySettings?>(null)
        private set

    /** Whether Android lets Daylet send messages. */
    var mayNotify by mutableStateOf(false)
        private set

    /** The event a reminder led to: shown and marked for a moment on its day. */
    var focus by mutableStateOf<String?>(null)

    init {
        load()
        daylet.openError?.let { error = it }
    }

    /**
     * Read the phone's calendars and contacts anew (at start, when the app comes back, after the
     * permission was granted). Reading happens off the main thread.
     */
    fun refreshPhone() {
        if (!usesPhone) return
        access = hasPhoneAccess(daylet)
        loadNotify()
        viewModelScope.launch {
            try {
                daylet.readPhone()
                attempt {
                    load()
                    loadCalendars()
                }
                daylet.remind()
            } catch (e: Exception) {
                error = e.message ?: e.toString()
            }
        }
    }

    fun loadCalendars() = attempt { calendars = json.decodeFromString<Calendars>(core.calendars()) }

    fun choose(address: String, chosen: Boolean) = attempt {
        core.chooseCalendar(address, chosen)
        loadCalendars()
        load()
        daylet.remind()
    }

    fun loadNotify() = attempt {
        mayNotify = mayNotify(daylet)
        notify = json.decodeFromString<NotifySettings>(core.notifySettings())
    }

    /** Reminders on this phone on or off. */
    fun notifyHere(on: Boolean) = attempt {
        core.notifyOnDevice(on)
        loadNotify()
        daylet.remind()
    }

    fun changeNotify(new: NotifySettings) = attempt {
        core.setNotifySettings(json.encodeToString(new))
        loadNotify()
        daylet.remind()
    }

    /** The event on the sheet, if one is being edited. */
    var editing by mutableStateOf<EventEdit?>(null)
        private set

    /** Being written to the calendar: nothing is sent twice. */
    private var writing = false

    /** Open an event of the viewed day, as the calendar has it now. */
    fun edit(a: AgendaEntry) {
        val calendar = a.calendar ?: return
        val date = day?.date ?: return
        calendar({ EventStore.find(daylet, calendar, a.uid, date, a.slot?.start) }) { found ->
            if (found != null) editing = EventEdit(found) else notice = Notice("Der Termin ist nicht mehr da.")
        }
    }

    /** One change of day or time; what follows from it, the core works out. */
    fun change(kind: String, field: Pair<String, Any>) = attempt {
        val e = editing ?: return@attempt
        val value = when (val v = field.second) {
            is Boolean -> JsonPrimitive(v)
            is Number -> JsonPrimitive(v)
            else -> JsonPrimitive(v.toString())
        }
        val change = JsonObject(mapOf("kind" to JsonPrimitive(kind), field.first to value)).toString()
        val time = json.decodeFromString<EventTime>(changeDraft(json.encodeToString(e.new.time), change))
        // a reminder chosen for a time means something else for a whole day
        val reminders = if (time.allDay == e.new.time.allDay) e.new.reminders
        else if (time.allDay == e.event.content.time.allDay) e.event.content.reminders else emptyList()
        e.new = e.new.copy(time = time, reminders = reminders)
    }

    /** The sheet was pushed away: unsaved changes can be brought back. */
    fun closeEdit() {
        val e = editing ?: return
        editing = null
        if (e.changed) notice = Notice("Änderungen nicht gesichert.") { editing = e }
    }

    fun saveEvent(e: EventEdit, whole: Boolean) {
        val (old, new) = e.event.key to e.event.keyOf(e.new)
        calendar({ EventStore.save(daylet, e.event, e.new, whole) }) { undo ->
            editing = null
            moved(old, new, whole)
            val text = if (old.second != new.second) "Verschoben auf ${Words.shortDate(new.second)}" else "Gesichert"
            notice = Notice(text) {
                calendar({ EventStore.restore(daylet, undo) }) { moved(new, old, whole) }
            }
        }
    }

    fun deleteEvent(e: EventEdit, whole: Boolean) {
        calendar({ EventStore.delete(daylet, e.event, whole) }) {
            editing = null
            notice = Notice(if (whole) "Serie gelöscht" else "Termin gelöscht")
            refreshPhone()
        }
    }

    /** Daylet changed an event: its preparations go along, and the day it is on now comes into view. */
    private suspend fun moved(from: Pair<String, String>, to: Pair<String, String>, whole: Boolean) {
        if (!whole) core.moveEvent(from.first, from.second, to.first, to.second)
        daylet.readPhone()
        open(to.second, to.first)
        daylet.remind()
    }

    /** Work on the phone's calendar off the main thread; what goes wrong is said, the sheet stays. */
    private fun <T> calendar(work: () -> T, then: suspend (T) -> Unit) {
        if (writing) return
        writing = true
        editing?.problem = null
        viewModelScope.launch {
            try {
                then(withContext(Dispatchers.IO) { work() })
            } catch (e: SecurityException) {
                Log.w("DayletEvents", e)
                refused("Daylet darf den Kalender nicht ändern.")
            } catch (e: IllegalStateException) {
                refused(e.message ?: e.toString())
            } catch (e: Exception) {
                Log.w("DayletEvents", e)
                refused("Der Kalender hat die Änderung nicht angenommen.")
            } finally {
                writing = false
            }
        }
    }

    /** Said on the sheet while it is open, it would cover a notice. */
    private fun refused(text: String) {
        val e = editing
        if (e != null) e.problem = text else notice = Notice(text)
    }

    /** A reminder was tapped: its day, with the event in view. */
    fun open(date: String, uid: String?) {
        page = Page.Day
        load(date.takeIf { it != LocalDate.now().toString() })
        focus = uid
    }

    private fun attempt(block: () -> Unit) {
        try {
            block()
            error = null
        } catch (e: Exception) {
            error = e.message ?: e.toString()
        }
    }

    /** Read the viewed day anew (`date` changes it; `null` keeps it). */
    fun load(date: String? = viewed) = attempt {
        viewed = date
        day = json.decodeFromString<Day>(core.day(date))
    }

    fun select(date: String) {
        load(date)
        if (page == Page.Week) page = Page.Day
    }

    fun today() = load(null)

    fun step(days: Long) {
        val d = day ?: return
        load(Dates.shift(d.date, days))
    }

    fun toggle(id: String) = attempt {
        core.togglePreparation(id)
        load()
        daylet.remind()
    }

    /** ↑ to the viewed day, or ↓ back to *Voraus* (`date` null). */
    fun intend(id: String, date: String?) = attempt {
        core.intendPreparation(id, date)
        load()
    }

    fun accept(s: Suggestion, chosen: List<Int>) = attempt {
        core.acceptSuggestion(s.uid, s.date, chosen.map { it.toUInt() })
        load()
        daylet.remind()
        notice = Notice("Übernommen.")
    }

    fun dismiss(s: Suggestion) = attempt {
        core.dismissSuggestion(s.uid, s.date, true)
        load()
        notice = Notice("Vorschlag ausgeblendet") {
            attempt {
                core.dismissSuggestion(s.uid, s.date, false)
                load()
            }
        }
    }

    fun add(group: AheadGroup, title: String) = attempt {
        core.addPreparation(group.uid, group.date, title)
        load()
        daylet.remind()
    }

    fun learn(group: AheadGroup) = attempt {
        core.learnType(group.uid, group.date)
        load()
        notice = Notice("Als Typ „${group.title}“ gemerkt.")
    }

    fun loadTypes() = attempt { types = json.decodeFromString<Types>(core.types()) }

    private fun edit(kind: String, id: String, vararg more: Pair<String, Any>) = attempt {
        val fields = mutableMapOf("kind" to JsonPrimitive(kind), "id" to JsonPrimitive(id))
        for ((k, v) in more) fields[k] = if (v is Number) JsonPrimitive(v) else JsonPrimitive(v.toString())
        core.editType(JsonObject(fields).toString())
        loadTypes()
        load()
    }

    fun cycleLead(type: String, index: Int) = edit("cycleLead", type, "index" to index)
    fun removePrep(type: String, index: Int) = edit("remove", type, "index" to index)
    fun addPrep(type: String, title: String) = edit("add", type, "title" to title)
    fun copyType(type: String) = edit("copy", type)
}
