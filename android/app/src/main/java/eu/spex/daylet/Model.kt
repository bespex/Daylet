package eu.spex.daylet

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import eu.spex.daylet.core.Daylet
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import java.io.File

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
data class AgendaEntry(val title: String, val slot: Slot? = null, val past: Boolean)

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

private val json = Json {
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
    /** Why the stored data could not be opened; the app then runs on the example in memory. */
    private var openError: String? = null

    /** Daylet's own data live in the app's files. */
    private val core = try {
        Daylet.open(File(app.filesDir, "data").absolutePath)
    } catch (e: Exception) {
        openError = e.message ?: e.toString()
        Daylet.example()
    }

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
    val usesPhone get() = openError == null

    /** Whether Daylet may read calendars and contacts; `null` until asked. */
    var access by mutableStateOf<Boolean?>(null)
        private set
    var calendars by mutableStateOf<Calendars?>(null)
        private set

    init {
        load()
        openError?.let { error = it }
    }

    /**
     * Read the phone's calendars and contacts anew (at start, when the app comes back, after the
     * permission was granted). Reading happens off the main thread.
     */
    fun refreshPhone() {
        if (!usesPhone) return
        val app = getApplication<Application>()
        access = hasPhoneAccess(app)
        viewModelScope.launch {
            try {
                val phone = withContext(Dispatchers.IO) { readPhone(app) }
                attempt {
                    core.setPhone(phone)
                    load()
                    loadCalendars()
                }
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
    }

    /** ↑ to the viewed day, or ↓ back to *Voraus* (`date` null). */
    fun intend(id: String, date: String?) = attempt {
        core.intendPreparation(id, date)
        load()
    }

    fun accept(s: Suggestion, chosen: List<Int>) = attempt {
        core.acceptSuggestion(s.uid, s.date, chosen.map { it.toUInt() })
        load()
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
