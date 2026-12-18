package eu.spex.daylet

import android.Manifest
import android.content.ContentUris
import android.content.Context
import android.content.pm.PackageManager
import android.provider.CalendarContract.Calendars as C
import android.provider.CalendarContract.Instances as I
import android.provider.ContactsContract.CommonDataKinds.Event as E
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

/** The permissions Daylet asks for: reading only, it never writes into calendars or contacts. */
val phonePermissions = arrayOf(Manifest.permission.READ_CALENDAR, Manifest.permission.READ_CONTACTS)

fun hasPhoneAccess(context: Context) = phonePermissions.all {
    context.checkSelfPermission(it) == PackageManager.PERMISSION_GRANTED
}

/** Account types of DAVx⁵: there the address of the collection and the vCard UID are known. */
private const val DAVX5_CALENDARS = "bitfire.at.davdroid"
private const val DAVX5_CONTACTS = "at.bitfire.davdroid.address_book"

/** How far back and ahead the events are read, from today. */
private const val DAYS_BACK = 14L
private const val DAYS_AHEAD = 120L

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

/** Reads calendars, the occurrences of their events around today and the birthdays. */
fun readPhone(context: Context, today: LocalDate = LocalDate.now()): String {
    val from = today.minusDays(DAYS_BACK)
    val to = today.plusDays(DAYS_AHEAD)
    val calendars = readCalendars(context)
    val events = if (context.checkSelfPermission(Manifest.permission.READ_CALENDAR) == PackageManager.PERMISSION_GRANTED) {
        readEvents(context, from, to, calendars.mapValues { it.value.address })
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

private data class Calendar(val address: String, val name: String, val account: String, val color: Int?)

private fun readCalendars(context: Context): Map<Long, Calendar> {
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

private fun readEvents(context: Context, from: LocalDate, to: LocalDate, addresses: Map<Long, String>): List<JsonObject> {
    val zone = ZoneId.systemDefault()
    val begin = from.atStartOfDay(zone).toInstant().toEpochMilli()
    val end = to.plusDays(1).atStartOfDay(zone).toInstant().toEpochMilli()
    val uri = I.CONTENT_URI.buildUpon().also {
        ContentUris.appendId(it, begin)
        ContentUris.appendId(it, end)
    }.build()
    val projection = arrayOf(I.BEGIN, I.END, I.ALL_DAY, I.TITLE, I.CALENDAR_ID, I.UID_2445, I.STATUS)
    val result = mutableListOf<JsonObject>()
    context.contentResolver.query(uri, projection, null, null, "${I.BEGIN} ASC")?.use { cur ->
        while (cur.moveToNext()) {
            if (!cur.isNull(6) && cur.getInt(6) == I.STATUS_CANCELED) continue
            val calendar = addresses[cur.getLong(4)] ?: continue
            val allDay = cur.getInt(2) == 1
            val title = cur.getString(3).orEmpty()
            val uid = cur.getString(5).orEmpty()
            if (allDay) {
                // all-day events are kept in UTC midnights
                val day = Instant.ofEpochMilli(cur.getLong(0)).atZone(ZoneOffset.UTC).toLocalDate()
                result += obj("uid" to uid, "calendar" to calendar, "title" to title, "date" to day, "allDay" to true)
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
                )
            }
        }
    }
    return result
}

private fun readBirthdays(context: Context): List<JsonObject> {
    if (context.checkSelfPermission(Manifest.permission.READ_CONTACTS) != PackageManager.PERMISSION_GRANTED) {
        return emptyList()
    }
    val resolver = context.contentResolver
    // the vCard UID of contacts from DAVx⁵ (RawContacts.SYNC1)
    val raw = mutableMapOf<Long, String>()
    resolver.query(Raw.CONTENT_URI, arrayOf(Raw._ID, Raw.ACCOUNT_TYPE, Raw.SYNC1), "${Raw.ACCOUNT_TYPE} = ?", arrayOf(DAVX5_CONTACTS), null)
        ?.use { cur ->
            while (cur.moveToNext()) {
                cur.getString(2)?.takeIf { it.isNotBlank() }?.let { raw[cur.getLong(0)] = it }
            }
        }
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
