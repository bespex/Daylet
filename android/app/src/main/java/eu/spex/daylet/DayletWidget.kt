package eu.spex.daylet

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.widget.RemoteViews
import android.util.Log
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable

/** A small projection of the core's existing day JSON for the widget host. */
@Serializable
private data class WidgetDay(
    val date: String,
    val agenda: List<AgendaEntry>,
    val due: List<DueEntry>,
    val ahead: List<AheadGroup>,
)

private sealed interface WidgetSnapshot {
    data class Ready(val day: WidgetDay) : WidgetSnapshot
    data class Unavailable(val message: String) : WidgetSnapshot
}

/** Reads the same core view as the app and serializes refreshes of its shared native core. */
private object WidgetData {
    private val lock = Mutex()

    suspend fun read(app: DayletApp): WidgetSnapshot = withContext(Dispatchers.IO) {
        lock.withLock {
            if (!app.usesPhone) return@withLock WidgetSnapshot.Unavailable("Daylet-Daten nicht verfügbar")
            if (!hasPhoneAccess(app)) return@withLock WidgetSnapshot.Unavailable("Kalenderzugriff in Daylet erlauben")
            try {
                app.readPhone()
                val value = json.decodeFromString<WidgetDay>(app.core.day(null))
                WidgetSnapshot.Ready(value)
            } catch (e: Exception) {
                Log.w("DayletWidget", "Could not read the day", e)
                WidgetSnapshot.Unavailable("Tagesdaten gerade nicht verfügbar")
            }
        }
    }
}

/** Android's home-screen entry point. Per-instance rendering is added in the responsive layout step. */
class DayletWidgetProvider : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        DayletWidget.update(this, context, ids)
    }

    override fun onAppWidgetOptionsChanged(
        context: Context,
        manager: AppWidgetManager,
        appWidgetId: Int,
        newOptions: android.os.Bundle,
    ) {
        DayletWidget.update(this, context, intArrayOf(appWidgetId))
    }
}

internal object DayletWidget {
    private const val LOG = "DayletWidget"

    fun updateAll(context: Context) {
        val manager = AppWidgetManager.getInstance(context)
        val ids = manager.getAppWidgetIds(ComponentName(context, DayletWidgetProvider::class.java))
        if (ids.isNotEmpty()) update(context, ids)
    }

    fun update(provider: AppWidgetProvider, context: Context, ids: IntArray) {
        update(context, ids, provider.goAsync())
    }

    fun update(context: Context, ids: IntArray) {
        update(context, ids, null)
    }

    private fun update(
        context: Context,
        ids: IntArray,
        pendingResult: android.content.BroadcastReceiver.PendingResult?,
    ) {
        if (ids.isEmpty()) {
            pendingResult?.finish()
            return
        }
        val receiver = context.applicationContext as DayletApp
        receiver.scope.launch(Dispatchers.IO) {
            try {
                val snapshot = WidgetData.read(receiver)
                val manager = AppWidgetManager.getInstance(context)
                for (id in ids) manager.updateAppWidget(id, views(context, snapshot))
            } catch (e: Exception) {
                Log.w(LOG, "Could not update widget", e)
            } finally {
                pendingResult?.finish()
            }
        }
    }

    private fun views(context: Context, snapshot: WidgetSnapshot): RemoteViews {
        val views = RemoteViews(context.packageName, R.layout.daylet_widget)
        val (headline, detail) = when (snapshot) {
            is WidgetSnapshot.Unavailable -> "Daylet" to snapshot.message
            is WidgetSnapshot.Ready -> {
                val day = snapshot.day
                val next = day.agenda.firstOrNull { !it.past }
                val due = day.due.firstOrNull { !it.done }
                val ahead = day.ahead.firstOrNull()
                val headline = next?.title ?: due?.event ?: ahead?.title ?: "Heute bleibt Zeit"
                val detail = when {
                    next != null -> next.slot?.start?.let(Words::clock)?.let { "Heute um $it" } ?: "Heute"
                    due != null -> "${due.title} · ${Words.dayAndMonth(due.eventDate, day.date)}"
                    ahead != null -> "${ahead.date} · ${ahead.preparations.firstOrNull { !it.done }?.title ?: "Vorbereitung offen"}"
                    else -> "Freier Tag"
                }
                headline to detail
            }
        }
        views.setTextViewText(R.id.widget_title, headline)
        views.setTextViewText(R.id.widget_detail, detail)
        views.setOnClickPendingIntent(R.id.widget_root, openApp(context))
        return views
    }

    private fun openApp(context: Context): PendingIntent {
        val intent = Intent(context, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        return PendingIntent.getActivity(
            context,
            0,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }
}
