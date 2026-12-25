package run.bespex.daylet

import android.Manifest
import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.drawable.Icon
import android.net.Uri
import android.provider.CalendarContract
import android.util.Log
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import java.time.Duration
import java.time.Instant
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.ZoneId

// Reminders of appointments (benachrichtigungen.md). What is shown when is the core's business
// (`daylet_core::notify`); here are the alarm for the next one, the messages and what wakes Daylet:
// the alarm, a change in the calendar, a restart, another clock or time zone.

/** The way to a place in the map app; a link (video call) is no place to drive to. */
fun routeTo(place: String): Intent? =
    if (place.isBlank() || "://" in place) null
    else Intent(Intent.ACTION_VIEW, Uri.parse("geo:0,0?q=" + Uri.encode(place)))

/** A preparation still open, as a message names it (`OpenDto`). */
@Serializable
data class OpenPrep(val id: String, val title: String, val event: String, val date: String, val mayWait: Boolean)

/** One message as the core hands it over (`NoticeDto`); [evening]: about all that is open today, without an event. */
@Serializable
data class NoticeMessage(
    val id: String,
    val tag: String,
    val fresh: Boolean,
    val evening: Boolean = false,
    val uid: String,
    val date: String,
    val title: String,
    val slot: Slot? = null,
    val birthday: Boolean = false,
    val place: String = "",
    val open: List<OpenPrep> = emptyList(),
    val until: String,
)

@Serializable
private data class Notifications(val now: String, val next: String? = null, val notices: List<NoticeMessage>)

fun mayNotify(context: Context) =
    context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED &&
        context.getSystemService(NotificationManager::class.java).areNotificationsEnabled()

object Reminders {
    const val ALARM = "run.bespex.daylet.ALARM"
    const val LATER = "run.bespex.daylet.LATER"
    const val DONE = "run.bespex.daylet.DONE"
    const val TOMORROW = "run.bespex.daylet.TOMORROW"
    const val EXTRA_ID = "id"
    const val EXTRA_TAG = "tag"
    const val EXTRA_DATE = "date"
    const val EXTRA_UID = "uid"

    /** Appointments with a time: they must be noticed. */
    private const val CHANNEL_EVENTS = "events"

    /** All-day events and birthdays: a hint for the day. */
    private const val CHANNEL_DAYS = "days"

    /** What is still open in the evening. */
    private const val CHANNEL_OPEN = "open"
    private const val ONE = 1
    private const val TAG_TEST = "test"
    private const val LOG = "DayletReminders"

    /** Look again after a day at the latest, should a change in the calendar have gone unnoticed. */
    private val AT_LATEST = Duration.ofHours(24)
    private val RETRY = Duration.ofMinutes(15)

    private val lock = Mutex()

    private fun manager(c: Context) = c.getSystemService(NotificationManager::class.java)

    fun channels(c: Context) {
        manager(c).createNotificationChannels(
            listOf(
                NotificationChannel(CHANNEL_EVENTS, "Termine mit Uhrzeit", NotificationManager.IMPORTANCE_HIGH),
                NotificationChannel(CHANNEL_DAYS, "Ganztägige Termine und Geburtstage", NotificationManager.IMPORTANCE_DEFAULT),
                NotificationChannel(CHANNEL_OPEN, "Offene Vorbereitungen", NotificationManager.IMPORTANCE_DEFAULT),
            ),
        )
    }

    /** Show what is due, take away what is over or moved, set the alarm for the next one. */
    suspend fun update(app: DayletApp, reread: Boolean = false) = withContext(Dispatchers.IO) {
        lock.withLock {
            try {
                if (app.usesPhone) show(app, reread)
            } catch (e: Exception) {
                Log.w(LOG, "update failed", e)
                wake(app, Instant.now() + RETRY, exact = false)
            }
        }
        DayletWidget.updateAll(app)
    }

    /** *Später*. */
    suspend fun later(app: DayletApp, id: String, tag: String) {
        withContext(Dispatchers.IO) {
            try {
                if (!app.phoneRead) app.readPhone()
                app.core.snooze(id)
            } catch (e: Exception) {
                Log.w(LOG, "snooze failed", e)
            }
            manager(app).cancel(tag, ONE)
        }
        update(app)
    }

    /** *Erledigt* and *Morgen*: the message then says what is left, or goes. */
    suspend fun settle(app: DayletApp, id: String, done: Boolean) {
        withContext(Dispatchers.IO) {
            try {
                if (done) app.core.finishPreparation(id) else app.core.putOffPreparation(id)
            } catch (e: Exception) {
                // removed meanwhile: the update takes it out of the message
                Log.w(LOG, "preparation not changed", e)
            }
        }
        app.changedOutside.value++
        update(app)
    }

    private suspend fun show(app: DayletApp, reread: Boolean) {
        if (reread || !app.phoneRead) app.readPhone()
        val n = json.decodeFromString<Notifications>(app.core.notifications())
        val nm = manager(app)
        if (mayNotify(app)) {
            channels(app)
            val standing = nm.activeNotifications.mapNotNull { it.tag }.toSet() - TAG_TEST
            (standing - n.notices.map { it.tag }.toSet()).forEach { nm.cancel(it, ONE) }
            for (m in n.notices) {
                if (m.fresh || m.tag in standing) nm.notify(m.tag, ONE, message(app, m))
            }
        }
        app.core.notified(n.now, n.notices.map { it.id })
        CalendarWatch.start(app)

        val latest = Instant.now() + AT_LATEST
        val next = n.next?.let { instant(it) }
        if (next != null && next < latest) wake(app, next, exact = true) else wake(app, latest, exact = false)
    }

    private fun instant(local: String): Instant = LocalDateTime.parse(local).atZone(ZoneId.systemDefault()).toInstant()

    private fun wake(c: Context, at: Instant, exact: Boolean) {
        val alarms = c.getSystemService(AlarmManager::class.java)
        val pending = PendingIntent.getBroadcast(
            c, 0, Intent(c, ReminderReceiver::class.java).setAction(ALARM),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        if (exact && alarms.canScheduleExactAlarms()) {
            alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at.toEpochMilli(), pending)
        } else {
            alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at.toEpochMilli(), pending)
        }
    }

    private fun message(c: Context, m: NoticeMessage): Notification {
        val today = LocalDate.now().toString()
        val text = Words.noticeText(m, today)
        val channel = when {
            m.evening -> CHANNEL_OPEN
            m.slot != null -> CHANNEL_EVENTS
            else -> CHANNEL_DAYS
        }
        fun builder() = Notification.Builder(c, channel)
            .setSmallIcon(R.drawable.ic_notify)
            .setColor(c.getColor(R.color.daylet))
            .setCategory(if (m.evening) Notification.CATEGORY_REMINDER else Notification.CATEGORY_EVENT)
            .setOnlyAlertOnce(!m.fresh)
            .setShowWhen(m.slot != null)
            .also { b -> m.slot?.let { b.setWhen(instant("${m.date}T${it.start}").toEpochMilli()) } }

        val b = builder()
            .setContentTitle(Words.noticeTitle(m))
            .setContentText(text)
            .setContentIntent(openDay(c, m.date, m.uid.ifEmpty { null }))
            .setAutoCancel(true)
            .setTimeoutAfter(Duration.between(Instant.now(), instant(m.until)).toMillis().coerceAtLeast(1))
            .setVisibility(Notification.VISIBILITY_PRIVATE)
            .setPublicVersion(builder().setContentTitle(Words.noticePublic(m)).build())
        if (m.evening) {
            b.setStyle(Notification.BigTextStyle().bigText(m.open.joinToString("\n") { Words.openPrep(it, today) }))
        } else if (m.open.isNotEmpty()) {
            b.setStyle(Notification.BigTextStyle().bigText("$text\nNoch offen: ${m.open.joinToString(", ") { it.title }}"))
        }
        // with several it would be unclear which one is meant
        m.open.singleOrNull()?.let { p ->
            b.addAction(action(c, "Erledigt", prepIntent(c, DONE, p.id)))
            if (m.evening && p.mayWait) b.addAction(action(c, "Morgen", prepIntent(c, TOMORROW, p.id)))
        }
        if (!m.birthday && !m.evening) {
            val later = Intent(c, ReminderReceiver::class.java).setAction(LATER).setData(unique(m.id))
                .putExtra(EXTRA_ID, m.id).putExtra(EXTRA_TAG, m.tag)
            b.addAction(action(c, "Später", PendingIntent.getBroadcast(c, 0, later, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)))
        }
        routeTo(m.place)?.let { route ->
            b.addAction(action(c, "Route", PendingIntent.getActivity(c, 0, route, PendingIntent.FLAG_IMMUTABLE)))
        }
        return b.build()
    }

    private fun prepIntent(c: Context, what: String, id: String): PendingIntent = PendingIntent.getBroadcast(
        c, 0,
        Intent(c, ReminderReceiver::class.java).setAction(what).setData(unique(id)).putExtra(EXTRA_ID, id),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
    )

    private fun action(c: Context, label: String, intent: PendingIntent) =
        Notification.Action.Builder(Icon.createWithResource(c, R.drawable.ic_notify), label, intent).build()

    /** Makes the intents of two messages different; extras do not count for that. */
    private fun unique(id: String): Uri = Uri.fromParts("daylet", id, null)

    /** Opens the day of the event with the event in view. */
    private fun openDay(c: Context, date: String, uid: String?): PendingIntent = PendingIntent.getActivity(
        c, 0,
        Intent(c, MainActivity::class.java)
            .setData(unique("$date/${uid.orEmpty()}"))
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            .putExtra(EXTRA_DATE, date)
            .putExtra(EXTRA_UID, uid),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
    )

    /** *Testmeldung senden*. */
    fun test(c: Context) {
        channels(c)
        manager(c).notify(
            TAG_TEST, ONE,
            Notification.Builder(c, CHANNEL_EVENTS)
                .setSmallIcon(R.drawable.ic_notify)
                .setColor(c.getColor(R.color.daylet))
                .setContentTitle("Daylet")
                .setContentText("So meldet sich Daylet vor einem Termin.")
                .setContentIntent(openDay(c, LocalDate.now().toString(), null))
                .setAutoCancel(true)
                .build(),
        )
    }
}

/** The alarm, the buttons of the messages and what the system tells: restart, update of the app, clock, time zone. */
class ReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val app = context.applicationContext as DayletApp
        val done = goAsync()
        app.scope.launch {
            try {
                val id = intent.getStringExtra(Reminders.EXTRA_ID)
                val tag = intent.getStringExtra(Reminders.EXTRA_TAG)
                if (intent.action == Reminders.LATER && id != null && tag != null) {
                    Reminders.later(app, id, tag)
                } else if (intent.action == Reminders.DONE && id != null) {
                    Reminders.settle(app, id, done = true)
                } else if (intent.action == Reminders.TOMORROW && id != null) {
                    Reminders.settle(app, id, done = false)
                } else {
                    // moved or cancelled since the alarm was set? The calendar knows.
                    Reminders.update(app, reread = true)
                }
            } finally {
                done.finish()
            }
        }
    }
}

/** Wakes Daylet when something changes in the phone's calendars, also while the app is closed. */
class CalendarWatch : JobService() {
    override fun onStartJob(params: JobParameters): Boolean {
        val app = applicationContext as DayletApp
        app.scope.launch {
            Reminders.update(app, reread = true)
            // a job for changes runs once: wait for the next one
            schedule(app)
            jobFinished(params, false)
        }
        return true
    }

    override fun onStopJob(params: JobParameters) = false

    companion object {
        private const val JOB = 1

        fun start(c: Context) {
            if (c.getSystemService(JobScheduler::class.java).getPendingJob(JOB) == null) schedule(c)
        }

        private fun schedule(c: Context) {
            c.getSystemService(JobScheduler::class.java).schedule(
                JobInfo.Builder(JOB, ComponentName(c, CalendarWatch::class.java))
                    .addTriggerContentUri(
                        JobInfo.TriggerContentUri(CalendarContract.CONTENT_URI, JobInfo.TriggerContentUri.FLAG_NOTIFY_FOR_DESCENDANTS),
                    )
                    .setTriggerContentUpdateDelay(2_000)
                    .setTriggerContentMaxDelay(20_000)
                    .build(),
            )
        }
    }
}
