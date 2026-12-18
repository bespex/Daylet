package eu.spex.daylet

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// The sub-views of the menu (app-beschreibung.md §8) and the search. Verbindungen shows the phone's
// calendars to choose from (the CalDAV account for Daylet's own list follows); Einstellungen is a
// placeholder until the theme comes; Typen & Katalog works.

/** "nur hier" or "alle Geräte": where a setting applies. */
@Composable
private fun Scope(shared: Boolean) {
    val p = dl
    Text(
        if (shared) "alle Geräte" else "nur hier",
        fontSize = 11.sp,
        fontWeight = FontWeight.SemiBold,
        color = if (shared) p.accentInk else p.ink3,
        modifier = Modifier
            .clip(RoundedCornerShape(50))
            .background(if (shared) p.accentSoft else p.bg)
            .border(1.dp, if (shared) p.accentSoft else p.line, RoundedCornerShape(50))
            .padding(horizontal = 8.dp, vertical = 2.dp),
    )
}

@Composable
private fun Section(title: String, shared: Boolean, body: @Composable () -> Unit) {
    val p = dl
    Row(Modifier.fillMaxWidth().padding(top = 18.dp, bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(
            title.uppercase(),
            style = TextStyle(fontSize = 12.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.2.sp, color = p.ink2),
            modifier = Modifier.weight(1f),
        )
        Scope(shared)
    }
    body()
}

@Composable
private fun Body(text: String, quiet: Boolean = false) {
    val p = dl
    Text(text, fontSize = 15.sp, color = if (quiet) p.ink3 else p.ink, lineHeight = 21.sp)
}

@Composable
fun ConnectionsPage(model: DayletModel) {
    val p = dl
    LaunchedEffect(Unit) { model.loadCalendars() }
    val calendars = model.calendars?.calendars.orEmpty()
    LazyColumn(Modifier.fillMaxSize().padding(horizontal = 16.dp), contentPadding = PaddingValues(bottom = 48.dp)) {
        item {
            HorizontalDivider(color = p.line)
            Section("Termine und Geburtstage", shared = false) {
                when {
                    !model.usesPhone -> Body("Daylets Daten ließen sich nicht öffnen: Daylet zeigt Beispieldaten.")
                    model.access == false -> {
                        Body("Daylet darf Kalender und Kontakte des Handys noch nicht lesen.")
                        Spacer(Modifier.height(12.dp))
                        Fill("Zugriff erlauben", LocalAskAccess.current)
                    }
                    else -> Body(
                        "Aus den Kalendern und Kontakten des Handys, etwa von DAVx⁵ abgeglichen. Daylet liest " +
                            "nur und ändert dort nichts.",
                    )
                }
            }
            Section("Daylet-Liste", shared = false) {
                Body("Der Abgleich mit dem Desktop über CalDAV folgt. Bis dahin bleibt alles auf dem Handy.", quiet = true)
            }
        }
        item {
            Section("Kalender, die zählen", shared = true) {
                if (calendars.isEmpty()) Body("Keine Kalender gefunden.", quiet = true)
            }
        }
        items(calendars, key = { it.address }) { c ->
            CalendarRow(c) { model.choose(c.address, !c.chosen) }
        }
    }
}

/** One calendar with its colour, name and account, and whether it counts. */
@Composable
private fun CalendarRow(c: PhoneCalendar, onToggle: () -> Unit) {
    val p = dl
    Row(Modifier.fillMaxWidth().heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
        Check(c.chosen, c.name, onToggle)
        Box(
            Modifier
                .padding(end = 10.dp)
                .size(10.dp)
                .clip(RoundedCornerShape(50))
                .background(c.color?.let { Color(it.toInt()) } ?: p.ink3),
        )
        Column(Modifier.weight(1f).padding(vertical = 4.dp)) {
            Text(c.name, fontSize = 15.sp, color = if (c.chosen) p.ink else p.ink3)
            if (c.account.isNotEmpty()) Text(c.account, fontSize = 12.sp, color = p.ink3)
        }
    }
}

@Composable
fun SettingsPage() {
    Column(Modifier.fillMaxSize().padding(horizontal = 16.dp)) {
        HorizontalDivider(color = dl.line)
        Section("Darstellung", shared = false) {
            Body("Hell und dunkel folgen dem System. Das Farbthema folgt.", quiet = true)
        }
        Section("Anzeige", shared = true) {
            Body("Sonne zählt von 7 bis 22 Uhr.")
        }
    }
}

@Composable
fun SearchPage() {
    val p = dl
    var query by remember { mutableStateOf("") }
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }
    Column(Modifier.fillMaxSize().padding(horizontal = 16.dp)) {
        BasicTextField(
            query,
            { query = it },
            singleLine = true,
            textStyle = TextStyle(fontSize = 16.sp, color = p.ink),
            cursorBrush = SolidColor(p.accent),
            modifier = Modifier.fillMaxWidth().focusRequester(focus),
            decorationBox = { inner ->
                Box(
                    Modifier
                        .clip(RoundedCornerShape(12.dp))
                        .background(p.raised)
                        .border(1.dp, p.line, RoundedCornerShape(12.dp))
                        .padding(horizontal = 14.dp, vertical = 13.dp),
                ) {
                    if (query.isEmpty()) Text("Vorbereitungen, Termine oder Typen …", fontSize = 16.sp, color = p.ink3)
                    inner()
                }
            },
        )
        Spacer(Modifier.height(16.dp))
        Body("Die Suche kommt mit dem nächsten Schritt im Kern.", quiet = true)
    }
}

/** Own types (lead per mark, remove, add) and the catalog to take over. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun TypesPage(model: DayletModel) {
    val p = dl
    val types = model.types ?: return
    LazyColumn(
        Modifier.fillMaxSize().imePadding(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 96.dp),
    ) {
        item { HorizontalDivider(color = p.line) }
        item { ZoneTitle("Deine Typen", "${types.own.size}") }
        items(types.own, key = { it.id }) { t ->
            Column(Modifier.fillMaxWidth().padding(vertical = 8.dp)) {
                Text(t.name, fontSize = 16.sp, fontWeight = FontWeight.SemiBold, color = p.ink)
                Text("Erkennung: ${t.cues.joinToString(", ")}", fontSize = 13.sp, color = p.ink2)
                Spacer(Modifier.height(6.dp))
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    t.preparations.forEachIndexed { i, prep ->
                        Mark(prep, onLead = { model.cycleLead(t.id, i) }, onRemove = { model.removePrep(t.id, i) })
                    }
                }
                Spacer(Modifier.height(4.dp))
                var adding by remember(t.id) { mutableStateOf(false) }
                if (adding) {
                    InlineAdd("Vorbereitung ergänzen …") { model.addPrep(t.id, it); adding = false }
                } else {
                    Quiet("+ Vorbereitung ergänzen", "Vorbereitung zu ${t.name} ergänzen", { adding = true }, color = p.ink3)
                }
            }
            HorizontalDivider(color = p.line)
        }
        item { ZoneTitle("Katalog", "${types.catalog.size} verfügbar") }
        if (types.catalog.isEmpty()) {
            item { Body("Alle Katalog-Typen übernommen.", quiet = true) }
        }
        items(types.catalog, key = { it.id }) { t ->
            Column(Modifier.fillMaxWidth().padding(vertical = 8.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(t.name, fontSize = 16.sp, fontWeight = FontWeight.SemiBold, color = p.ink)
                        Text(t.cues.joinToString(", "), fontSize = 13.sp, color = p.ink2)
                    }
                    Fill("Übernehmen", { model.copyType(t.id) })
                }
                Spacer(Modifier.height(6.dp))
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    for (prep in t.preparations) Mark(prep)
                }
            }
        }
    }
}

/** One preparation of a type: its name, the lead (tap for the next step), × to remove. */
@Composable
private fun Mark(prep: TypePrep, onLead: (() -> Unit)? = null, onRemove: (() -> Unit)? = null) {
    val p = dl
    Row(
        Modifier
            .clip(RoundedCornerShape(10.dp))
            .background(p.panel)
            .heightIn(min = 36.dp)
            .padding(start = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(prep.title, fontSize = 14.sp, color = p.ink)
        val set = prep.lead != Lead.SameDay
        if (onLead != null || set) {
            Text(
                Words.lead(prep.lead),
                fontSize = 12.sp,
                color = if (set) p.accentInk else p.ink3,
                modifier = Modifier
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(enabled = onLead != null, role = Role.Button) { onLead?.invoke() }
                    .semantics { contentDescription = "Vorlauf: ${Words.lead(prep.lead)}, ändern" }
                    .padding(horizontal = 8.dp, vertical = 8.dp),
            )
        }
        if (onRemove != null) {
            Text(
                "×",
                fontSize = 16.sp,
                color = p.ink3,
                modifier = Modifier
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(role = Role.Button, onClick = onRemove)
                    .semantics { contentDescription = "${prep.title} entfernen" }
                    .padding(horizontal = 10.dp, vertical = 6.dp),
            )
        } else {
            Spacer(Modifier.padding(end = 4.dp))
        }
    }
}
