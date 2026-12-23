package run.bespex.daylet

import android.content.Context
import android.content.Intent
import android.widget.RemoteViews
import android.widget.RemoteViewsService
import android.text.SpannableString
import android.text.style.StrikethroughSpan
import android.text.Spanned
import android.text.style.StyleSpan
import android.text.style.ForegroundColorSpan
import android.graphics.Typeface
import org.json.JSONArray
import androidx.compose.ui.graphics.toArgb

internal data class WidgetTallItem(val kind: String, val text: String, val done: Boolean = false)

internal object WidgetTallRows {
    private const val FILE = "daylet_widget_tall_rows"

    fun write(context: Context, widgetId: Int, json: String) {
        context.getSharedPreferences(FILE, Context.MODE_PRIVATE).edit().putString(widgetId.toString(), json).apply()
    }

    fun read(context: Context, widgetId: Int): String =
        context.getSharedPreferences(FILE, Context.MODE_PRIVATE).getString(widgetId.toString(), "[]").orEmpty()

    fun delete(context: Context, widgetId: Int) {
        context.getSharedPreferences(FILE, Context.MODE_PRIVATE).edit().remove(widgetId.toString()).apply()
    }
}

/** Supplies the scrollable detail rows supported by Android's RemoteViews collection widgets. */
class DayletWidgetListService : RemoteViewsService() {
    override fun onGetViewFactory(intent: Intent): RemoteViewsFactory = DayletWidgetListFactory(applicationContext, intent)
}

private class DayletWidgetListFactory(
    private val context: Context,
    private val sourceIntent: Intent,
) : RemoteViewsService.RemoteViewsFactory {
    private var rows: List<WidgetTallItem> = emptyList()
    private var palette: Palette = Sonne

    override fun onCreate() = readRows()
    override fun onDataSetChanged() = readRows()
    override fun onDestroy() { rows = emptyList() }
    override fun getCount() = rows.size
    override fun getViewAt(position: Int): RemoteViews? {
        val item = rows.getOrNull(position) ?: return null
        val view = RemoteViews(context.packageName, R.layout.daylet_widget_tall_row)
        val text = when (item.kind) {
            "preparation" -> SpannableString("—  ${item.text}").apply {
                if (item.done) setSpan(StrikethroughSpan(), 3, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
            else -> item.text
        }
        view.setTextViewText(R.id.widget_tall_row_text, text)
        when (item.kind) {
            "date" -> {
                view.setTextColor(R.id.widget_tall_row_text, palette.ink2.toArgb())
                view.setTextViewTextSize(R.id.widget_tall_row_text, android.util.TypedValue.COMPLEX_UNIT_SP, 12f)
                val heading = SpannableString(item.text)
                heading.setSpan(StyleSpan(Typeface.BOLD), 0, heading.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                val prefixEnd = item.text.indexOf(" · ").let { if (it < 0) item.text.length else it }
                if (prefixEnd > 0) heading.setSpan(
                    ForegroundColorSpan(palette.accentInk.toArgb()),
                    0,
                    prefixEnd,
                    Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
                )
                view.setTextViewText(R.id.widget_tall_row_text, heading)
            }
            "event" -> {
                view.setTextColor(R.id.widget_tall_row_text, palette.ink.toArgb())
                view.setTextViewTextSize(R.id.widget_tall_row_text, android.util.TypedValue.COMPLEX_UNIT_SP, 16f)
            }
            else -> {
                view.setTextColor(R.id.widget_tall_row_text, palette.ink2.toArgb())
                view.setTextViewTextSize(R.id.widget_tall_row_text, android.util.TypedValue.COMPLEX_UNIT_SP, 12f)
            }
        }
        return view
    }
    override fun getLoadingView(): RemoteViews? = null
    override fun getViewTypeCount() = 1
    override fun getItemId(position: Int) = position.toLong()
    override fun hasStableIds() = true

    private fun readRows() {
        rows = runCatching {
            val widgetId = sourceIntent.getIntExtra(android.appwidget.AppWidgetManager.EXTRA_APPWIDGET_ID, -1)
            val json = JSONArray(WidgetTallRows.read(context, widgetId))
            (0 until json.length()).map { index ->
                val row = json.getJSONObject(index)
                WidgetTallItem(row.getString("kind"), row.getString("text"), row.optBoolean("done"))
            }
        }.getOrDefault(emptyList())
        val widgetId = sourceIntent.getIntExtra(android.appwidget.AppWidgetManager.EXTRA_APPWIDGET_ID, -1)
        val appearance = WidgetPreferences.read(context, widgetId).appearance
        palette = when (appearance) {
            WidgetAppearance.Light -> Sonne
            WidgetAppearance.Dark -> Venus
            WidgetAppearance.System -> if (context.resources.configuration.uiMode and android.content.res.Configuration.UI_MODE_NIGHT_MASK == android.content.res.Configuration.UI_MODE_NIGHT_YES) Venus else Sonne
        }
    }
}
