package run.bespex.daylet

import android.content.Context

enum class WidgetAppearance { System, Light, Dark }
enum class WidgetDateStyle { Short, Long }

data class WidgetSettings(
    val transparency: Int = 12,
    val appearance: WidgetAppearance = WidgetAppearance.System,
    val showWeekday: Boolean = true,
    val showCalendarDay: Boolean = true,
    val dateStyle: WidgetDateStyle = WidgetDateStyle.Short,
    val showSunBand: Boolean = true,
)

/** Values are keyed by AppWidgetId so each home-screen instance can be configured independently. */
object WidgetPreferences {
    private const val FILE = "daylet_widget_preferences"

    fun read(context: Context, appWidgetId: Int): WidgetSettings {
        val preferences = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)
        val prefix = "$appWidgetId."
        return WidgetSettings(
            transparency = preferences.getInt(prefix + "transparency", 12).coerceIn(0, 100),
            appearance = preferences.getString(prefix + "appearance", null)
                ?.let { runCatching { WidgetAppearance.valueOf(it) }.getOrNull() }
                ?: WidgetAppearance.System,
            showWeekday = preferences.getBoolean(prefix + "weekday", true),
            showCalendarDay = preferences.getBoolean(prefix + "calendar_day", true),
            dateStyle = preferences.getString(prefix + "date_style", null)
                ?.let { runCatching { WidgetDateStyle.valueOf(it) }.getOrNull() }
                ?: WidgetDateStyle.Short,
            showSunBand = preferences.getBoolean(prefix + "sun_band", true),
        )
    }

    fun write(context: Context, appWidgetId: Int, settings: WidgetSettings) {
        val prefix = "$appWidgetId."
        context.getSharedPreferences(FILE, Context.MODE_PRIVATE).edit()
            .putInt(prefix + "transparency", settings.transparency.coerceIn(0, 100))
            .putString(prefix + "appearance", settings.appearance.name)
            .putBoolean(prefix + "weekday", settings.showWeekday)
            .putBoolean(prefix + "calendar_day", settings.showCalendarDay)
            .putString(prefix + "date_style", settings.dateStyle.name)
            .putBoolean(prefix + "sun_band", settings.showSunBand)
            .apply()
    }

    fun delete(context: Context, appWidgetId: Int) {
        val preferences = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)
        val prefix = "$appWidgetId."
        preferences.edit().also { editor ->
            preferences.all.keys.filter { it.startsWith(prefix) }.forEach(editor::remove)
        }.apply()
    }
}
