package eu.spex.daylet

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.content.res.Configuration
import android.graphics.Typeface
import android.text.TextPaint
import android.util.SizeF
import android.util.TypedValue
import android.util.Log
import android.view.Gravity
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.style.ForegroundColorSpan
import android.text.style.RelativeSizeSpan
import android.text.style.StrikethroughSpan
import android.text.style.StyleSpan
import android.widget.RemoteViews
import androidx.compose.ui.graphics.toArgb
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import java.time.LocalDate

private enum class WidgetSize { One, Compact, Wide, Tall }

private data class WidgetPrep(val id: String, val title: String, val done: Boolean)

private data class WidgetFuture(
    val uid: String,
    val date: String,
    val title: String,
    val away: Boolean,
    val preparations: List<WidgetPrep>,
)

private sealed interface WidgetSnapshot {
    data class Ready(val day: Day) : WidgetSnapshot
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
                WidgetSnapshot.Ready(json.decodeFromString<Day>(app.core.day(null)))
            } catch (e: Exception) {
                Log.w("DayletWidget", "Could not read the day", e)
                WidgetSnapshot.Unavailable("Tagesdaten gerade nicht verfügbar")
            }
        }
    }
}

/** Android's home-screen entry point. */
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

    override fun onDeleted(context: Context, appWidgetIds: IntArray) {
        appWidgetIds.forEach { WidgetPreferences.delete(context, it) }
    }
}

internal object DayletWidget {
    private const val LOG = "DayletWidget"
    const val EXTRA_NEW_EVENT = "eu.spex.daylet.widget.NEW_EVENT"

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
        val app = context.applicationContext as DayletApp
        app.scope.launch(Dispatchers.IO) {
            try {
                val snapshot = WidgetData.read(app)
                val manager = AppWidgetManager.getInstance(context)
                for (id in ids) {
                    val options = manager.getAppWidgetOptions(id)
                    manager.updateAppWidget(id, views(context, id, options, snapshot))
                }
            } catch (e: Exception) {
                Log.w(LOG, "Could not update widget", e)
            } finally {
                pendingResult?.finish()
            }
        }
    }

    private fun views(context: Context, id: Int, options: android.os.Bundle, snapshot: WidgetSnapshot): RemoteViews {
        val sizes = options.getParcelableArrayList(AppWidgetManager.OPTION_APPWIDGET_SIZES, SizeF::class.java)
        if (!sizes.isNullOrEmpty()) {
            return RemoteViews(sizes.distinct().associateWith { available ->
                viewForSize(context, id, available.width.toInt(), available.height.toInt(), snapshot)
            })
        }

        val portrait = context.resources.configuration.orientation == Configuration.ORIENTATION_PORTRAIT
        val width = options.getInt(
            if (portrait) AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH else AppWidgetManager.OPTION_APPWIDGET_MAX_WIDTH,
        )
        val height = options.getInt(
            if (portrait) AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT else AppWidgetManager.OPTION_APPWIDGET_MIN_HEIGHT,
        )
        return viewForSize(context, id, width, height, snapshot)
    }

    private fun viewForSize(
        context: Context,
        id: Int,
        width: Int,
        height: Int,
        snapshot: WidgetSnapshot,
    ): RemoteViews {
        val size = size(width, height)
        val settings = WidgetPreferences.read(context, id)
        val views = RemoteViews(context.packageName, R.layout.daylet_widget)
        listOf(R.id.widget_one, R.id.widget_compact, R.id.widget_wide, R.id.widget_tall).forEach {
            views.setViewVisibility(it, android.view.View.GONE)
        }
        val visible = when (size) {
            WidgetSize.One -> R.id.widget_one
            WidgetSize.Compact -> R.id.widget_compact
            WidgetSize.Wide -> R.id.widget_wide
            WidgetSize.Tall -> R.id.widget_tall
        }
        views.setViewVisibility(visible, android.view.View.VISIBLE)
        val palette = when (settings.appearance) {
            WidgetAppearance.Light -> Sonne
            WidgetAppearance.Dark -> Venus
            WidgetAppearance.System -> if (context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES) Venus else Sonne
        }
        views.setInt(R.id.widget_surface, "setColorFilter", palette.panel.toArgb())
        views.setInt(R.id.widget_surface, "setImageAlpha", ((100 - settings.transparency) * 255 / 100).coerceIn(0, 255))
        views.setTextColor(R.id.widget_one_title, palette.ink.toArgb())
        views.setTextColor(R.id.widget_one_detail, palette.ink2.toArgb())
        views.setTextColor(R.id.widget_compact_time, palette.accentInk.toArgb())
        views.setTextColor(R.id.widget_compact_title, palette.ink.toArgb())
        views.setTextColor(R.id.widget_compact_detail, palette.ink2.toArgb())
        views.setTextColor(R.id.widget_wide_weekday, palette.ink2.toArgb())
        views.setTextColor(R.id.widget_wide_date, palette.accentInk.toArgb())
        views.setTextColor(R.id.widget_wide_time, palette.accentInk.toArgb())
        views.setTextColor(R.id.widget_wide_title, palette.ink.toArgb())
        views.setTextColor(R.id.widget_wide_detail, palette.ink2.toArgb())
        views.setTextColor(R.id.widget_tall_today_label, palette.accentInk.toArgb())
        views.setTextColor(R.id.widget_tall_today, palette.ink.toArgb())
        views.setTextColor(R.id.widget_tall_tomorrow_label, palette.ink2.toArgb())
        views.setTextColor(R.id.widget_tall_tomorrow_title, palette.ink.toArgb())
        views.setTextColor(R.id.widget_tall_tomorrow_detail, palette.ink2.toArgb())
        views.setTextColor(R.id.widget_tall_later_label, palette.ink2.toArgb())
        views.setTextColor(R.id.widget_tall_later_title, palette.ink.toArgb())
        views.setTextColor(R.id.widget_tall_later_detail, palette.ink2.toArgb())
        views.setTextColor(R.id.widget_plus, palette.accentInk.toArgb())
        views.setTextColor(R.id.widget_plus_compact, palette.accentInk.toArgb())
        views.setTextColor(R.id.widget_plus_wide, palette.accentInk.toArgb())
        views.setTextColor(R.id.widget_plus_tall, palette.accentInk.toArgb())
        views.setInt(R.id.widget_wide_separator, "setBackgroundColor", palette.lineStrong.toArgb())
        views.setInt(R.id.widget_tall_separator_one, "setBackgroundColor", palette.line.toArgb())
        views.setInt(R.id.widget_tall_separator_two, "setBackgroundColor", palette.line.toArgb())
        val wideDateStyle = wideDateStyle(settings, width)
        views.setTextViewTextSize(R.id.widget_wide_weekday, TypedValue.COMPLEX_UNIT_SP, if (wideDateStyle == WidgetDateStyle.Long) 18f else 20f)
        views.setTextViewTextSize(R.id.widget_wide_date, TypedValue.COMPLEX_UNIT_SP, if (wideDateStyle == WidgetDateStyle.Long) 20f else 22f)
        views.setViewVisibility(R.id.widget_wide_sun_group, android.view.View.GONE)
        views.setViewVisibility(R.id.widget_tall_sun_group, android.view.View.GONE)
        if (size == WidgetSize.Wide) setWideDate(views, LocalDate.now().toString(), settings, wideDateStyle)

        when (snapshot) {
            is WidgetSnapshot.Unavailable -> unavailable(views, size, snapshot.message)
            is WidgetSnapshot.Ready -> render(context, id, views, settings, snapshot.day, palette, width, size)
        }

        views.setOnClickPendingIntent(R.id.widget_root, openDay(context, id, LocalDate.now().toString(), null))
        views.setOnClickPendingIntent(R.id.widget_plus, newEvent(context, id))
        views.setOnClickPendingIntent(R.id.widget_plus_compact, newEvent(context, id))
        views.setOnClickPendingIntent(R.id.widget_plus_wide, newEvent(context, id))
        views.setOnClickPendingIntent(R.id.widget_plus_tall, newEvent(context, id))
        return views
    }

    private fun size(width: Int, height: Int): WidgetSize {
        return when {
            height >= 220 -> WidgetSize.Tall
            width >= 140 && height >= 90 -> WidgetSize.Wide
            width >= 100 -> WidgetSize.Compact
            else -> WidgetSize.One
        }
    }

    private fun render(
        context: Context,
        id: Int,
        views: RemoteViews,
        settings: WidgetSettings,
        day: Day,
        palette: Palette,
        width: Int,
        size: WidgetSize,
    ) {
        val future = futureGroups(day)
        val nextEvent = day.agenda.firstOrNull { !it.past && !it.paused }
        val due = day.due.firstOrNull { !it.done }
        val nextAhead = future.firstOrNull { it.preparations.any { prep -> !prep.done } }
        val heading = nextEvent?.title ?: due?.event ?: nextAhead?.title ?: "Ein freier Tag"
        val preparation = due?.takeIf { it.eventDate != day.date }
            ?: nextAhead?.preparations?.firstOrNull { !it.done }?.let {
                DueEntry(it.id, nextAhead.uid, it.title, it.done, nextAhead.title, nextAhead.date, false)
            }
        val time = nextEvent?.slot?.start?.let(::widgetClock)
        val openPreparationCount = day.due.count { !it.done }
        val subline = when {
            openPreparationCount > 0 -> "$openPreparationCount Vorbereitung${if (openPreparationCount == 1) "" else "en"} offen"
            settings.showSunBand -> ""
            else -> Words.phrase(day.sun.phrase, true).ifBlank { "Heute bleibt Zeit" }
        }

        views.setTextViewText(R.id.widget_one_title, if (nextEvent != null) time ?: heading else heading)
        views.setTextViewText(R.id.widget_one_detail, if (nextEvent != null) heading else subline)
        views.setTextViewText(R.id.widget_compact_title, heading)
        views.setTextViewText(R.id.widget_compact_detail, subline)
        views.setTextViewText(R.id.widget_compact_time, time.orEmpty())
        views.setViewVisibility(R.id.widget_compact_time, if (time == null) android.view.View.GONE else android.view.View.VISIBLE)

        setWideDate(views, day.date, settings, wideDateStyle(settings, width))
        views.setTextViewText(R.id.widget_wide_title, heading)
        views.setTextViewText(R.id.widget_wide_detail, subline)
        views.setTextViewText(R.id.widget_wide_time, time.orEmpty())
        views.setViewVisibility(R.id.widget_wide_time, if (time == null) android.view.View.GONE else android.view.View.VISIBLE)
        if (settings.showSunBand && size == WidgetSize.Wide) {
            views.setViewVisibility(R.id.widget_wide_sun_group, android.view.View.VISIBLE)
            val dateWidth = dateColumnWidth(context, day.date, settings, wideDateStyle(settings, width)).toInt()
            renderSunBand(
                views, day, palette, (width - 16 - 12 - 23 - 44 - dateWidth).coerceAtLeast(80),
                R.id.widget_wide_sun_bar, R.id.widget_wide_sun_base,
                listOf(R.id.widget_wide_sun_busy_1, R.id.widget_wide_sun_busy_2, R.id.widget_wide_sun_busy_3, R.id.widget_wide_sun_busy_4),
                R.id.widget_wide_sun_veil, R.id.widget_wide_sun_now, R.id.widget_wide_sun_phrase,
            )
        }
        if (nextEvent != null) {
            views.setOnClickPendingIntent(R.id.widget_wide_title, openDay(context, id, day.date, nextEvent.uid))
        }

        renderTall(context, id, views, settings, day, future, palette, width)
    }

    private fun renderTall(
        context: Context,
        id: Int,
        views: RemoteViews,
        settings: WidgetSettings,
        day: Day,
        future: List<WidgetFuture>,
        palette: Palette,
        width: Int,
    ) {
        val todayText = SpannableStringBuilder()
        val todayPreparations = SpannableStringBuilder()
        fun appendEvent(event: AgendaEntry) {
            if (todayText.isNotEmpty()) todayText.append('\n')
            event.slot?.start?.let {
                val start = todayText.length
                todayText.append(widgetClock(it))
                todayText.setSpan(ForegroundColorSpan(palette.accentInk.toArgb()), start, todayText.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                todayText.setSpan(StyleSpan(Typeface.BOLD), start, todayText.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                todayText.setSpan(RelativeSizeSpan(1.18f), start, todayText.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                todayText.append(" · ")
            }
            todayText.append(event.title)
            day.due.filter { it.uid == event.uid && it.eventDate == day.date }.forEach { preparation ->
                if (todayPreparations.isNotEmpty()) todayPreparations.append('\n')
                val start = todayPreparations.length
                todayPreparations.append("—  ").append(preparation.title)
                if (preparation.done) todayPreparations.setSpan(
                    StrikethroughSpan(), start, todayPreparations.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
                )
            }
        }
        day.agenda.filter { !it.past && !it.paused }.take(2).forEach(::appendEvent)
        day.due.filter { it.eventDate == day.date && day.agenda.none { event -> event.uid == it.uid } }.forEach {
            if (todayText.isNotEmpty()) todayText.append('\n')
            todayText.append(it.event)
            if (todayPreparations.isNotEmpty()) todayPreparations.append('\n')
            val start = todayPreparations.length
            todayPreparations.append("—  ").append(it.title)
            if (it.done) todayPreparations.setSpan(StrikethroughSpan(), start, todayPreparations.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        }
        if (todayText.isEmpty()) todayText.append(Words.phrase(day.sun.phrase, true).ifBlank { "Heute bleibt Zeit" })

        val tomorrow = LocalDate.parse(day.date).plusDays(1).toString()
        val preparationGroups = future.filter { it.preparations.isNotEmpty() }
        val tomorrowGroup = preparationGroups.firstOrNull { it.date == tomorrow }
        val laterGroup = preparationGroups.firstOrNull { it.date != tomorrow }
        val todayDate = listOfNotNull(
            Words.weekdayLong(day.date).takeIf { settings.showWeekday },
            calendarDay(day.date, settings.dateStyle).takeIf { settings.showCalendarDay },
        ).joinToString(", ")
        val todayLabel = SpannableStringBuilder("HEUTE")
        if (todayDate.isNotBlank()) {
            todayLabel.append(" · ")
            val dateStart = todayLabel.length
            todayLabel.append(todayDate)
            todayLabel.setSpan(RelativeSizeSpan(1.08f), dateStart, todayLabel.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        }
        views.setTextViewText(R.id.widget_tall_today_label, todayLabel)
        views.setTextViewText(R.id.widget_tall_today, todayText)
        views.setTextViewText(R.id.widget_tall_today_preparations, todayPreparations)
        views.setViewVisibility(R.id.widget_tall_today_preparations, if (todayPreparations.isNotEmpty()) android.view.View.VISIBLE else android.view.View.GONE)
        if (settings.showSunBand) {
            views.setViewVisibility(R.id.widget_tall_sun_group, android.view.View.VISIBLE)
            renderSunBand(
                views, day, palette, (width - 28).coerceAtLeast(80),
                R.id.widget_tall_sun_bar, R.id.widget_tall_sun_base,
                listOf(R.id.widget_tall_sun_busy_1, R.id.widget_tall_sun_busy_2, R.id.widget_tall_sun_busy_3, R.id.widget_tall_sun_busy_4),
                R.id.widget_tall_sun_veil, R.id.widget_tall_sun_now, R.id.widget_tall_sun_phrase,
            )
        }
        fillFuture(views, settings, tomorrowGroup, R.id.widget_tall_tomorrow_label, R.id.widget_tall_tomorrow_title, R.id.widget_tall_tomorrow_detail, "MORGEN")
        fillFuture(views, settings, laterGroup, R.id.widget_tall_later_label, R.id.widget_tall_later_title, R.id.widget_tall_later_detail, "ALS NÄCHSTES")
        views.setViewVisibility(R.id.widget_tall_tomorrow_block, if (tomorrowGroup == null) android.view.View.GONE else android.view.View.VISIBLE)
        views.setViewVisibility(R.id.widget_tall_later_block, if (laterGroup == null) android.view.View.GONE else android.view.View.VISIBLE)
        tomorrowGroup?.let { views.setOnClickPendingIntent(R.id.widget_tall_tomorrow_block, openDay(context, id, it.date, it.uid)) }
        laterGroup?.let { views.setOnClickPendingIntent(R.id.widget_tall_later_block, openDay(context, id, it.date, it.uid)) }
    }

    private fun renderSunBand(
        views: RemoteViews,
        day: Day,
        palette: Palette,
        widthDp: Int,
        barId: Int,
        baseId: Int,
        busyIds: List<Int>,
        veilId: Int,
        nowId: Int,
        phraseId: Int,
    ) {
        val sun = day.sun
        val span = (sun.frameEnd - sun.frameStart).coerceAtLeast(1)
        views.setViewLayoutWidth(barId, widthDp.toFloat(), TypedValue.COMPLEX_UNIT_DIP)
        views.setInt(baseId, "setBackgroundColor", palette.accent.toArgb())
        busyIds.forEachIndexed { index, viewId ->
            val busy = sun.busy.getOrNull(index)
            if (busy == null || busy.size < 2) {
                views.setViewVisibility(viewId, android.view.View.GONE)
            } else {
                val start = (busy[0] - sun.frameStart).coerceIn(0, span)
                val end = (busy[1] - sun.frameStart).coerceIn(start, span)
                views.setViewLayoutWidth(viewId, (widthDp * (end - start).toFloat() / span).coerceAtLeast(2f), TypedValue.COMPLEX_UNIT_DIP)
                views.setViewLayoutMargin(viewId, Gravity.LEFT, widthDp * start.toFloat() / span, TypedValue.COMPLEX_UNIT_DIP)
                views.setInt(viewId, "setBackgroundColor", palette.busy.toArgb())
                views.setViewVisibility(viewId, android.view.View.VISIBLE)
            }
        }
        views.setInt(veilId, "setBackgroundColor", palette.shadow.copy(alpha = palette.veil).toArgb())
        views.setViewVisibility(veilId, if (day.open > 0) android.view.View.VISIBLE else android.view.View.GONE)
        val current = java.time.LocalTime.now()
        val now = current.hour * 60 + current.minute
        if (now in sun.frameStart until sun.frameEnd) {
            views.setViewLayoutMargin(nowId, Gravity.LEFT, widthDp * (now - sun.frameStart).toFloat() / span, TypedValue.COMPLEX_UNIT_DIP)
            views.setInt(nowId, "setBackgroundColor", palette.ink.toArgb())
            views.setViewVisibility(nowId, android.view.View.VISIBLE)
        } else {
            views.setViewVisibility(nowId, android.view.View.GONE)
        }
        val phrase = shortSunPhrase(sun.phrase)
        val shadow = if (day.open > 0) " · ${Words.shadowShort(day.open)}" else ""
        views.setTextViewText(phraseId, phrase + shadow)
        views.setTextColor(phraseId, palette.ink2.toArgb())
    }

    private fun shortSunPhrase(phrase: Phrase): String = when (phrase) {
        Phrase.WholeDay -> "Ganzer Tag frei"
        Phrase.MostlyFree -> "Viel freie Zeit"
        is Phrase.FreeFrom -> "Frei ab ${Words.clock(phrase.from)} Uhr"
        is Phrase.FreeUntil -> "Frei bis ${Words.clock(phrase.until)} Uhr"
        is Phrase.FreeBetween -> "Frei ${Words.clock(phrase.from)}–${Words.clock(phrase.until)}"
        Phrase.Busy -> "Heute gut gefüllt"
        Phrase.DayOver -> "Tag fast vorbei"
    }

    private fun fillFuture(
        views: RemoteViews,
        settings: WidgetSettings,
        group: WidgetFuture?,
        labelId: Int,
        titleId: Int,
        detailId: Int,
        fallbackLabel: String,
    ) {
        if (group == null) return
        val parts = dateParts(group.date, settings)
        val label = listOfNotNull(
            fallbackLabel,
            "UNTERWEGS".takeIf { group.away },
            parts.takeIf { it.isNotEmpty() }?.joinToString(", "),
        ).joinToString(" · ")
        views.setTextViewText(labelId, label)
        views.setViewVisibility(titleId, android.view.View.GONE)
        val details = SpannableStringBuilder()
        group.preparations.forEach { preparation ->
            if (details.isNotEmpty()) details.append('\n')
            val start = details.length
            details.append("—  ").append(preparation.title)
            if (preparation.done) details.setSpan(StrikethroughSpan(), start, details.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        }
        views.setTextViewText(detailId, details)
    }

    private fun dateParts(date: String, settings: WidgetSettings): List<String> = listOfNotNull(
        weekday(date, settings.dateStyle).takeIf { settings.showWeekday },
        calendarDay(date, settings.dateStyle).takeIf { settings.showCalendarDay },
    )

    private fun setWideDate(views: RemoteViews, date: String, settings: WidgetSettings, style: WidgetDateStyle) {
        val weekday = weekday(date, style).takeIf { settings.showWeekday }
        // The compact 4×2 layout follows a calendar tile: weekday above the day number.
        val calendarDay = Dates.parse(date).dayOfMonth.toString().takeIf { settings.showCalendarDay }
        views.setTextViewText(R.id.widget_wide_weekday, weekday.orEmpty())
        views.setTextViewText(R.id.widget_wide_date, calendarDay.orEmpty())
        views.setViewVisibility(R.id.widget_wide_weekday, if (weekday == null) android.view.View.GONE else android.view.View.VISIBLE)
        views.setViewVisibility(R.id.widget_wide_date, if (calendarDay == null) android.view.View.GONE else android.view.View.VISIBLE)
        val hasDate = weekday != null || calendarDay != null
        views.setViewVisibility(R.id.widget_wide_date_group, if (hasDate) android.view.View.VISIBLE else android.view.View.GONE)
        views.setViewVisibility(R.id.widget_wide_separator, if (hasDate) android.view.View.VISIBLE else android.view.View.GONE)
    }

    private fun wideDateStyle(settings: WidgetSettings, width: Int) =
        if (settings.dateStyle == WidgetDateStyle.Long && width < 420) WidgetDateStyle.Short else settings.dateStyle

    private fun dateColumnWidth(context: Context, date: String, settings: WidgetSettings, style: WidgetDateStyle): Float {
        val density = context.resources.displayMetrics.density
        val scaledDensity = density * context.resources.configuration.fontScale
        val weekday = weekday(date, style).takeIf { settings.showWeekday }
        val calendarDay = Dates.parse(date).dayOfMonth.toString().takeIf { settings.showCalendarDay }
        val weekdayPaint = TextPaint().apply {
            textSize = (if (style == WidgetDateStyle.Long) 18f else 20f) * scaledDensity
            typeface = Typeface.create("sans-serif", Typeface.NORMAL)
        }
        val datePaint = TextPaint().apply {
            textSize = (if (style == WidgetDateStyle.Long) 20f else 22f) * scaledDensity
            typeface = Typeface.create("sans-serif", Typeface.BOLD)
        }
        val textWidth = maxOf(
            weekday?.let(weekdayPaint::measureText) ?: 0f,
            calendarDay?.let(datePaint::measureText) ?: 0f,
        )
        return (textWidth / density + 5f).coerceAtLeast(1f)
    }

    private fun weekday(date: String, style: WidgetDateStyle) =
        if (style == WidgetDateStyle.Short) Words.weekday(date) else Words.weekdayLong(date)

    private fun widgetClock(hhmm: String) = hhmm.take(5)

    private fun calendarDay(date: String, style: WidgetDateStyle): String {
        val value = Dates.parse(date)
        return if (style == WidgetDateStyle.Short) {
            "${value.dayOfMonth}. ${Words.monthShort(value.monthValue)}."
        } else {
            "${value.dayOfMonth}. ${Words.monthLong(date)}"
        }
    }

    private fun futureGroups(day: Day): List<WidgetFuture> {
        val groups = linkedMapOf<Pair<String, String>, WidgetFuture>()
        for (ahead in day.ahead) {
            groups[ahead.uid to ahead.date] = WidgetFuture(
                ahead.uid,
                ahead.date,
                ahead.title,
                ahead.away,
                ahead.preparations.map { WidgetPrep(it.id, it.title, it.done) },
            )
        }
        for (due in day.due.filter { it.eventDate > day.date }) {
            val key = due.uid to due.eventDate
            val existing = groups[key]
            val prep = WidgetPrep(due.id, due.title, due.done)
            groups[key] = if (existing == null) {
                WidgetFuture(due.uid, due.eventDate, due.event, false, listOf(prep))
            } else if (existing.preparations.none { it.id == prep.id }) {
                existing.copy(preparations = existing.preparations + prep)
            } else existing
        }
        return groups.values.sortedBy { it.date }
    }

    private fun unavailable(views: RemoteViews, size: WidgetSize, message: String) {
        val titleId = when (size) {
            WidgetSize.One -> R.id.widget_one_title
            WidgetSize.Compact -> R.id.widget_compact_title
            WidgetSize.Wide -> R.id.widget_wide_title
            WidgetSize.Tall -> R.id.widget_tall_today_label
        }
        val detailId = when (size) {
            WidgetSize.One -> R.id.widget_one_detail
            WidgetSize.Compact -> R.id.widget_compact_detail
            WidgetSize.Wide -> R.id.widget_wide_detail
            WidgetSize.Tall -> R.id.widget_tall_today
        }
        views.setTextViewText(titleId, "Daylet")
        views.setTextViewText(detailId, message)
        if (size == WidgetSize.Tall) {
            views.setViewVisibility(R.id.widget_tall_tomorrow_block, android.view.View.GONE)
            views.setViewVisibility(R.id.widget_tall_later_block, android.view.View.GONE)
        }
    }

    private fun openDay(context: Context, id: Int, date: String, uid: String?): PendingIntent {
        val intent = Intent(context, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
            putExtra(Reminders.EXTRA_DATE, date)
            uid?.let { putExtra(Reminders.EXTRA_UID, it) }
            data = Uri.parse("daylet-widget://$id/day/$date/${uid.orEmpty()}")
        }
        return PendingIntent.getActivity(
            context,
            id * 31 + (uid?.hashCode() ?: 0),
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    private fun newEvent(context: Context, id: Int): PendingIntent {
        val intent = Intent(context, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
            putExtra(EXTRA_NEW_EVENT, true)
            data = Uri.parse("daylet-widget://$id/new")
        }
        return PendingIntent.getActivity(
            context,
            id * 31 + 1,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }
}
