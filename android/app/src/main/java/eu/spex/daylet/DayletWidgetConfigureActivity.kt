package eu.spex.daylet

import android.app.Activity
import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import java.time.LocalDate

class DayletWidgetConfigureActivity : ComponentActivity() {
    private var appWidgetId = AppWidgetManager.INVALID_APPWIDGET_ID

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setResult(Activity.RESULT_CANCELED)
        appWidgetId = intent?.extras?.getInt(
            AppWidgetManager.EXTRA_APPWIDGET_ID,
            AppWidgetManager.INVALID_APPWIDGET_ID,
        ) ?: AppWidgetManager.INVALID_APPWIDGET_ID
        if (appWidgetId == AppWidgetManager.INVALID_APPWIDGET_ID) {
            finish()
            return
        }
        val widgetIds = AppWidgetManager.getInstance(this)
            .getAppWidgetIds(ComponentName(this, DayletWidgetProvider::class.java))
        if (appWidgetId !in widgetIds) {
            finish()
            return
        }

        val initial = WidgetPreferences.read(this, appWidgetId)
        setContent {
            DayletTheme {
                WidgetConfiguration(
                    initial = initial,
                    onCancel = { finish() },
                    onSave = { settings ->
                        WidgetPreferences.write(this, appWidgetId, settings)
                        DayletWidget.update(this, intArrayOf(appWidgetId))
                        setResult(
                            Activity.RESULT_OK,
                            Intent().putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, appWidgetId),
                        )
                        finish()
                    },
                )
            }
        }
    }
}

@Composable
private fun WidgetConfiguration(
    initial: WidgetSettings,
    onCancel: () -> Unit,
    onSave: (WidgetSettings) -> Unit,
) {
    var transparency by rememberSaveable { mutableIntStateOf(initial.transparency) }
    var appearance by rememberSaveable { mutableStateOf(initial.appearance) }
    var showWeekday by rememberSaveable { mutableStateOf(initial.showWeekday) }
    var showCalendarDay by rememberSaveable { mutableStateOf(initial.showCalendarDay) }
    var dateStyle by rememberSaveable { mutableStateOf(initial.dateStyle) }
    var showSunBand by rememberSaveable { mutableStateOf(initial.showSunBand) }
    val settings = WidgetSettings(transparency, appearance, showWeekday, showCalendarDay, dateStyle, showSunBand)

    Surface(color = MaterialTheme.colorScheme.background) {
        Column(
            modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(17.dp),
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                Text("Daylet-Widget", style = MaterialTheme.typography.headlineSmall)
                Text("Darstellung für dieses Widget", color = MaterialTheme.colorScheme.onSurfaceVariant)
            }

            WidgetPreview(settings)

            Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                    Text("Transparenz")
                    Text("$transparency %", color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                Slider(
                    value = transparency.toFloat(),
                    onValueChange = { transparency = it.toInt().coerceIn(0, 100) },
                    valueRange = 0f..100f,
                    steps = 99,
                )
                Text("0 % deckend · 100 % transparent", style = MaterialTheme.typography.bodySmall)
            }

            SettingsGroup("Erscheinungsbild") {
                ChoiceRow(
                    values = WidgetAppearance.entries.toList(),
                    selected = appearance,
                    label = { when (it) { WidgetAppearance.System -> "System"; WidgetAppearance.Light -> "Hell"; WidgetAppearance.Dark -> "Dunkel" } },
                    onSelect = { appearance = it },
                )
            }

            SettingsGroup("Datum") {
                ToggleSetting("Wochentag", showWeekday) { showWeekday = it }
                ToggleSetting("Kalendertag", showCalendarDay) { showCalendarDay = it }
                Spacer(Modifier.height(5.dp))
                Text("Datumsform", style = MaterialTheme.typography.labelLarge)
                ChoiceRow(
                    values = WidgetDateStyle.entries.toList(),
                    selected = dateStyle,
                    label = { if (it == WidgetDateStyle.Short) "Kurz" else "Lang" },
                    onSelect = { dateStyle = it },
                )
                Text("Das Jahr wird nie angezeigt.", style = MaterialTheme.typography.bodySmall)
            }

            SettingsGroup("Sonnenband") {
                ToggleSetting("Tageslicht und Termine anzeigen", showSunBand) { showSunBand = it }
            }

            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp, Alignment.End)) {
                androidx.compose.material3.TextButton(onClick = onCancel) { Text("Abbrechen") }
                Button(onClick = { onSave(settings) }) { Text("Übernehmen") }
            }
        }
    }
}

@Composable
private fun WidgetPreview(settings: WidgetSettings) {
    val systemDark = androidx.compose.foundation.isSystemInDarkTheme()
    val palette = when (settings.appearance) {
        WidgetAppearance.System -> if (systemDark) Venus else Sonne
        WidgetAppearance.Light -> Sonne
        WidgetAppearance.Dark -> Venus
    }
    val date = LocalDate.now()
    val weekday = if (settings.showWeekday) {
        if (settings.dateStyle == WidgetDateStyle.Short) "${Words.weekday(date.toString())}." else Words.weekdayLong(date.toString())
    } else null
    val calendarDay = if (settings.showCalendarDay) {
        if (settings.dateStyle == WidgetDateStyle.Short) "${date.dayOfMonth}. ${Words.monthShort(date.monthValue)}."
        else "${date.dayOfMonth}. ${date.month.getDisplayName(java.time.format.TextStyle.FULL, java.util.Locale.GERMAN)}"
    } else null
    val alpha = (100 - settings.transparency) / 100f
    Box(
        modifier = Modifier.fillMaxWidth().clip(RoundedCornerShape(22.dp))
            .background(if (palette.dark) Color(0xFF344043) else Color(0xFFE2D9CA)).padding(15.dp),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            Modifier.fillMaxWidth(0.94f).clip(RoundedCornerShape(18.dp))
                .background(palette.panel.copy(alpha = alpha)).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(7.dp),
        ) {
            if (weekday != null) Text(weekday, color = palette.ink2, style = MaterialTheme.typography.titleMedium)
            if (calendarDay != null) Text(calendarDay, color = palette.accentInk, style = MaterialTheme.typography.titleLarge)
            Text("09:30", color = palette.accentInk, style = MaterialTheme.typography.headlineSmall)
            Text("Zahnarzt", color = palette.ink, style = MaterialTheme.typography.titleMedium)
            Text("Unterlagen mitnehmen", color = palette.ink2, style = MaterialTheme.typography.bodyMedium)
            if (settings.showSunBand) {
                Box(Modifier.fillMaxWidth().padding(top = 4.dp).height(5.dp).clip(RoundedCornerShape(50)).background(palette.sunBrush))
                Text("Noch Platz für Sonne", color = palette.ink2, style = MaterialTheme.typography.bodySmall)
            }
            Text("+", color = palette.accentInk, style = MaterialTheme.typography.titleLarge, modifier = Modifier.align(Alignment.End))
        }
    }
}

@Composable
private fun SettingsGroup(title: String, content: @Composable () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
        Text(title, style = MaterialTheme.typography.titleSmall)
        content()
    }
}

@Composable
private fun ToggleSetting(title: String, checked: Boolean, onCheckedChange: (Boolean) -> Unit) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
        Text(title)
        Switch(checked = checked, onCheckedChange = onCheckedChange)
    }
}

@Composable
private fun <T> ChoiceRow(values: List<T>, selected: T, label: (T) -> String, onSelect: (T) -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        values.forEach { value ->
            FilterChip(selected = selected == value, onClick = { onSelect(value) }, label = { Text(label(value)) })
        }
    }
}
