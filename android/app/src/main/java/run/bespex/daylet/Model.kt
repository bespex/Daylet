package run.bespex.daylet

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import android.app.Application
import android.util.Log
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import run.bespex.daylet.core.DayletException
import run.bespex.daylet.core.changeDraft
import run.bespex.daylet.core.suggestNames
import run.bespex.daylet.core.suggestPlaces
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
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
    @SerialName("oneWeek") OneWeek;

    /** Its name in the core. */
    val wire get() = name.replaceFirstChar { it.lowercase() }
}

@Serializable
sealed interface Hint {
    @Serializable @SerialName("none") data object None : Hint
    @Serializable @SerialName("intended") data class Intended(val date: String) : Hint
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
    /** A day off; the bracket under such days begins and ends here. */
    val free: Boolean = false,
    val freeBegins: Boolean = false,
    val freeEnds: Boolean = false,
    /** The day in the week list: appointments, free stretches, today the line for now. */
    val entries: List<SheetEntry> = emptyList(),
)

/** A part of the day with its free stretches, as the core counts them. */
@Serializable
data class PhaseFree(val kind: String, val calm: Boolean, val gaps: List<Gap>)

/** Minutes since midnight; [before] is the index in the agenda, `null` after the last appointment. */
@Serializable
data class Gap(val before: Int? = null, val from: Int, val until: Int)

/** A free stretch on *Frei*, in minutes since midnight. */
@Serializable
data class FreeTime(
    val date: String,
    val from: Int,
    val until: Int,
    val allDay: Boolean,
    /** The day's all-day entries, which take no time. */
    val wholeDay: List<String> = emptyList(),
    val after: Beside? = null,
    val before: Beside? = null,
    /** The round that offers a time in it to others. */
    val offered: String? = null,
)

/** An appointment beside a free stretch and the minute it ends or begins. */
@Serializable
data class Beside(val title: String, val at: Int)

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
        /** Its calendar rests because the user is free. */
        val paused: Boolean = false,
    ) : SheetEntry

    @Serializable @SerialName("free") data class Free(val from: String, val until: String) : SheetEntry
    @Serializable @SerialName("now") data class Now(val time: String) : SheetEntry
}

@Serializable
data class AgendaEntry(
    val uid: String = "",
    /** The day it begins and its times there: they name the occurrence. */
    val date: String,
    val own: Slot? = null,
    val calendar: String? = null,
    val title: String,
    /** The part of it on this day. */
    val slot: Slot? = null,
    val place: String = "",
    val later: Later? = null,
    val past: Boolean,
    /** Its calendar rests because the user is free. */
    val paused: Boolean = false,
    /** `morning`, `afternoon` or `evening`: where it stands in the zoomed-in day. */
    val phase: String = "morning",
    val chip: Chip? = null,
)

/** An entry the user can place: are they free, are they away (`SpanDto`)? [until] is its last day. */
@Serializable
data class AbsenceSpan(
    val uid: String,
    val date: String,
    val until: String,
    val title: String,
    val answered: Boolean,
    val free: Boolean,
    val away: Boolean,
)

/** When an event ends that runs into a later day. */
@Serializable
data class Later(val date: String, val time: String)

@Serializable
data class DueEntry(
    val id: String,
    /** UID of its event. */
    val uid: String = "",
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
    val calendar: String? = null,
    /** Ask in passing whether to remember this event as a type. */
    val learn: Boolean,
    /** The user is away then. */
    val away: Boolean = false,
    /** A question also brings an event here that has no preparations. */
    val chip: Chip? = null,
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

/** Another event in the time of one. */
@Serializable
data class During(val uid: String, val date: String, val title: String, val calendar: String? = null, val slot: Slot? = null)

/** The chip on an event (`ChipDto`): [open] it asks, settled it offers. */
@Serializable
data class Chip(
    val uid: String,
    val date: String,
    val title: String,
    val calendar: String? = null,
    val slot: Slot? = null,
    val open: Boolean,
    /** The type it was recognised as; `null` if only free and away are asked. */
    val typeName: String? = null,
    val reason: Reason? = null,
    /** Free and away, if they belong to it. */
    val span: AbsenceSpan? = null,
    /** The type's preparations to choose from, while it asks. */
    val preparations: List<TypePrep> = emptyList(),
    /** `during`, `resting`, `route`, `celebrate`, `follow`. */
    val actions: List<String> = emptyList(),
    /** What else is on in its time, for `during`. */
    val during: List<During> = emptyList(),
    val place: String = "",
    /** The days offered for `follow`. */
    val later: List<FollowDay> = emptyList(),
)

/** A day for a follow-up: [step] is `fourWeeks`, `threeMonths`, `sixMonths` or `oneYear`. */
@Serializable
data class FollowDay(val step: String, val date: String)

/** Whom one can call or write to about an event (`ReachDto`). */
@Serializable
data class People(val calls: List<Reach> = emptyList(), val mails: List<Reach> = emptyList())

/** A number or a mail address, and whose it is. */
@Serializable
data class Reach(val name: String, val to: String)

/** What the search found (`FoundDto`). */
@Serializable
data class SearchFound(
    /** Going on or still to come, the next one first. */
    val coming: List<Hit> = emptyList(),
    /** Over, the last one first. */
    val past: List<Hit> = emptyList(),
    val types: List<TypeHit> = emptyList(),
    /** Not all hits are listed. */
    val more: Boolean = false,
    /** The days that were searched. */
    val from: String? = null,
    val to: String? = null,
)

@Serializable
data class Hit(
    val uid: String,
    val date: String,
    /** The day to open: today for one that is going on. */
    val show: String,
    val title: String,
    val slot: Slot? = null,
    /** The last day, if it runs over several. */
    val until: String? = null,
    val place: String = "",
    /** The preparation that was found. */
    val preparation: String? = null,
    /** A series: when it was on last. */
    val last: String? = null,
)

@Serializable
data class TypeHit(val id: String, val name: String, val preparations: List<String> = emptyList())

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
    /** Preparations whose event is no longer on its day; asked before all else. */
    val lost: Lost? = null,
    val phases: List<PhaseFree> = emptyList(),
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
    /** It rests while the user is free. */
    val paused: Boolean = false,
)

@Serializable
data class Calendars(val source: String, val calendars: List<PhoneCalendar>, val birthdays: Int = 0, val showBirthdays: Boolean = true)

/** When all-day events or birthdays are announced: `eve`, `day` or `never`, at `HH:MM`. */
@Serializable
data class DayRule(val on: String, val at: String)

/** *Einstellungen → Benachrichtigungen*; [timed] in minutes before, `null` for none. */
@Serializable
data class NotifySettings(val enabled: Boolean, val timed: Int?, val allDay: DayRule, val birthday: DayRule, val open: Daily)

/** A message once a day, at `HH:MM`. */
@Serializable
data class Daily(val on: Boolean, val at: String)

/** A day to choose and how much of it is free. */
@Serializable
data class DayChoice(val date: String, val freePercent: Int)

/** The day an event is being placed on (`RoomDto`); minutes since midnight. */
@Serializable
data class Room(val start: Int, val end: Int, val taken: List<List<Int>>, val clashes: List<String>, val week: List<DayChoice>)

/** What an event with such a title usually needs. */
@Serializable
data class Offer(val name: String, val preparations: List<TypePrep>)

/** A contact's name, and the typed text with it in place. */
@Serializable
data class NameOffer(val name: String, val text: String)

/** Where an event could be: [contact]'s address, or where one of this title was before. */
@Serializable
data class PlaceOffer(val place: String, val contact: String? = null)

/** Best first; unless [sure], the user has to choose. */
@Serializable
data class PlaceOffers(val offers: List<PlaceOffer>, val sure: Boolean)

@Serializable
data class EventPrep(val id: String, val title: String, val done: Boolean, val lead: Lead)

/** A preparation on its sheet (`PreparationDto`). */
@Serializable
data class Preparation(
    val id: String,
    val title: String,
    val done: Boolean,
    val lead: Lead,
    val uid: String,
    val date: String,
    val event: String,
    val calendar: String? = null,
    val slot: Slot? = null,
    /** Open, and not under *Heute* anyway. */
    val mayIntend: Boolean,
    /** Resolved for a day: it can go back to *Voraus*. */
    val mayLayBack: Boolean,
)

/** Preparations whose event left [date]; the nearest day it is on now is [to] (`LostDto`). */
@Serializable
data class Lost(val uid: String, val date: String, val title: String, val preparations: List<String>, val to: String)

internal val json = Json {
    classDiscriminator = "kind"
    ignoreUnknownKeys = true
}

/** The views of the app. Back leads to [parent]; the parts of the settings belong to their overview. */
enum class Page(private val above: Page? = null) {
    Day, Week, Free, Search, Types, Settings, Connections(Settings), Notify(Settings), Display(Settings);

    val parent: Page get() = above ?: Day
}

/** The three semantic zoom levels of the main view, ordered T · W · M (closest to widest). */
enum class Zoom { Day, Week, Month }

/** The time of day *Frei* looks at; [kind] as in the core. */
enum class FreeWindow(val label: String, val kind: String) {
    Morning("Morgen", "morning"),
    Afternoon("Nachmittag", "afternoon"),
    Evening("Abend", "evening"),
    WholeDay("Ganzer Tag", "wholeDay"),
}

/** The lengths *Frei* can look for, in minutes. */
val FREE_LENGTHS = listOf(30, 60, 90, 120, 180, 240)

/** The three time-of-day phases in the zoomed-in day view. */
enum class DayPhase(
    val label: String,
    val mood: String,
    val rangeLabel: String,
    val fromMin: Int,
    val toMin: Int,
) {
    Morning("Morgens", "Morgensonne", "06–12", 6 * 60, 12 * 60),
    Afternoon("Nachmittags", "Abendsonne", "12–18", 12 * 60, 18 * 60),
    Evening("Abends", "Nacht & Mond", "18–24", 18 * 60, 24 * 60);

    companion object {
        /** The night before six counts to the morning, as in the core. */
        fun forMinute(minute: Int): DayPhase = when {
            minute < 12 * 60 -> Morning
            minute < 18 * 60 -> Afternoon
            else -> Evening
        }
    }
}

/** A short notice at the bottom, with an undo where there is one. */
data class Notice(
    val text: String,
    /** Runs when it has gone, by itself or for another one. */
    val gone: (() -> Unit)? = null,
    val undo: (() -> Unit)? = null,
)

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

    /** Current zoom level on the main view: Week is the default standard level. */
    var zoom by mutableStateOf(Zoom.Week)

    // What *Frei* looks for: the time of day, how long, only at weekends, from when on (`null`: now).
    var freeWindow by mutableStateOf(FreeWindow.Evening)
    var freeMinutes by mutableIntStateOf(120)
    var freeWeekend by mutableStateOf(false)
    var freeFrom by mutableStateOf<LocalDate?>(null)

    // *Andere fragen*: the open rounds, the one being put together, the one looked at, the one decided.
    var rounds by mutableStateOf<List<Round>>(emptyList())
        private set
    var invite by mutableStateOf<Invite?>(null)
    var viewing by mutableStateOf<String?>(null)
    var told by mutableStateOf<Told?>(null)

    /** Active time-of-day phase when zoomed into [Zoom.Day]. */
    var phase by mutableStateOf(
        DayPhase.forMinute(java.time.LocalTime.now().let { it.hour * 60 + it.minute }),
    )

    /** First day (YYYY-MM-01) of the month currently shown in [Zoom.Month]. */
    var shownMonth by mutableStateOf(LocalDate.now().withDayOfMonth(1).toString())
    private var shownNotice by mutableStateOf<Notice?>(null)
    var notice: Notice?
        get() = shownNotice
        set(new) {
            val old = shownNotice
            shownNotice = new
            if (old !== new) old?.gone?.invoke()
        }

    /** Grows with every [load]: what the core worked out before is out of date. */
    var version by mutableIntStateOf(0)
        private set

    /** The month over the day, opened from the date in the head. */
    var choosingDay by mutableStateOf(false)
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
        viewModelScope.launch { daylet.changedOutside.drop(1).collect { load(); loadCalendars() } }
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
                daylet.sync.opened()
            } catch (e: Exception) {
                error = e.message ?: e.toString()
            }
        }
    }

    fun loadCalendars() = attempt { calendars = json.decodeFromString<Calendars>(core.calendars()) }

    /** Show the birthdays of the contacts or not. */
    fun chooseBirthdays(shown: Boolean) = attempt {
        core.chooseBirthdays(shown)
        loadCalendars()
        load()
        daylet.remind()
    }

    fun choose(address: String, chosen: Boolean) = attempt {
        try {
            core.chooseCalendar(address, chosen)
        } catch (e: DayletException) {
            val shared = e.message.orEmpty().contains("shared")
            error("Mindestens ein Kalender${if (shared) ", den auch der Desktop kennt," else ""} muss zählen.")
        }
        loadCalendars()
        load()
        daylet.remind()
    }

    /** Let a calendar rest while the user is free, or not. */
    fun pause(address: String, paused: Boolean) = attempt {
        core.pauseCalendar(address, paused)
        loadCalendars()
        load()
        daylet.remind()
    }

    /** What was said about the event on the sheet; `null` if it is no whole day or longer. */
    fun absence(e: EventEdit): AbsenceSpan? =
        e.key?.let { (uid, date) -> quietly { json.decodeFromString<AbsenceSpan?>(core.absence(uid, date)) } }

    /** Free, away? Kept for this one entry; [quiet] on its own sheet, else with a way back. */
    fun answer(s: AbsenceSpan, free: Boolean, away: Boolean, quiet: Boolean = false) = attempt {
        core.answerAbsence(s.uid, s.date, free, away, s.until)
        load()
        daylet.remind()
        if (quiet) return@attempt
        notice = Notice("${s.title}: ${Words.absence(free, away)}.") {
            attempt {
                if (s.answered) core.answerAbsence(s.uid, s.date, s.free, s.away, s.until) else core.forgetAbsence(s.uid, s.date)
                load()
                daylet.remind()
            }
        }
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

    /** The event on the sheet, if there is one. */
    var editing by mutableStateOf<EventEdit?>(null)
        private set

    /** The preparation on its sheet, over that of an event if one is open. */
    var prep by mutableStateOf<Preparation?>(null)

    /** The chip on its sheet. */
    var chip by mutableStateOf<Chip?>(null)

    private fun preparation(id: String): Preparation? = json.decodeFromString<Preparation?>(core.preparation(id))

    fun openPrep(id: String) = attempt { prep = preparation(id) }

    fun leadPrep(id: String, lead: Lead) = attempt {
        core.changePreparation(id, null, lead.wire)
        load()
        daylet.remind()
    }

    fun renamePrep(id: String, title: String) = attempt {
        core.changePreparation(id, title, null)
        load()
        daylet.remind()
    }

    fun removePreparation(p: Preparation) = attempt {
        prep = null
        core.removePreparation(p.id)
        removed("„${p.title}“ entfernt.")
    }

    /** Preparations whose event left its day: to another one, or away (`null`). */
    fun settle(l: Lost, to: String?) = attempt {
        core.settleLost(l.uid, l.date, to)
        if (to == null) return@attempt removed("Vorbereitungen entfernt.")
        load()
        daylet.remind()
        notice = Notice("Mitgenommen zu ${Words.dayAndMonth(to, LocalDate.now().toString())}.")
    }

    private fun removed(text: String) {
        load()
        daylet.remind()
        notice = Notice(text) {
            attempt {
                core.restorePreparations()
                load()
                daylet.remind()
            }
        }
    }

    /** Being written to the calendar: nothing is sent twice. */
    private var writing = false

    /** Open an event of [date]. A birthday from the contacts has no [calendar]: there is only its sheet. */
    fun openEvent(calendar: String?, uid: String, date: String, slot: Slot?, title: String) {
        val key = uid to date
        if (!usesPhone) return
        if (calendar == null) {
            val time = EventTime(date, date, "09:00", "10:00", true)
            editing = EventEdit(null, key, EventContent(title, time, "", "", emptyList()), Step.View)
            return
        }
        calendar({ EventStore.find(daylet, calendar, uid, date, slot?.start) }) { found ->
            if (found == null) {
                notice = Notice("Der Termin ist nicht mehr da.")
                return@calendar
            }
            editing = EventEdit(found, key, found.content, Step.View)
            if (found.content.place.isBlank()) loadPlaces()
        }
    }

    /** *+*: a new event on the viewed day, laid on the next free hour. */
    fun newEvent() = attempt {
        if (page != Page.Day && page != Page.Week) page = Page.Day
        val date = day?.date ?: return@attempt
        val time = json.decodeFromString<EventTime>(core.newEvent(date))
        editing = EventEdit(null, null, EventContent("", time, "", "", emptyList()), Step.New)
        loadPlaces()
    }

    /**
     * Where [freeMinutes] fit on the [days] days from [start] on. The phone is read as far first;
     * `null` while that is not possible, for a day nobody looked at must not count as free.
     */
    suspend fun freeTimes(start: LocalDate, days: Int): List<FreeTime>? {
        if (usesPhone && access != true) return null
        val (window, minutes) = freeWindow to freeMinutes
        return try {
            if (usesPhone) daylet.readAsFarAs(start.plusDays(days.toLong()))
            withContext(Dispatchers.IO) {
                json.decodeFromString<List<FreeTime>>(core.freeTimes(start.toString(), days.toUInt(), window.kind, minutes.toUInt()))
            }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            error = e.message ?: e.toString()
            null
        }
    }

    /** The sheet of a new event at the beginning of a free time, as long as was looked for. */
    fun newEventIn(t: FreeTime) = attempt {
        if (!usesPhone) {
            notice = Notice("Daylet zeigt Beispieldaten, Termine lassen sich nicht anlegen.")
            return@attempt
        }
        editing = EventEdit(null, null, EventContent("", timeIn(t), "", "", emptyList()), Step.New)
        loadPlaces()
    }

    /** The beginning of a free time, as long as was looked for. */
    private fun timeIn(t: FreeTime): EventTime {
        var draft = core.newEvent(t.date)
        fun set(kind: String, field: String, value: JsonPrimitive) {
            draft = changeDraft(draft, JsonObject(mapOf("kind" to JsonPrimitive(kind), field to value)).toString())
        }
        if (t.allDay) {
            set("allDay", "on", JsonPrimitive(true))
        } else {
            set("from", "time", JsonPrimitive(Words.clockOf(t.from)))
            set("length", "minutes", JsonPrimitive(freeMinutes))
        }
        return json.decodeFromString<EventTime>(draft)
    }

    // ---- asking others ---------------------------------------------------------------------------

    /** *Erst andere fragen* on the sheet of a new event: its time is the first one offered. */
    fun invite(e: EventEdit) {
        val day = LocalDate.parse(e.new.time.first)
        invite = Invite(e.new.title.trim()).apply { offers += e.new.time }
        editing = null
        // the list shows some weeks; further away it begins at that day
        if (day > (freeFrom ?: LocalDate.now()).plusWeeks(4) || freeFrom?.let { day < it } == true) freeFrom = day
        page = Page.Free
    }

    /**
     * The offers of a free time, [listed] being all in sight: those that begin in it. One moved out of
     * every free time stays with the first of its day, so that it can still be seen and dropped.
     */
    fun offersIn(i: Invite, t: FreeTime, listed: List<FreeTime>): List<EventTime> {
        fun FreeTime.has(o: EventTime) = o.allDay || allDay || minuteOf(o.from) in from until until
        val day = listed.filter { it.date == t.date }
        return i.offers.filter { o -> o.first == t.date && (day.find { it.has(o) } ?: day.firstOrNull()) == t }
    }

    /** Tick a free time or not. */
    fun pick(i: Invite, t: FreeTime, listed: List<FreeTime>) = attempt {
        val there = offersIn(i, t, listed)
        if (there.isEmpty()) i.offers += timeIn(t) else i.offers.removeAll(there)
    }

    private fun changed(t: EventTime, kind: String, field: Pair<String, Any>): EventTime {
        val value = when (val v = field.second) {
            is Boolean -> JsonPrimitive(v)
            is Number -> JsonPrimitive(v)
            else -> JsonPrimitive(v.toString())
        }
        val change = JsonObject(mapOf("kind" to JsonPrimitive(kind), field.first to value)).toString()
        return json.decodeFromString<EventTime>(changeDraft(json.encodeToString(t), change))
    }

    fun changeOffer(i: Invite, index: Int, kind: String, field: Pair<String, Any>) = attempt {
        i.offers[index] = changed(i.offers[index], kind, field)
    }

    /** Every offer at the time of the one at [index], as long as it. */
    fun sameTime(i: Invite, index: Int) = attempt {
        val one = i.offers[index]
        val all = i.offers.map { changed(one, "day", "date" to it.first) }.distinct()
        i.offers.clear()
        i.offers += all
    }

    /** A second time on the same day, right after the one at [index]; it is moved from there. */
    fun anotherTime(i: Invite, index: Int) = attempt {
        val one = i.offers[index]
        // late in the day there is no room behind it: before it then
        val end = minuteOf(one.from) + one.minutes.toInt()
        val from = if (end + one.minutes <= 24 * 60) end else maxOf(0, minuteOf(one.from) - one.minutes.toInt())
        i.offers.add(index + 1, changed(one, "from", "time" to "%02d:%02d".format(java.util.Locale.ROOT, from / 60, from % 60)))
    }

    fun roomFor(t: EventTime): Room? = quietly { json.decodeFromString<Room>(core.room(json.encodeToString(t), null, null)) }

    /** *Teilen*: the times count as offered from now on. The round as kept, for the message. */
    fun sendInvite(i: Invite): Round? {
        var kept: Round? = null
        attempt {
            val asked = Round(title = i.title.trim().ifEmpty { Words.SOMETHING }, offers = i.offers.toList())
            kept = json.decodeFromString<Round>(core.putRound(json.encodeToString(asked)))
            invite = null
            load()
        }
        return kept
    }

    fun answerRound(r: Round, name: String, suits: List<Int>) = attempt {
        core.answerRound(r.id, name, suits.map { it.toUInt() })
        load()
    }

    /** *Runde beenden*: nothing was found, or it was settled elsewhere. */
    fun endRound(r: Round) = attempt {
        core.endRound(r.id)
        viewing = null
        load()
        notice = Notice("Runde beendet, die Zeiten sind wieder frei.") {
            attempt {
                core.putRound(json.encodeToString(r))
                load()
            }
        }
    }

    /** *Nehmen*: the event at the offer [index]; where the calendar is not clear, its sheet asks. */
    fun take(r: Round, index: Int) = attempt {
        if (access == false) {
            notice = Notice("Daylet darf die Kalender nicht lesen.")
            return@attempt
        }
        viewing = null
        val e = EventEdit(null, null, EventContent(r.title, r.offers[index], "", "", emptyList()), Step.New)
        e.round = r
        loadTargets()
        if (target(e) == null) editing = e
        create(e)
    }

    /** What the phone knows about places, read anew for every sheet that may offer one. */
    private var places by mutableStateOf<String?>(null)

    private fun loadPlaces() {
        viewModelScope.launch {
            places = withContext(Dispatchers.IO) { quietly { readPlaces(daylet) } }
        }
    }

    /** Where an event called [title] could be; `null` for no idea. */
    fun placesFor(title: String): PlaceOffers? {
        val known = places ?: return null
        if (title.isBlank()) return null
        return quietly { json.decodeFromString<PlaceOffers>(suggestPlaces(title, known)) }?.takeIf { it.offers.isNotEmpty() }
    }

    /** What is typed in the search; it stays for the way back from a hit. */
    var query by mutableStateOf("")
        private set
    var found by mutableStateOf<SearchFound?>(null)
        private set

    /** The years around are being read for the search; or not all of them could be. */
    var searchReading by mutableStateOf(false)
        private set
    var searchIncomplete by mutableStateOf(false)
        private set
    private var looking: Job? = null

    fun search(typed: String) {
        query = typed
        looking?.cancel()
        looking = viewModelScope.launch {
            val answer = withContext(Dispatchers.Default) { quietly { json.decodeFromString<SearchFound?>(core.search(typed)) } }
            found = answer
        }
    }

    /** The search opens: what the day knows is found at once, the years around once they are read. */
    suspend fun readForSearch() {
        search(query)
        if (!usesPhone || access != true) return
        searchReading = true
        try {
            withContext(Dispatchers.IO) {
                val (from, to) = core.searchRange().map(LocalDate::parse)
                core.setWide(readPhone(daylet, from, to, daylet.hidden))
            }
            searchIncomplete = false
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            Log.w("DayletSearch", e)
            searchIncomplete = true
        } finally {
            searchReading = false
        }
        search(query)
    }

    fun openHit(h: Hit) {
        zoom = Zoom.Week
        open(h.show, h.uid)
    }

    /** A type the search found, brought in view on its page. */
    var soughtType by mutableStateOf<String?>(null)

    fun openType(id: String) {
        loadTypes()
        soughtType = id
        page = Page.Types
    }

    /** The names in the address book, read anew for every sheet that takes one. */
    private var names by mutableStateOf(emptyList<String>())

    suspend fun loadNames() {
        names = withContext(Dispatchers.IO) { quietly { readNames(daylet) } }.orEmpty()
    }

    /** Contacts that finish [text], the title of an event or only a name. */
    fun namesFor(text: String, title: Boolean): List<NameOffer> =
        if (names.isEmpty()) emptyList()
        else quietly { json.decodeFromString<List<NameOffer>>(suggestNames(text, names, title)) }.orEmpty()

    fun room(e: EventEdit): Room? = quietly {
        json.decodeFromString<Room>(core.room(json.encodeToString(e.new.time), e.key?.first, e.key?.second))
    }

    fun preparations(e: EventEdit): List<EventPrep> =
        e.key?.let { (uid, date) -> quietly { json.decodeFromString<List<EventPrep>>(core.eventPreparations(uid, date)) } }.orEmpty()

    fun offer(title: String): Offer? = if (title.isBlank()) null else quietly { json.decodeFromString<Offer?>(core.offer(title)) }

    /** The days of the month [date] lies in. */
    fun month(date: String): List<DayChoice> = quietly { json.decodeFromString<List<DayChoice>>(core.month(date)) }.orEmpty()

    private fun <T> quietly(block: () -> T): T? = try {
        block()
    } catch (e: Exception) {
        Log.w("DayletEvents", e)
        null
    }

    /** Read the phone as far as [date]: a day beyond must not look free only because nobody looked. */
    fun reach(date: String) {
        if (!usesPhone || access != true || !daylet.reach(LocalDate.parse(date))) return
        viewModelScope.launch {
            try {
                daylet.readPhone()
                load()
            } catch (e: Exception) {
                error = e.message ?: e.toString()
            }
        }
    }

    /** One change of day or time; what follows from it, the core works out. */
    fun change(kind: String, field: Pair<String, Any>) = attempt {
        val e = editing ?: return@attempt
        val time = changed(e.new.time, kind, field)
        // a reminder chosen for a time means something else for a whole day
        val reminders = if (time.allDay == e.new.time.allDay) e.new.reminders
        else if (time.allDay == e.content.time.allDay) e.content.reminders else emptyList()
        e.new = e.new.copy(time = time, reminders = reminders)
        if (time.first != e.content.time.first) reach(time.first)
    }

    /** The sheet was pushed away: what was typed can be brought back. */
    fun closeEdit() {
        val e = editing ?: return
        editing = null
        if (if (e.fresh) e.new.title.isNotBlank() else e.changed) {
            notice = Notice(if (e.fresh) "Termin nicht angelegt." else "Änderungen nicht gesichert.") { editing = e }
        }
    }

    fun addPreparation(e: EventEdit, title: String, lead: Lead) = attempt {
        val (uid, date) = e.key ?: return@attempt
        core.addPreparation(uid, date, title, lead.wire)
        load()
        daylet.remind()
    }

    /** *Sichern*: a series asks what is meant (this one, this and following, or whole series). */
    fun save(e: EventEdit) {
        val event = e.event ?: return create(e)
        when {
            !e.changed -> e.back()
            event.series -> { e.deleting = false; e.go(Step.Which) }
            else -> saveEvent(e, whole = false, following = false)
        }
    }

    fun saveEvent(e: EventEdit, whole: Boolean, following: Boolean = false) {
        val event = e.event ?: return
        val old = event.key
        if (following) {
            calendar({ EventStore.saveFollowing(daylet, event, e.new) }) { (undo, newUid) ->
                editing = null
                val newKey = newUid to e.new.time.first
                moved(old, newKey, whole = false)
                val t = e.new.time
                val text = if (EventStore.sameTime(event.content.time, t)) "Gesichert"
                else "Ab ${Words.dayAndMonth(t.first, LocalDate.now().toString())} geändert"
                notice = Notice(text) {
                    calendar({ EventStore.restore(daylet, undo) }) { moved(newKey, old, whole = false) }
                }
            }
            return
        }
        val new = event.keyOf(e.new)
        calendar({ EventStore.save(daylet, event, e.new, whole) }) { undo ->
            editing = null
            moved(old, new, whole)
            val t = e.new.time
            val text = when {
                EventStore.sameTime(event.content.time, t) -> "Gesichert"
                whole -> "${Words.wholeSeries(event.repeat.orEmpty(), old.second)} geändert"
                else -> "Verschoben auf ${Words.dayAndMonth(t.first, LocalDate.now().toString())}${if (t.allDay) "" else ", ${t.from}"}"
            }
            notice = Notice(text) {
                calendar({ EventStore.restore(daylet, undo) }) { moved(new, old, whole) }
            }
        }
    }

    /** The calendars a new event can go into, the last used one first. */
    var targets by mutableStateOf<List<Pair<Long, Calendar>>>(emptyList())
        private set
    private val prefs = app.getSharedPreferences("daylet", Application.MODE_PRIVATE)

    fun loadTargets() {
        val counted = calendars?.calendars?.filter { it.chosen }?.map { it.address }?.toSet()
        val all = quietly { EventStore.writable(daylet) }.orEmpty()
        // what does not count would not be seen in Daylet once it is made
        targets = all.filterValues { counted == null || it.address in counted }.toList()
    }

    /** The calendar for [e]: chosen on the sheet, else the last used, else the only one there is. */
    fun target(e: EventEdit): Pair<Long, Calendar>? {
        val last = prefs.getString("calendar", null)
        return targets.find { it.first == e.target } ?: targets.find { it.second.address == last } ?: targets.singleOrNull()
    }

    private fun create(e: EventEdit) {
        if (e.new.title.isBlank()) return
        loadTargets()
        if (targets.isEmpty()) {
            e.problem = "Kein Kalender auf dem Handy nimmt Termine an."
            return
        }
        val (id, calendar) = target(e) ?: return e.go(Step.Where)
        calendar({ EventStore.create(daylet, id, e.new, e.rule) }) { (row, uid) ->
            prefs.edit().putString("calendar", calendar.address).apply()
            editing = null
            val date = e.new.time.first
            daylet.readPhone()
            if (e.offerTaken) quietly { core.takeOffer(uid, date, e.new.title) }
            if (e.asks && (e.free || e.away)) quietly { core.answerAbsence(uid, date, e.free, e.away, e.new.time.last) }
            open(date, uid)
            daylet.remind()
            val round = e.round
            if (round != null) {
                core.endRound(round.id)
                load()
            }
            val done = Notice("${e.new.title.trim()} angelegt") {
                calendar({ EventStore.remove(daylet, row) }) {
                    if (round != null) core.putRound(json.encodeToString(round))
                    refreshPhone()
                }
            }
            if (round == null) notice = done
            else told = Told(Words.decided(e.new.title.trim(), e.new.time, LocalDate.now()), done)
        }
    }

    private class Deleted(val event: PhoneEvent, val whole: Boolean, val following: Boolean, val hidden: Hidden)

    private var deleted: Deleted? = null

    /** *Termin löschen*: guests may hear of it, a series asks which. Else it goes, with a way back. */
    fun delete(e: EventEdit) {
        val event = e.event ?: return
        e.deleting = true
        when {
            event.guests > 0 && e.step != Step.Guests -> e.go(Step.Guests)
            event.series -> e.go(Step.Which)
            else -> deleteEvent(e, whole = false)
        }
    }

    /**
     * Daylet stops showing the event at once; the calendar deletes it when the notice has gone
     * ([settle]). So the undo brings back the very same event, with its guests and history.
     */
    fun deleteEvent(e: EventEdit, whole: Boolean, following: Boolean = false) {
        val event = e.event ?: return
        settle()
        editing = null
        val hidden = Hidden(event.id, event.begin.takeIf { event.series && !whole }, following = following)
        deleted = Deleted(event, whole, following, hidden)
        daylet.hidden += hidden
        refreshPhone()
        val text = when {
            following -> "${event.content.title} ab ${Words.dayAndMonth(event.content.time.first, LocalDate.now().toString())} gelöscht"
            whole -> "${Words.wholeSeries(event.repeat.orEmpty(), event.content.time.first)} gelöscht"
            event.series -> "${event.content.title} am ${Words.dayAndMonth(event.content.time.first, LocalDate.now().toString())} gelöscht"
            else -> "${event.content.title} gelöscht"
        }
        notice = Notice(text, gone = ::settle) {
            deleted = null
            daylet.hidden -= hidden
            refreshPhone()
        }
    }

    /** What was deleted is now deleted in the calendar, too. */
    fun settle() {
        val gone = deleted ?: return
        val event = gone.event
        deleted = null
        if (notice?.gone != null) notice = null
        daylet.scope.launch(Dispatchers.IO) {
            val failed = try {
                if (gone.following) EventStore.deleteFollowing(daylet, event)
                else EventStore.delete(daylet, event, gone.whole)
                false
            } catch (e: Exception) {
                Log.w("DayletEvents", e)
                true
            }
            withContext(Dispatchers.Main) {
                daylet.hidden -= gone.hidden
                if (failed) notice = Notice("${event.content.title} ließ sich nicht löschen.")
                refreshPhone()
            }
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
        date?.let { reach(it) }
        val loaded = json.decodeFromString<Day>(core.day(date))
        day = loaded
        rounds = json.decodeFromString<List<Round>>(core.rounds())
        shownMonth = LocalDate.parse(loaded.date).withDayOfMonth(1).toString()
        prep = prep?.let { preparation(it.id) }
        version++
    }

    fun select(date: String) {
        load(date)
        if (page == Page.Week) page = Page.Day
    }

    fun zoomTo(target: Zoom) {
        zoom = target
        if (page == Page.Week) page = Page.Day
        day?.date?.let { shownMonth = LocalDate.parse(it).withDayOfMonth(1).toString() }
    }

    fun zoomIn() {
        zoomTo(
            when (zoom) {
                Zoom.Month -> Zoom.Week
                Zoom.Week -> Zoom.Day
                Zoom.Day -> Zoom.Day
            },
        )
    }

    fun zoomOut() {
        zoomTo(
            when (zoom) {
                Zoom.Day -> Zoom.Week
                Zoom.Week -> Zoom.Month
                Zoom.Month -> Zoom.Month
            },
        )
    }

    /** Move the month band in [Zoom.Month] by [months] and select a week inside it. */
    fun stepMonth(months: Long) {
        val nextFirst = LocalDate.parse(shownMonth).plusMonths(months).withDayOfMonth(1)
        shownMonth = nextFirst.toString()
        val today = LocalDate.now()
        val target = if (nextFirst.year == today.year && nextFirst.monthValue == today.monthValue) {
            today
        } else {
            nextFirst.plusDays(7)
        }
        load(target.toString())
        shownMonth = nextFirst.toString()
    }

    /** Move the time-of-day phase in [Zoom.Day], rolling seamlessly into the previous or next day. */
    fun stepPhase(delta: Int) {
        val phases = DayPhase.entries
        val next = phase.ordinal + delta
        when {
            next < 0 -> {
                step(-1)
                phase = DayPhase.Evening
            }
            next >= phases.size -> {
                step(1)
                phase = DayPhase.Morning
            }
            else -> phase = phases[next]
        }
    }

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
        daylet.remind()
    }

    /** The chip of the event on [e]'s sheet, if it has one. */
    fun chip(e: EventEdit): Chip? =
        e.key?.let { (uid, date) -> quietly { json.decodeFromString<Chip?>(core.eventChip(uid, date)) } }

    /** All that a chip asked is answered; it can be had back as a whole. */
    fun answerChip(c: Chip, fits: Boolean, free: Boolean, away: Boolean, chosen: List<Int>) = attempt {
        chip = null
        core.answerChip(c.uid, c.date, fits, free, away, chosen.map { it.toUInt() })
        load()
        daylet.remind()
        notice = Notice(Words.chipSaid(c, fits, free, away)) {
            attempt {
                core.undoChip()
                load()
                daylet.remind()
            }
        }
    }

    /** Whom one can call or write to about the event of [c]; the contacts are read for it. */
    suspend fun people(c: Chip): People = withContext(Dispatchers.IO) {
        if (!usesPhone || c.open || c.typeName == null) null
        else quietly { json.decodeFromString<People>(core.reach(c.uid, c.date, readPeople(daylet))) }
    } ?: People()

    /**
     * The same event again on another day: a new one, laid out like that of [c] and in its calendar.
     * Without a [date] the month is open to choose the day.
     */
    fun follow(c: Chip, date: String?) {
        if (!usesPhone) {
            notice = Notice("Daylet zeigt Beispieldaten, Termine lassen sich nicht anlegen.")
            return
        }
        val calendar = c.calendar ?: return
        calendar({
            EventStore.find(daylet, calendar, c.uid, c.date, c.slot?.start) to
                EventStore.writable(daylet).entries.find { it.value.address == calendar }?.key
        }) { (found, target) ->
            if (found == null) {
                notice = Notice("Der Termin ist nicht mehr da.")
                return@calendar
            }
            val old = found.content
            val time = if (date == null) old.time else changed(old.time, "day", "date" to date)
            editing = EventEdit(null, null, EventContent(old.title, time, old.place, "", emptyList()), Step.New).also {
                it.target = target
                if (date == null) it.go(Step.Day)
            }
            if (old.place.isBlank()) loadPlaces()
        }
    }

    /** The page with the calendars that count and rest. */
    fun showCalendars() {
        editing = null
        page = Page.Connections
    }

    /** *Frei* from a few days before [date] on: when to celebrate. */
    fun findTimeAround(date: String) {
        editing = null
        freeFrom = maxOf(LocalDate.parse(date).minusDays(3), LocalDate.now())
        page = Page.Free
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

    fun updateType(type: String, name: String, cues: List<String>) = attempt {
        val body = JsonObject(
            mapOf(
                "kind" to JsonPrimitive("update"),
                "id" to JsonPrimitive(type),
                "name" to JsonPrimitive(name),
                "cues" to JsonArray(cues.map { JsonPrimitive(it) }),
            ),
        )
        core.editType(body.toString())
        loadTypes()
        load()
        notice = Notice("Typ „${name.trim()}“ geändert.") { undoType() }
    }

    fun deleteType(type: EventType) = attempt {
        val body = JsonObject(mapOf("kind" to JsonPrimitive("delete"), "id" to JsonPrimitive(type.id)))
        core.editType(body.toString())
        loadTypes()
        load()
        notice = Notice("Typ „${type.name}“ gelöscht.") { undoType() }
    }

    private fun undoType() = attempt {
        core.undoType()
        loadTypes()
        load()
    }
}
