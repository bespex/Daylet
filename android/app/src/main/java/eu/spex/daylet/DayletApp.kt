package eu.spex.daylet

import android.app.Application
import eu.spex.daylet.core.Daylet
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File

/**
 * One core per process: the app's pages and the reminders (which also run without a page) share it,
 * so both see the same data.
 */
class DayletApp : Application() {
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

    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

    /** Hand the phone's calendars and contacts to the core, as they are now. */
    suspend fun readPhone() = withContext(Dispatchers.IO) {
        core.setPhone(readPhone(this@DayletApp))
        phoneRead = true
    }

    /** Bring the reminders up to date in the background. */
    fun remind() {
        scope.launch { Reminders.update(this@DayletApp) }
    }
}
