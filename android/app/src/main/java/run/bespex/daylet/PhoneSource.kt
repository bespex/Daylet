package run.bespex.daylet

import android.Manifest
import android.content.ContentUris
import android.content.Context
import android.content.pm.PackageManager
import android.provider.CalendarContract.Calendars as C
import android.provider.CalendarContract.Attendees
import android.provider.CalendarContract.Events
import android.provider.CalendarContract.Instances as I
import android.provider.CalendarContract.Reminders as R
import android.provider.ContactsContract.CommonDataKinds.Event as E
import android.provider.ContactsContract.CommonDataKinds.Email
import android.provider.ContactsContract.CommonDataKinds.Organization
import android.provider.ContactsContract.CommonDataKinds.Phone
import android.provider.ContactsContract.CommonDataKinds.StructuredPostal as Postal
import android.provider.ContactsContract.Contacts
import android.provider.ContactsContract.Data as D
import android.provider.ContactsContract.RawContacts as Raw
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.ZoneOffset
import java.time.format.DateTimeFormatter

// The phone's calendars and contacts (umsetzung.md §3.2), read as they are and handed to the core as
// JSON (`daylet_view::phone::PhoneData`). No rules here: which calendars count, birthdays per year
// and doubles are the core's business.

/** What Daylet needs to show anything. Writing (an event the user edits) is asked for along with it, see [App]. */
val phonePermissions = arrayOf(Manifest.permission.READ_CALENDAR, Manifest.permission.READ_CONTACTS)

fun hasPhoneAccess(context: Context) = phonePermissions.all {
    context.checkSelfPermission(it) == PackageManager.PERMISSION_GRANTED
}

/** Account types of DAVx⁵: there the address of the collection and the vCard UID are known. */
private const val DAVX5_CALENDARS = "bitfire.at.davdroid"
private const val DAVX5_CONTACTS = "at.bitfire.davdroid.address_book"

/** How far back and ahead the events are read from today; further once such a day is viewed. */
const val DAYS_BACK = 14L
const val DAYS_AHEAD = 120L

/** An event deleted in Daylet that can still come back: left out until the calendar deletes it. */
data class Hidden(
    val id: Long,
    /** One occurrence, or the cutoff when [following] is true; `null` hides the whole event. */
    val begin: Long?,
    val following: Boolean = false,
)

private val hhmm = DateTimeFormatter.ofPattern("HH:mm")

private fun obj(vararg pairs: Pair<String, Any?>) = JsonObject(
    pairs.filter { it.second != null }.associate { (k, v) ->
        k to when (v) {
            is Boolean -> JsonPrimitive(v)
            is Number -> JsonPrimitive(v)
            is JsonArray -> v
            else -> JsonPrimitive(v.toString())
        }
    },
)

/** Reads calendars, the occurrences of their events in these days and the birthdays. */
fun readPhone(context: Context, from: LocalDate, to: LocalDate, hidden: Set<Hidden>): String {
    val calendars = readCalendars(context)
    val events = if (context.checkSelfPermission(Manifest.permission.READ_CALENDAR) == PackageManager.PERMISSION_GRANTED) {
        readEvents(context, from, to, calendars.mapValues { it.value.address }, hidden)
    } else {
        emptyList()
    }
    val birthdays = readBirthdays(context)
    return obj(
        "from" to from.toString(),
        "to" to to.toString(),
        "calendars" to JsonArray(
            calendars.values.map {
                obj("address" to it.address, "name" to it.name, "account" to it.account, "color" to it.color)
            },
        ),
        "events" to JsonArray(events),
        "birthdays" to JsonArray(birthdays),
    ).toString()
}

data class Calendar(val address: String, val name: String, val account: String, val color: Int?)

fun readCalendars(context: Context): Map<Long, Calendar> {
    if (context.checkSelfPermission(Manifest.permission.READ_CALENDAR) != PackageManager.PERMISSION_GRANTED) {
        return emptyMap()
    }
    val projection = arrayOf(C._ID, C.CALENDAR_DISPLAY_NAME, C.ACCOUNT_NAME, C.ACCOUNT_TYPE, C.CAL_SYNC1, C.CALENDAR_COLOR)
    val result = linkedMapOf<Long, Calendar>()
    context.contentResolver.query(C.CONTENT_URI, projection, null, null, "${C.CALENDAR_DISPLAY_NAME} ASC")?.use { cur ->
        while (cur.moveToNext()) {
            val id = cur.getLong(0)
            val type = cur.getString(3).orEmpty()
            val sync1 = cur.getString(4)
            // DAVx⁵ keeps the address of the collection in CAL_SYNC1, the same the desktop uses
            val address = if (type == DAVX5_CALENDARS && !sync1.isNullOrBlank()) sync1 else "android:$id"
            result[id] = Calendar(
                address = address,
                name = cur.getString(1).orEmpty(),
                account = cur.getString(2).orEmpty(),
                color = if (cur.isNull(5)) null else cur.getInt(5),
            )
        }
    }
    return result
}

private fun readEvents(context: Context, from: LocalDate, to: LocalDate, addresses: Map<Long, String>, hidden: Set<Hidden>): List<JsonObject> {
    val zone = ZoneId.systemDefault()
    val begin = from.atStartOfDay(zone).toInstant().toEpochMilli()
    val end = to.plusDays(1).atStartOfDay(zone).toInstant().toEpochMilli()
    val uri = I.CONTENT_URI.buildUpon().also {
        ContentUris.appendId(it, begin)
        ContentUris.appendId(it, end)
    }.build()
    val projection = arrayOf(
        I.BEGIN, I.END, I.ALL_DAY, I.TITLE, I.CALENDAR_ID, I.UID_2445, I.STATUS,
        I.EVENT_ID, I.EVENT_LOCATION, I.SELF_ATTENDEE_STATUS, I.RRULE, I.RDATE, I.ORIGINAL_INSTANCE_TIME, I.ORIGINAL_ALL_DAY,
    )
    val reminders = readReminders(context)
    val result = mutableListOf<JsonObject>()
    context.contentResolver.query(uri, projection, null, null, "${I.BEGIN} ASC")?.use { cur ->
        while (cur.moveToNext()) {
            if (!cur.isNull(6) && cur.getInt(6) == I.STATUS_CANCELED) continue
            val calendar = addresses[cur.getLong(4)] ?: continue
            if (hidden.any {
                    it.id == cur.getLong(7) && (
                        it.begin == null ||
                            if (it.following) cur.getLong(0) >= it.begin else cur.getLong(0) == it.begin
                        )
                }
            ) continue
            val allDay = cur.getInt(2) == 1
            val title = cur.getString(3).orEmpty()
            val uid = cur.getString(5).orEmpty()
            // one occurrence of a series changed on its own: the day it was on before
            val original = if (cur.isNull(12)) null
            else Instant.ofEpochMilli(cur.getLong(12)).atZone(if (cur.getInt(13) == 1) ZoneOffset.UTC else zone).toLocalDate()
            val series = original != null || !cur.getString(10).isNullOrBlank() || !cur.getString(11).isNullOrBlank()
            val more = arrayOf(
                "row" to cur.getLong(7),
                "series" to true.takeIf { series },
                "original" to original,
                "reminders" to reminders[cur.getLong(7)]?.let { list -> JsonArray(list.map { JsonPrimitive(it) }) },
                "place" to cur.getString(8),
                "declined" to true.takeIf { cur.getInt(9) == Attendees.ATTENDEE_STATUS_DECLINED },
            )
            if (allDay) {
                // all-day events are kept in UTC midnights
                val day = Instant.ofEpochMilli(cur.getLong(0)).atZone(ZoneOffset.UTC).toLocalDate()
                val last = Instant.ofEpochMilli(cur.getLong(1)).atZone(ZoneOffset.UTC).toLocalDate().minusDays(1)
                result += obj(
                    "uid" to uid, "calendar" to calendar, "title" to title, "date" to day, "allDay" to true,
                    "endDate" to last.takeIf { it > day }, *more,
                )
            } else {
                val start = Instant.ofEpochMilli(cur.getLong(0)).atZone(zone)
                val stop = Instant.ofEpochMilli(cur.getLong(1)).atZone(zone)
                result += obj(
                    "uid" to uid,
                    "calendar" to calendar,
                    "title" to title,
                    "date" to start.toLocalDate(),
                    "start" to start.format(hhmm),
                    "end" to stop.format(hhmm),
                    "endDate" to stop.toLocalDate().takeIf { it != start.toLocalDate() },
                    *more,
                )
            }
        }
    }
    return result
}

/**
 * The reminders set at the events, in minutes before the start. Those by mail or SMS are not the
 * phone's business, and "the calendar's default" says nothing: then Daylet's general one applies. Of one [event] or all.
 */
fun readReminders(context: Context, event: Long? = null): Map<Long, List<Int>> {
    val result = mutableMapOf<Long, MutableList<Int>>()
    val one = event?.let { "${R.EVENT_ID} = $it" }
    context.contentResolver.query(R.CONTENT_URI, arrayOf(R.EVENT_ID, R.MINUTES, R.METHOD), one, null, null)?.use { cur ->
        while (cur.moveToNext()) {
            val minutes = cur.getInt(1)
            val here = cur.getInt(2) in setOf(R.METHOD_DEFAULT, R.METHOD_ALERT, R.METHOD_ALARM)
            if (here && minutes != R.MINUTES_DEFAULT) result.getOrPut(cur.getLong(0)) { mutableListOf() } += minutes
        }
    }
    return result
}

/** The vCard UID of contacts from DAVx⁵ (`RawContacts.SYNC1`), by raw contact. */
private fun readCardUids(context: Context): Map<Long, String> {
    val result = mutableMapOf<Long, String>()
    context.contentResolver.query(
        Raw.CONTENT_URI, arrayOf(Raw._ID, Raw.SYNC1), "${Raw.ACCOUNT_TYPE} = ?", arrayOf(DAVX5_CONTACTS), null,
    )?.use { cur ->
        while (cur.moveToNext()) cur.getString(1)?.takeIf { it.isNotBlank() }?.let { result[cur.getLong(0)] = it }
    }
    return result
}

private fun readBirthdays(context: Context): List<JsonObject> {
    if (context.checkSelfPermission(Manifest.permission.READ_CONTACTS) != PackageManager.PERMISSION_GRANTED) {
        return emptyList()
    }
    val resolver = context.contentResolver
    val raw = readCardUids(context)
    val projection = arrayOf(D.RAW_CONTACT_ID, D.DISPLAY_NAME, E.START_DATE, D.LOOKUP_KEY)
    val selection = "${D.MIMETYPE} = ? AND ${E.TYPE} = ?"
    val args = arrayOf(E.CONTENT_ITEM_TYPE, E.TYPE_BIRTHDAY.toString())
    val result = mutableListOf<JsonObject>()
    resolver.query(D.CONTENT_URI, projection, selection, args, null)?.use { cur ->
        while (cur.moveToNext()) {
            val date = cur.getString(2) ?: continue
            val uid = raw[cur.getLong(0)] ?: "contact:${cur.getString(3).orEmpty()}"
            result += obj("uid" to uid, "name" to cur.getString(1).orEmpty(), "date" to date)
        }
    }
    return result
}

/**
 * The contacts with a number or a mail address (`PersonDto`s), for whom an event is with. Read when
 * the sheet of a chip opens, kept nowhere.
 */
fun readPeople(context: Context): String {
    if (context.checkSelfPermission(Manifest.permission.READ_CONTACTS) != PackageManager.PERMISSION_GRANTED) return "[]"
    class Person(var uid: String, val name: String) {
        var organization = ""
        val addresses = linkedSetOf<String>()
        val phones = linkedSetOf<String>()
        val emails = linkedSetOf<String>()
    }
    val raw = readCardUids(context)
    val people = linkedMapOf<Long, Person>()
    val kinds = arrayOf(
        Phone.CONTENT_ITEM_TYPE, Email.CONTENT_ITEM_TYPE, Postal.CONTENT_ITEM_TYPE, Organization.CONTENT_ITEM_TYPE, E.CONTENT_ITEM_TYPE,
    )
    context.contentResolver.query(
        D.CONTENT_URI, arrayOf(D.CONTACT_ID, D.RAW_CONTACT_ID, D.LOOKUP_KEY, D.DISPLAY_NAME, D.MIMETYPE, D.DATA1, D.DATA2),
        "${D.MIMETYPE} IN (${kinds.joinToString { "?" }})", kinds, null,
    )?.use { cur ->
        while (cur.moveToNext()) {
            val key = "contact:${cur.getString(2).orEmpty()}"
            val person = people.getOrPut(cur.getLong(0)) { Person(key, cur.getString(3).orEmpty()) }
            val value = cur.getString(5).orEmpty().oneLine()
            if (value.isBlank()) continue
            when (cur.getString(4)) {
                Phone.CONTENT_ITEM_TYPE -> person.phones += value
                Email.CONTENT_ITEM_TYPE -> person.emails += value
                Postal.CONTENT_ITEM_TYPE -> person.addresses += value
                Organization.CONTENT_ITEM_TYPE -> person.organization = value
                // the same UID as the birthday in [readBirthdays]
                E.CONTENT_ITEM_TYPE -> if (cur.getInt(6) == E.TYPE_BIRTHDAY) person.uid = raw[cur.getLong(1)] ?: key
            }
        }
    }
    fun list(all: Set<String>) = JsonArray(all.map { JsonPrimitive(it) })
    return JsonArray(
        people.values.filter { it.phones.isNotEmpty() || it.emails.isNotEmpty() }.map {
            obj(
                "uid" to it.uid, "name" to it.name, "organization" to it.organization,
                "addresses" to list(it.addresses), "phones" to list(it.phones), "emails" to list(it.emails),
            )
        },
    ).toString()
}

/** How far back earlier events are asked where they were. */
private const val PLACES_BACK = 730L

/**
 * What the phone knows about places (`KnownPlaces` in the core): where earlier events were, and the
 * addresses of the contacts. Read when a sheet opens, kept nowhere.
 */
fun readPlaces(context: Context): String {
    val past = mutableListOf<JsonObject>()
    val zone = ZoneId.systemDefault()
    if (context.checkSelfPermission(Manifest.permission.READ_CALENDAR) == PackageManager.PERMISSION_GRANTED) {
        val since = LocalDate.now().minusDays(PLACES_BACK).atStartOfDay(zone).toInstant().toEpochMilli()
        context.contentResolver.query(
            Events.CONTENT_URI, arrayOf(Events.TITLE, Events.EVENT_LOCATION, Events.DTSTART),
            "${Events.EVENT_LOCATION} != '' AND ${Events.DTSTART} >= ? AND ${Events.DELETED} = 0", arrayOf("$since"), null,
        )?.use { cur ->
            while (cur.moveToNext()) {
                val title = cur.getString(0).orEmpty()
                val place = cur.getString(1).orEmpty().oneLine()
                if (title.isNotBlank() && place.isNotBlank()) {
                    past += obj("title" to title, "place" to place, "date" to Instant.ofEpochMilli(cur.getLong(2)).atZone(zone).toLocalDate())
                }
            }
        }
    }
    val contacts = mutableListOf<JsonObject>()
    if (context.checkSelfPermission(Manifest.permission.READ_CONTACTS) == PackageManager.PERMISSION_GRANTED) {
        val companies = mutableMapOf<Long, String>()
        context.contentResolver.query(
            D.CONTENT_URI, arrayOf(D.CONTACT_ID, Organization.COMPANY), "${D.MIMETYPE} = ?", arrayOf(Organization.CONTENT_ITEM_TYPE), null,
        )?.use { cur -> while (cur.moveToNext()) cur.getString(1)?.let { companies[cur.getLong(0)] = it } }
        context.contentResolver.query(
            Postal.CONTENT_URI, arrayOf(Postal.CONTACT_ID, Postal.DISPLAY_NAME, Postal.FORMATTED_ADDRESS), null, null, null,
        )?.use { cur ->
            while (cur.moveToNext()) {
                val address = cur.getString(2).orEmpty().oneLine()
                if (address.isBlank()) continue
                contacts += obj("name" to cur.getString(1).orEmpty(), "organization" to companies[cur.getLong(0)].orEmpty(), "address" to address)
            }
        }
    }
    return obj("past" to JsonArray(past), "contacts" to JsonArray(contacts)).toString()
}

/** The names in the phone's address book, to finish what is being typed. Kept nowhere. */
fun readNames(context: Context): List<String> {
    if (context.checkSelfPermission(Manifest.permission.READ_CONTACTS) != PackageManager.PERMISSION_GRANTED) return emptyList()
    val names = mutableListOf<String>()
    context.contentResolver.query(
        Contacts.CONTENT_URI, arrayOf(Contacts.DISPLAY_NAME_PRIMARY), null, null, Contacts.SORT_KEY_PRIMARY,
    )?.use { cur -> while (cur.moveToNext()) cur.getString(0)?.takeIf { it.isNotBlank() }?.let { names += it } }
    return names
}

/** An address over several lines as one: "Marktplatz 1, 12345 Musterstadt". */
private fun String.oneLine() = lineSequence().map { it.trim().trimEnd(',') }.filter { it.isNotEmpty() }.joinToString(", ")
