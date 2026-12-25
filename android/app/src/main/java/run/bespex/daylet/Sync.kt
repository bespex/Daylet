package run.bespex.daylet

import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.util.Log
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import run.bespex.daylet.core.ChangeListener
import run.bespex.daylet.core.checkAccount
import java.time.LocalDate
import java.time.LocalTime
import java.time.format.DateTimeFormatter

// Daylet's own data together with the desktop, through two lists in the CalDAV account
// (umsetzung.md §3.3). What counts is decided in the core (`daylet_view::sync`); here are the
// account, when to sync, and what the pages say about it.

/** The account as kept on the phone; its password lies in the [SecretStore]. */
@Serializable
data class SyncLogin(val address: String, val user: String, val provider: String? = null)

/** What the desktop's code holds. */
@Serializable
data class Pairing(val address: String, val user: String, val password: String, val provider: String? = null)

/** Why it did not work (`daylet_view::problem`). */
@Serializable
data class SyncProblem(val kind: String, val detail: String = "")

@Serializable
private data class Checked(val address: String? = null, val user: String? = null, val provider: String? = null, val problem: SyncProblem? = null)

@Serializable
private data class SyncAnswer(val changed: Boolean, val waiting: Int, val problem: SyncProblem? = null)

/** [on] and [at]: the last sync that went through. */
data class SyncStatus(
    val login: SyncLogin? = null,
    val running: Boolean = false,
    val on: String? = null,
    val at: String? = null,
    val waiting: Int = 0,
    val problem: SyncProblem? = null,
)

class Sync(private val app: DayletApp) {
    private val kept = app.getSharedPreferences("sync", Context.MODE_PRIVATE)
    private val secrets = SecretStore(app)
    private val lock = Mutex()
    private var soon: Job? = null

    val status = MutableStateFlow(
        SyncStatus(
            login = kept.getString(LOGIN, null)?.let { runCatching { json.decodeFromString<SyncLogin>(it) }.getOrNull() },
            on = kept.getString(ON, null),
            at = kept.getString(AT, null),
        ),
    )

    /** Hear of the core's changes; called while it works, so only note it. */
    fun listen() {
        app.core.onChange(object : ChangeListener {
            override fun changed() = soon()
        })
    }

    /** Sync shortly: changes in quick succession go together. Should the app end before, the job does it. */
    fun soon() {
        if (status.value.login == null) return
        synchronized(this) {
            soon?.cancel()
            soon = app.scope.launch {
                SyncJob.once(app)
                delay(SETTLE)
                // from here on it is not interrupted by the next change
                app.scope.launch { run() }
            }
        }
    }

    /** The app came to the front: see what the desktop did meanwhile. */
    fun opened() {
        if (status.value.login == null) return
        SyncJob.regularly(app)
        app.scope.launch { run() }
    }

    /** One sync; whether it went through (or there is nothing to do). */
    suspend fun run(): Boolean = withContext(Dispatchers.IO) {
        lock.withLock {
            val login = status.value.login ?: return@withLock true
            status.value = status.value.copy(running = true)
            val answer = try {
                val password = runCatching { secrets.get(PASSWORD) }.getOrNull()
                if (password == null) SyncAnswer(false, status.value.waiting, SyncProblem("keyring"))
                else json.decodeFromString<SyncAnswer>(app.core.sync(login.address, login.user, password))
            } catch (e: Exception) {
                Log.w(LOG, "sync failed", e)
                SyncAnswer(true, status.value.waiting, SyncProblem("storage", e.message.orEmpty()))
            }
            // disconnected meanwhile
            if (status.value.login != login) return@withLock true
            val done = answer.problem == null
            if (done) {
                kept.edit().putString(ON, LocalDate.now().toString()).putString(AT, LocalTime.now().format(TIME)).apply()
            }
            status.value = status.value.copy(
                running = false,
                on = kept.getString(ON, null),
                at = kept.getString(AT, null),
                waiting = answer.waiting,
                problem = answer.problem,
            )
            if (done && answer.waiting == 0) SyncJob.done(app)
            if (answer.changed) {
                app.changedOutside.value++
                app.remind()
            }
            done
        }
    }

    /** Sign in, and only if that works keep the account and sync; what went wrong, or `null`. */
    suspend fun connect(typed: String, user: String, password: String, provider: String? = null): SyncProblem? =
        withContext(Dispatchers.IO) {
            val checked = json.decodeFromString<Checked>(checkAccount(typed, user, password))
            checked.problem?.let { return@withContext it }
            val login = SyncLogin(checked.address!!, checked.user!!, provider ?: checked.provider)
            // the phone's own calendars are read first: their choice stays with the phone
            if (!app.phoneRead) app.readPhone()
            try {
                app.core.prepareSync()
                lock.withLock {
                    secrets.put(PASSWORD, password)
                    kept.edit().clear().putString(LOGIN, json.encodeToString(SyncLogin.serializer(), login)).apply()
                    status.value = SyncStatus(login)
                }
            } catch (e: Exception) {
                Log.w(LOG, "account not kept", e)
                return@withContext SyncProblem("keyring")
            }
            SyncJob.regularly(app)
            run()
            null
        }

    /** Forget the account and its password; Daylet's own data stay. */
    suspend fun disconnect() = withContext(Dispatchers.IO) {
        SyncJob.stop(app)
        status.value = SyncStatus()
        lock.withLock {
            secrets.remove(PASSWORD)
            kept.edit().clear().apply()
        }
    }

    private companion object {
        const val LOG = "DayletSync"
        const val LOGIN = "login"
        const val ON = "on"
        const val AT = "at"
        const val PASSWORD = "password"
        const val SETTLE = 2_000L
        val TIME: DateTimeFormatter = DateTimeFormatter.ofPattern("HH:mm")
    }
}

/**
 * Syncs while the app is closed, only with a network: every quarter of an hour at most (Android decides
 * when), and once for a change that is still waiting.
 */
class SyncJob : JobService() {
    override fun onStartJob(params: JobParameters): Boolean {
        val app = applicationContext as DayletApp
        app.scope.launch {
            val done = app.sync.run()
            jobFinished(params, !done && params.jobId == ONCE)
        }
        return true
    }

    override fun onStopJob(params: JobParameters) = params.jobId == ONCE

    companion object {
        private const val REGULAR = 2
        private const val ONCE = 3
        private const val QUARTER = 15 * 60_000L

        private fun jobs(c: Context) = c.getSystemService(JobScheduler::class.java)

        private fun job(c: Context, id: Int) = JobInfo.Builder(id, ComponentName(c, SyncJob::class.java))
            .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
            .setPersisted(true)

        fun regularly(c: Context) {
            if (jobs(c).getPendingJob(REGULAR) == null) jobs(c).schedule(job(c, REGULAR).setPeriodic(QUARTER).build())
        }

        /** Later than the app itself tries, so it only runs if that did not work. */
        fun once(c: Context) {
            jobs(c).schedule(job(c, ONCE).setMinimumLatency(15_000).setBackoffCriteria(60_000, JobInfo.BACKOFF_POLICY_EXPONENTIAL).build())
        }

        fun done(c: Context) = jobs(c).cancel(ONCE)

        fun stop(c: Context) {
            jobs(c).cancel(REGULAR)
            jobs(c).cancel(ONCE)
        }
    }
}
