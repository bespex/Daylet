package run.bespex.daylet

import android.app.Application
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import run.bespex.daylet.core.Daylet
import run.bespex.daylet.kit.AppLog
import run.bespex.daylet.kit.CrashRecorder
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.time.LocalDate

/**
 * One core per process: the app's pages and the reminders (which also run without a page) share it,
 * so both see the same data.
 */
class DayletApp : Application() {
    private val configurationReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            DayletWidget.updateAll(context)
        }
    }

    override fun onCreate() {
        super.onCreate()
        AppLog.init(this)
        CrashRecorder.install(this)
        registerReceiver(
            configurationReceiver,
            IntentFilter(Intent.ACTION_CONFIGURATION_CHANGED),
            Context.RECEIVER_NOT_EXPORTED,
        )
        scope.launch { if (usesPhone) sync.listen() }
    }

    /** Why the stored data could not be opened; the app then runs on the example in memory. */
    var openError: String? = null
        private set

    /** Daylet's own data live in the app's files. */
    val core: Daylet by lazy {
        try {
            Daylet.open(File(filesDir, "data").absolutePath)
        } catch (e: Exception) {
            openError = e.message ?: e.toString()
            Daylet.example()
        }
    }

    /** Whether the events come from the phone (not the example in memory). */
    val usesPhone: Boolean get() = core.let { openError == null }

    /** Whether the core has the phone's events; a process woken by an alarm starts without them. */
    @Volatile
    var phoneRead = false
        private set

    /** A day further away was viewed: the events are read up to there, and a bit beyond. */
    private var earliest: LocalDate? = null
    private var latest: LocalDate? = null

    /** See [Hidden]. */
    @Volatile
    var hidden: Set<Hidden> = emptySet()

    private fun from() = listOfNotNull(LocalDate.now().minusDays(DAYS_BACK), earliest).min()
    private fun to() = listOfNotNull(LocalDate.now().plusDays(DAYS_AHEAD), latest).max()

    /** Let the next [readPhone] reach [day] and the weeks around it; whether it did not so far. */
    @Synchronized
    fun reach(day: LocalDate): Boolean {
        val (a, b) = day.minusDays(MARGIN) to day.plusDays(MARGIN)
        val further = a < from() && day < LocalDate.now() || b > to()
        if (a < from()) earliest = a
        if (b > to()) latest = b
        return further
    }

    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

    /** Daylet's own data together with the desktop. */
    val sync: Sync by lazy { Sync(this) }

    /** The last day the core has the phone's events of. */
    @Volatile
    private var readUntil: LocalDate? = null

    /** Have the phone read as far as [day], if it is not yet. */
    suspend fun readAsFarAs(day: LocalDate) {
        reach(day)
        if (readUntil?.let { it < day } != false) readPhone()
    }

    /** Hand the phone's calendars and contacts to the core, as they are now. */
    suspend fun readPhone() = withContext(Dispatchers.IO) {
        val until = to()
        core.setPhone(readPhone(this@DayletApp, from(), until, hidden))
        readUntil = until
        phoneRead = true
    }

    /** Counts what a message changed: an open page then reads its day anew. */
    val changedOutside = MutableStateFlow(0)

    /** Bring the reminders up to date in the background. */
    fun remind() {
        scope.launch { Reminders.update(this@DayletApp) }
    }

    private companion object {
        const val MARGIN = 45L
    }
}
