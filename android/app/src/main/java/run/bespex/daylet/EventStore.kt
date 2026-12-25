package run.bespex.daylet

import android.Manifest
import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.content.pm.PackageManager
import android.database.Cursor
import android.net.Uri
import android.provider.CalendarContract.Attendees
import android.provider.CalendarContract.Calendars
import android.provider.CalendarContract.Events
import android.provider.CalendarContract.Instances
import android.provider.CalendarContract.Reminders as R
import run.bespex.daylet.core.seriesRepeat
import run.bespex.daylet.core.standInUid
import kotlinx.serialization.Serializable
import java.time.Instant
import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZoneOffset
import java.time.format.DateTimeFormatter
import java.util.UUID

// Changing events in the phone's calendars (termine-bearbeiten.md). What follows from a new time is
// worked out in the core (`daylet_core::edit`); here the event is read, written and deleted. DAVx⁵
// and the other accounts carry the change to the server by themselves.

/** The time of an event being edited (`DraftDto`): days `YYYY-MM-DD`, times `HH:MM`. */
@Serializable
data class EventTime(
    val first: String,
    val last: String,
    val from: String,
    val until: String,
    val allDay: Boolean,
    val minutes: Long = 0,
)

/** What can be edited. [reminders] in minutes before the start, empty: the general ones apply. */
data class EventContent(
    val title: String,
    val time: EventTime,
    val place: String,
    val notes: String,
    val reminders: List<Int>,
)

/** One occurrence as the calendar has it. */
data class PhoneEvent(
    val id: Long,
    val begin: Long,
    val end: Long,
    /** The UID in the calendar; may be empty. */
    val uid: String,
    val content: EventContent,
    val calendar: String,
    val color: Int?,
    /** How it repeats (`series_repeat` in the core), `null` for a single event. */
    val repeat: String?,
    /** One of a series that repeats. */
    val series: Boolean,
    /** The time of the whole series can be changed: nothing in it depends on the old one. */
    val seriesTimeFree: Boolean,
    /**
     * One occurrence can be changed on its own. Not in a series no account has synced yet: there
     * Android's calendar loses the other occurrences from its list once one of them differs.
     */
    val singleFree: Boolean,
    /** An occurrence that already differs from its series. */
    val exception: Boolean,
    /** The calendar accepts changes. */
    val writable: Boolean,
    /** Who invited, if it was somebody else. */
    val invitedBy: String?,
    val guests: Int,
) {
    /** The key under which Daylet keeps its preparations. */
    val key: Pair<String, String> get() = keyOf(content)

    fun keyOf(c: EventContent): Pair<String, String> =
        (uid.ifBlank { standInUid(c.title, c.time.first, if (c.time.allDay) "" else c.time.from) }) to c.time.first
}

/** The way back after a change: the row and what stood there, plus any split series row to delete. */
class Undo(val id: Long, val values: ContentValues, val reminders: List<Int>, val createdId: Long? = null)

fun mayWrite(context: Context) =
    context.checkSelfPermission(Manifest.permission.WRITE_CALENDAR) == PackageManager.PERMISSION_GRANTED

object EventStore {
    private val HHMM = DateTimeFormatter.ofPattern("HH:mm")
    private val WHAT = arrayOf(
        Events.TITLE, Events.EVENT_LOCATION, Events.DESCRIPTION, Events.DTSTART, Events.DTEND, Events.DURATION,
        Events.ALL_DAY, Events.EVENT_TIMEZONE,
    )

    /** How a series repeats. Goes along with every new time, or the calendar lists its first occurrence only. */
    private val REPEATS = arrayOf(Events.RRULE, Events.RDATE, Events.EXRULE, Events.EXDATE)

    private fun uri(id: Long): Uri = ContentUris.withAppendedId(Events.CONTENT_URI, id)

    private fun Cursor.text(column: String): String = getString(getColumnIndexOrThrow(column)).orEmpty()
    private fun Cursor.long(column: String): Long = getLong(getColumnIndexOrThrow(column))

    /** The occurrence behind a line of the day: by calendar, day, start and the UID Daylet uses. */
    fun find(c: Context, calendar: String, uid: String, date: String, start: String?): PhoneEvent? {
        val zone = ZoneId.systemDefault()
        val day = LocalDate.parse(date)
        // all-day events are kept in UTC: look a day further on both sides
        val range = Instances.CONTENT_URI.buildUpon().also {
            ContentUris.appendId(it, day.minusDays(1).atStartOfDay(zone).toInstant().toEpochMilli())
            ContentUris.appendId(it, day.plusDays(2).atStartOfDay(zone).toInstant().toEpochMilli())
        }.build()
        val columns = arrayOf(
            Instances.EVENT_ID, Instances.BEGIN, Instances.END, Instances.ALL_DAY, Instances.TITLE, Instances.UID_2445,
            Instances.CALENDAR_ID, Instances.EVENT_LOCATION, Instances.DESCRIPTION, Instances.RRULE, Instances.RDATE,
            Instances.EXDATE, Instances.ORIGINAL_INSTANCE_TIME, Instances.CALENDAR_ACCESS_LEVEL,
            Instances.IS_ORGANIZER, Instances.ORGANIZER, Instances.STATUS,
        )
        val calendars = readCalendars(c)
        c.contentResolver.query(range, columns, null, null, null)?.use { cur ->
            while (cur.moveToNext()) {
                val cal = calendars[cur.long(Instances.CALENDAR_ID)] ?: continue
                if (cal.address != calendar) continue
                if (cur.long(Instances.STATUS) == Events.STATUS_CANCELED.toLong()) continue
                val e = event(c, cur, cal, zone)
                val from = e.content.time.from.takeIf { !e.content.time.allDay }
                if (e.key == uid to date && from == start) return e
            }
        }
        return null
    }

    private fun event(c: Context, cur: Cursor, cal: Calendar, zone: ZoneId): PhoneEvent {
        val id = cur.long(Instances.EVENT_ID)
        val begin = cur.long(Instances.BEGIN)
        val end = cur.long(Instances.END)
        val time = if (cur.long(Instances.ALL_DAY) == 1L) {
            val first = Instant.ofEpochMilli(begin).atZone(ZoneOffset.UTC).toLocalDate()
            val last = Instant.ofEpochMilli(end).atZone(ZoneOffset.UTC).toLocalDate().minusDays(1)
            // the times should it become one with a time
            EventTime("$first", "${maxOf(first, last)}", "09:00", "10:00", true)
        } else {
            val a = Instant.ofEpochMilli(begin).atZone(zone)
            val b = Instant.ofEpochMilli(end).atZone(zone)
            EventTime("${a.toLocalDate()}", "${b.toLocalDate()}", a.format(HHMM), b.format(HHMM), false, (end - begin) / 60_000)
        }
        val rule = cur.text(Instances.RRULE)
        val series = rule.isNotBlank() || cur.text(Instances.RDATE).isNotBlank()
        val guests = guests(c, id)
        val organizer = cur.text(Instances.ORGANIZER)
        return PhoneEvent(
            id = id,
            begin = begin,
            end = end,
            uid = cur.text(Instances.UID_2445),
            content = EventContent(
                cur.text(Instances.TITLE), time, cur.text(Instances.EVENT_LOCATION), cur.text(Instances.DESCRIPTION),
                reminders(c, id),
            ),
            calendar = cal.name,
            color = cal.color,
            repeat = if (series) seriesRepeat(rule) else null,
            series = series,
            seriesTimeFree = series && cur.text(Instances.EXDATE).isBlank() && cur.text(Instances.RDATE).isBlank() &&
                "UNTIL" !in rule.uppercase() && !hasExceptions(c, id),
            singleFree = !series || isSynced(c, id),
            exception = cur.text(Instances.ORIGINAL_INSTANCE_TIME).isNotBlank(),
            writable = cur.long(Instances.CALENDAR_ACCESS_LEVEL) >= Calendars.CAL_ACCESS_CONTRIBUTOR,
            invitedBy = organizer.takeIf { guests > 0 && it.isNotBlank() && cur.long(Instances.IS_ORGANIZER) != 1L },
            guests = guests,
        )
    }

    private fun guests(c: Context, id: Long): Int =
        c.contentResolver.query(
            Attendees.CONTENT_URI, arrayOf(Attendees._ID),
            "${Attendees.EVENT_ID} = ? AND ${Attendees.ATTENDEE_RELATIONSHIP} != ${Attendees.RELATIONSHIP_ORGANIZER}",
            arrayOf("$id"), null,
        )?.use { it.count } ?: 0

    private fun isSynced(c: Context, id: Long): Boolean =
        c.contentResolver.query(uri(id), arrayOf(Events._SYNC_ID), null, null, null)
            ?.use { it.moveToFirst() && !it.getString(0).isNullOrEmpty() } ?: false

    private fun hasExceptions(c: Context, id: Long): Boolean =
        c.contentResolver.query(Events.CONTENT_URI, arrayOf(Events._ID), "${Events.ORIGINAL_ID} = ?", arrayOf("$id"), null)
            ?.use { it.count > 0 } ?: false

    /** Those that ring on the phone, as in [readPhone]. */
    private fun reminders(c: Context, id: Long): List<Int> = readReminders(c, id)[id].orEmpty().sorted()

    /** The calendars new events can go into, by their id here. */
    fun writable(c: Context): Map<Long, Calendar> {
        val open = mutableSetOf<Long>()
        c.contentResolver.query(
            Calendars.CONTENT_URI, arrayOf(Calendars._ID),
            "${Calendars.CALENDAR_ACCESS_LEVEL} >= ${Calendars.CAL_ACCESS_CONTRIBUTOR} AND ${Calendars.VISIBLE} = 1", null, null,
        )?.use { cur -> while (cur.moveToNext()) open += cur.getLong(0) }
        return readCalendars(c).filterKeys { it in open }
    }

    /** Make an event in the [calendar]; [rule] is its `RRULE`, if it repeats. Returns its row and UID. */
    fun create(c: Context, calendar: Long, new: EventContent, rule: String?): Pair<Long, String> {
        val uid = UUID.randomUUID().toString()
        val values = ContentValues().apply {
            put(Events.CALENDAR_ID, calendar)
            // ours from the start, so the preparations find the event on every device
            put(Events.UID_2445, uid)
            put(Events.TITLE, new.title.trim())
            put(Events.EVENT_LOCATION, new.place.trim())
            put(Events.DESCRIPTION, new.notes.trim())
            put(Events.EVENT_TIMEZONE, ZoneId.systemDefault().id)
        }
        span(values, new.time, new.time)
        if (rule != null) {
            values.put(Events.RRULE, rule)
            asLength(values, new.time)
        }
        val made = c.contentResolver.insert(Events.CONTENT_URI, values)
        val id = ContentUris.parseId(checkNotNull(made) { "Der Kalender hat den Termin nicht angenommen." })
        if (new.reminders.isNotEmpty()) setReminders(c, id, new.reminders)
        return id to uid
    }

    /** Take back [create]. */
    fun remove(c: Context, id: Long) {
        c.contentResolver.delete(uri(id), null, null)
    }

    /** Whether the new time can apply to the whole series: the same days, only another hour. */
    fun wholeSeriesPossible(e: PhoneEvent, new: EventContent): Boolean {
        val (a, b) = e.content.time to new.time
        if (sameTime(a, b)) return true
        return e.seriesTimeFree && a.first == b.first && !a.allDay && !b.allDay
    }

    fun sameTime(a: EventTime, b: EventTime): Boolean =
        a.allDay == b.allDay && a.first == b.first && a.last == b.last && (a.allDay || a.from == b.from && a.until == b.until)

    /** Write [new] over the occurrence, or over its [whole] series. Returns the way back. */
    fun save(c: Context, e: PhoneEvent, new: EventContent, whole: Boolean): Undo {
        check(whole || e.singleFree) { "Hier lässt sich nur die ganze Serie ändern." }
        val old = e.content
        val values = ContentValues()
        if (new.title != old.title) values.put(Events.TITLE, new.title.trim())
        if (new.place != old.place) values.put(Events.EVENT_LOCATION, new.place.trim())
        if (new.notes != old.notes) values.put(Events.DESCRIPTION, new.notes.trim())
        val moved = !sameTime(old.time, new.time)

        val undo: Undo
        if (e.series && !whole) {
            // one occurrence of a series becomes an exception; the calendar copies the rest
            val was = ContentValues().apply {
                put(Events.TITLE, old.title)
                put(Events.EVENT_LOCATION, old.place)
                put(Events.DESCRIPTION, old.notes)
                put(Events.DTSTART, e.begin)
                put(Events.DTEND, e.end)
                put(Events.ALL_DAY, if (old.time.allDay) 1 else 0)
            }
            values.put(Events.ORIGINAL_INSTANCE_TIME, e.begin)
            if (moved) {
                span(values, old.time, new.time)
                asLength(values, new.time)
            } else {
                values.put(Events.DTSTART, e.begin)
            }
            val made = c.contentResolver.insert(ContentUris.withAppendedId(Events.CONTENT_EXCEPTION_URI, e.id), values)
            val id = ContentUris.parseId(checkNotNull(made) { "Der Kalender hat die Änderung nicht angenommen." })
            undo = Undo(id, was, old.reminders)
        } else {
            undo = Undo(e.id, row(c, e.id, if (e.series) WHAT + REPEATS else WHAT), old.reminders)
            if (moved) if (e.series) seriesTime(values, undo.values, new.time) else span(values, old.time, new.time)
            if (values.size() > 0) update(c, e.id, values)
        }
        if (new.reminders != old.reminders) setReminders(c, undo.id, new.reminders)
        return undo
    }

    fun restore(c: Context, undo: Undo) {
        if (undo.createdId != null) remove(c, undo.createdId)
        update(c, undo.id, undo.values)
        if (reminders(c, undo.id) != undo.reminders) setReminders(c, undo.id, undo.reminders)
    }

    /**
     * Write [new] over this occurrence and all following occurrences of the series. Earlier
     * occurrences stay untouched; returns the undo handle and the UID of the resulting series.
     */
    fun saveFollowing(c: Context, e: PhoneEvent, new: EventContent): Pair<Undo, String> {
        val master = row(c, e.id, WHAT + REPEATS + arrayOf(Events.CALENDAR_ID))
        val rrule = master.getAsString(Events.RRULE).orEmpty()
        check(rrule.isNotBlank()) { "Der Termin hat keine Serienregel." }
        val masterStart = master.getAsLong(Events.DTSTART)
        val oldDay = LocalDate.parse(e.content.time.first)
        val newDay = LocalDate.parse(new.time.first)
        val undoValues = row(c, e.id, WHAT + REPEATS)

        if (e.begin <= masterStart) {
            // Very first occurrence: update master in place (day and weekday may change).
            val values = ContentValues().apply {
                put(Events.TITLE, new.title.trim())
                put(Events.EVENT_LOCATION, new.place.trim())
                put(Events.DESCRIPTION, new.notes.trim())
                put(Events.RRULE, shiftRule(rrule, oldDay, newDay, dropCount = false))
            }
            span(values, e.content.time, new.time)
            asLength(values, new.time)
            update(c, e.id, values)
            if (new.reminders != e.content.reminders) setReminders(c, e.id, new.reminders)
            return Undo(e.id, undoValues, e.content.reminders) to e.uid
        }

        // Truncate existing series before this occurrence and create a new series from new.time.first.
        val truncated = truncateRule(rrule, oldDay, e.content.time.allDay)
        update(c, e.id, ContentValues().apply { put(Events.RRULE, truncated) })
        c.contentResolver.delete(
            Events.CONTENT_URI,
            "${Events.ORIGINAL_ID} = ? AND ${Events.ORIGINAL_INSTANCE_TIME} >= ?",
            arrayOf("${e.id}", "${e.begin}"),
        )
        val calendarId = master.getAsLong(Events.CALENDAR_ID)
        val nextRule = shiftRule(rrule, oldDay, newDay, dropCount = true)
        val (createdId, createdUid) = create(c, calendarId, new, nextRule)
        return Undo(e.id, undoValues, e.content.reminders, createdId) to createdUid
    }

    /** Delete this occurrence and all following occurrences of the series. */
    fun deleteFollowing(c: Context, e: PhoneEvent) {
        val master = row(c, e.id, arrayOf(Events.DTSTART, Events.RRULE))
        val rrule = master.getAsString(Events.RRULE).orEmpty()
        val masterStart = master.getAsLong(Events.DTSTART)
        if (rrule.isBlank() || e.begin <= masterStart) {
            delete(c, e, whole = true)
            return
        }
        val truncated = truncateRule(rrule, LocalDate.parse(e.content.time.first), e.content.time.allDay)
        update(c, e.id, ContentValues().apply { put(Events.RRULE, truncated) })
        c.contentResolver.delete(
            Events.CONTENT_URI,
            "${Events.ORIGINAL_ID} = ? AND ${Events.ORIGINAL_INSTANCE_TIME} >= ?",
            arrayOf("${e.id}", "${e.begin}"),
        )
    }

    private fun truncateRule(rule: String, cutoff: LocalDate, allDay: Boolean): String {
        val prev = cutoff.minusDays(1)
        val until = if (allDay) prev.format(DateTimeFormatter.BASIC_ISO_DATE) else "${prev.format(DateTimeFormatter.BASIC_ISO_DATE)}T235959Z"
        val parts = rule.split(';').map { it.trim() }.filter {
            val up = it.uppercase()
            it.isNotEmpty() && !up.startsWith("UNTIL=") && !up.startsWith("COUNT=")
        }
        return (parts + "UNTIL=$until").joinToString(";")
    }

    private fun rfcWeekday(day: LocalDate): String = when (day.dayOfWeek) {
        java.time.DayOfWeek.MONDAY -> "MO"
        java.time.DayOfWeek.TUESDAY -> "TU"
        java.time.DayOfWeek.WEDNESDAY -> "WE"
        java.time.DayOfWeek.THURSDAY -> "TH"
        java.time.DayOfWeek.FRIDAY -> "FR"
        java.time.DayOfWeek.SATURDAY -> "SA"
        java.time.DayOfWeek.SUNDAY -> "SU"
    }

    private fun shiftRule(rule: String, oldDay: LocalDate, newDay: LocalDate, dropCount: Boolean): String {
        val oldWd = rfcWeekday(oldDay)
        val newWd = rfcWeekday(newDay)
        return rule.split(';').mapNotNull { raw ->
            val part = raw.trim()
            if (part.isEmpty()) return@mapNotNull null
            val up = part.uppercase()
            if (dropCount && up.startsWith("COUNT=")) return@mapNotNull null
            if (oldWd != newWd && up.startsWith("BYDAY=") && up.removePrefix("BYDAY=") == oldWd) {
                return@mapNotNull "BYDAY=$newWd"
            }
            part
        }.joinToString(";")
    }

    /** Delete the occurrence, or its [whole] series. */
    fun delete(c: Context, e: PhoneEvent, whole: Boolean) {
        check(whole || e.singleFree) { "Hier lässt sich nur die ganze Serie löschen." }
        val cancelled = ContentValues().apply { put(Events.STATUS, Events.STATUS_CANCELED) }
        when {
            e.series && !whole -> {
                cancelled.put(Events.ORIGINAL_INSTANCE_TIME, e.begin)
                checkNotNull(c.contentResolver.insert(ContentUris.withAppendedId(Events.CONTENT_EXCEPTION_URI, e.id), cancelled)) {
                    "Der Kalender hat das Löschen nicht angenommen."
                }
            }
            // without its row the series would show the original occurrence again
            e.exception -> update(c, e.id, cancelled)
            else -> check(c.contentResolver.delete(uri(e.id), null, null) > 0) { "Der Termin ist nicht mehr da." }
        }
    }

    private fun update(c: Context, id: Long, values: ContentValues) =
        check(c.contentResolver.update(uri(id), values, null, null) > 0) { "Der Termin ist nicht mehr da." }

    private fun millis(day: String, time: String): Long =
        LocalDate.parse(day).atTime(LocalTime.parse(time)).atZone(ZoneId.systemDefault()).toInstant().toEpochMilli()

    private fun span(values: ContentValues, old: EventTime, t: EventTime) {
        values.put(Events.ALL_DAY, if (t.allDay) 1 else 0)
        if (t.allDay) {
            fun utc(d: LocalDate) = d.atStartOfDay(ZoneOffset.UTC).toInstant().toEpochMilli()
            values.put(Events.DTSTART, utc(LocalDate.parse(t.first)))
            values.put(Events.DTEND, utc(LocalDate.parse(t.last).plusDays(1)))
            values.put(Events.EVENT_TIMEZONE, "UTC")
        } else {
            values.put(Events.DTSTART, millis(t.first, t.from))
            values.put(Events.DTEND, millis(t.last, t.until))
            if (old.allDay) values.put(Events.EVENT_TIMEZONE, ZoneId.systemDefault().id)
        }
    }

    /** Series and their exceptions take a length; the calendar works out the end. */
    private fun asLength(values: ContentValues, t: EventTime) {
        val length = values.getAsLong(Events.DTEND) - values.getAsLong(Events.DTSTART)
        values.put(Events.DURATION, if (t.allDay) "P${length / 86_400_000}D" else "P${length / 1000}S")
        values.remove(Events.DTEND)
    }

    /** The series keeps its first day and gets the new hour, in the time zone it repeats in. */
    private fun seriesTime(values: ContentValues, row: ContentValues, t: EventTime) {
        val zone = row.getAsString(Events.EVENT_TIMEZONE)?.let { runCatching { ZoneId.of(it) }.getOrNull() } ?: ZoneId.systemDefault()
        val hour = Instant.ofEpochMilli(millis(t.first, t.from)).atZone(zone).toLocalTime()
        val first = Instant.ofEpochMilli(row.getAsLong(Events.DTSTART)).atZone(zone).toLocalDate()
        values.put(Events.DTSTART, first.atTime(hour).atZone(zone).toInstant().toEpochMilli())
        values.put(Events.DURATION, "P${t.minutes * 60}S")
        values.putNull(Events.DTEND)
        for (r in REPEATS) values.put(r, row.getAsString(r))
    }

    private fun row(c: Context, id: Long, columns: Array<String>): ContentValues {
        val values = ContentValues()
        c.contentResolver.query(uri(id), columns, null, null, null)?.use { cur ->
            check(cur.moveToFirst()) { "Der Termin ist nicht mehr da." }
            for (w in columns) {
                val i = cur.getColumnIndexOrThrow(w)
                when {
                    cur.isNull(i) -> values.putNull(w)
                    cur.getType(i) == Cursor.FIELD_TYPE_INTEGER -> values.put(w, cur.getLong(i))
                    else -> values.put(w, cur.getString(i))
                }
            }
        }
        return values
    }

    private fun setReminders(c: Context, id: Long, minutes: List<Int>) {
        val here = "${R.EVENT_ID} = ? AND ${R.METHOD} IN (${R.METHOD_DEFAULT}, ${R.METHOD_ALERT}, ${R.METHOD_ALARM})"
        c.contentResolver.delete(R.CONTENT_URI, here, arrayOf("$id"))
        for (m in minutes) {
            c.contentResolver.insert(
                R.CONTENT_URI,
                ContentValues().apply {
                    put(R.EVENT_ID, id)
                    put(R.MINUTES, m)
                    put(R.METHOD, R.METHOD_ALERT)
                },
            )
        }
    }
}
