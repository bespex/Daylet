package run.bespex.daylet

import run.bespex.daylet.kit.formWidth

import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import java.util.Locale
import java.time.LocalDate
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.runtime.DisposableEffect
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.ui.platform.LocalContext
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.OutlinedTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.rememberScrollState
import android.provider.Settings
import android.net.Uri
import android.content.Intent
import android.app.TimePickerDialog
import android.app.ActivityManager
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
import androidx.compose.foundation.layout.width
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

// What the bottom bar leads to (app-beschreibung.md §8), and the search. Einstellungen is an overview
// of its parts: Verbindungen with the phone's calendars to choose from and the sync with the desktop
// (SyncPage.kt), Benachrichtigungen, Darstellung (the theme follows). Typen & Katalog works.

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
    LazyColumn(Modifier.formWidth().fillMaxSize().padding(horizontal = 16.dp), contentPadding = PaddingValues(bottom = 24.dp)) {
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
                        "Aus den Kalendern und Kontakten des Handys, etwa von DAVx⁵ abgeglichen. Geändert wird " +
                            "dort nur, was du in Daylet bearbeitest.",
                    )
                }
            }
            if (model.usesPhone) Section("Abgleich mit dem Desktop", shared = false) { SyncSection() }
        }
        item {
            Section("Kalender, die zählen", shared = true) {
                if (calendars.isEmpty()) Body("Keine Kalender gefunden.", quiet = true)
            }
        }
        model.calendars?.takeIf { it.birthdays > 0 }?.let { c ->
            item {
                Row(Modifier.fillMaxWidth().heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
                    Check(c.showBirthdays, "Geburtstage aus Kontakten") { model.chooseBirthdays(!c.showBirthdays) }
                    Text("Geburtstage aus Kontakten", fontSize = 15.sp, color = if (c.showBirthdays) dl.ink else dl.ink3)
                }
            }
        }
        items(calendars, key = { it.address }) { c ->
            CalendarRow(c) { model.choose(c.address, !c.chosen) }
        }
        if (calendars.isNotEmpty()) {
            item {
                Section("Pausieren, wenn ich frei habe", shared = true) {
                    Body(
                        "Termine mit Uhrzeit aus diesen Kalendern nehmen dann keine Sonne und erinnern nicht. " +
                            "Sie bleiben blass stehen.",
                        quiet = true,
                    )
                }
            }
            items(calendars.filter { it.chosen }, key = { "p" + it.address }) { c ->
                CalendarRow(c, on = c.paused) { model.pause(c.address, !c.paused) }
            }
        }
    }
}

/** One calendar with its colour, name and account, and whether it is chosen: to count, or to rest. */
@Composable
private fun CalendarRow(c: PhoneCalendar, on: Boolean = c.chosen, onToggle: () -> Unit) {
    val p = dl
    Row(Modifier.fillMaxWidth().heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
        Check(on, c.name, onToggle = onToggle)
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

/**
 * Settings as in Maillet: an overview of the parts, each with a line of how it stands now; a tap opens
 * its page, whose logo leads back.
 */
@Composable
fun SettingsPage(model: DayletModel) {
    val context = LocalContext.current
    LaunchedEffect(Unit) { model.loadCalendars(); model.loadNotify() }
    PageColumn {
        HorizontalDivider(color = dl.line)
        val calendars = model.calendars?.calendars.orEmpty()
        val blocked = model.usesPhone && model.access == false
        Part(
            Icons.Link, "Verbindungen",
            when {
                !model.usesPhone -> "Beispieldaten"
                blocked -> "Kein Zugriff auf Kalender und Kontakte"
                else -> Words.calendars(calendars.count { it.chosen }, calendars.size)
            },
            warn = blocked,
        ) { model.page = Page.Connections }
        model.notify?.let { n ->
            if (!model.usesPhone) return@let
            val silent = n.enabled && !model.mayNotify
            Part(
                Icons.Bell, "Benachrichtigungen",
                when {
                    !n.enabled -> "aus"
                    silent -> "Von Android nicht erlaubt"
                    n.timed == null -> "an, für Termine keine"
                    else -> "Termine ${Words.before(n.timed)}"
                },
                warn = silent,
            ) { model.page = Page.Notify }
        }
        Part(Icons.Contrast, "Darstellung", "Hell und dunkel wie das System") { model.page = Page.Display }
        val version = remember { run.bespex.daylet.kit.Diagnostics.versionLabel(context) }
        var copied by remember { mutableStateOf(false) }
        Text("Über & Diagnose", fontSize = 13.sp, color = dl.ink3, modifier = Modifier.padding(top = 24.dp))
        Text("Version $version", fontSize = 15.sp, color = dl.ink, modifier = Modifier.padding(top = 4.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.padding(top = 12.dp)) {
            val buildReport = {
                val extras = listOf(
                    "Source" to if (model.usesPhone) "phone" else "example",
                    "CalendarAccess" to (model.access?.toString() ?: "unknown"),
                )
                run.bespex.daylet.kit.Diagnostics.formatReport(context, "Daylet", extras)
            }
            Text(
                if (copied) "✓ Kopiert" else "Diagnose kopieren",
                fontSize = 14.sp,
                color = dl.accentInk,
                modifier = Modifier
                    .clickable(role = Role.Button) {
                        run.bespex.daylet.kit.Diagnostics.copyToClipboard(context, "Daylet diagnostics", buildReport())
                        copied = true
                    }
                    .padding(vertical = 8.dp, horizontal = 4.dp),
            )
            Text(
                "Teilen",
                fontSize = 14.sp,
                color = dl.accentInk,
                modifier = Modifier
                    .clickable(role = Role.Button) {
                        val intent = run.bespex.daylet.kit.Diagnostics.shareIntent("Daylet diagnostics", buildReport())
                        runCatching { context.startActivity(android.content.Intent.createChooser(intent, null)) }
                    }
                    .padding(vertical = 8.dp, horizontal = 4.dp),
            )
            Text(
                "Problem melden",
                fontSize = 14.sp,
                color = dl.accentInk,
                modifier = Modifier
                    .clickable(role = Role.Button) {
                        val uri = android.net.Uri.parse("https://github.com/bespex/Daylet/issues/new?template=bug_report.yml")
                        runCatching { context.startActivity(android.content.Intent(android.content.Intent.ACTION_VIEW, uri)) }
                    }
                    .padding(vertical = 8.dp, horizontal = 4.dp),
            )
        }
        Text(
            "Der Diagnose-Block enthält Version, Android-Infos und aktuelle Fehler – keine Passwörter, Termine oder Kontakte.",
            fontSize = 12.sp,
            color = dl.ink3,
            modifier = Modifier.padding(top = 4.dp),
        )
    }
}

/** A part in the overview: its sign, its name, how it stands now, and ">" because it opens a page. */
@Composable
private fun Part(icon: String, title: String, summary: String, warn: Boolean = false, onClick: () -> Unit) {
    val p = dl
    Row(
        Modifier.fillMaxWidth().clickable(role = Role.Button, onClick = onClick).heightIn(min = 64.dp).padding(vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        LineIcon(icon, Modifier.width(40.dp), size = 22.dp, color = if (warn) p.accentInk else p.ink3)
        Column(Modifier.weight(1f)) {
            Text(title, fontSize = 16.sp, color = p.ink)
            Text(summary, fontSize = 13.sp, color = if (warn) p.accentInk else p.ink3, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        LineIcon(Icons.Next, Modifier.padding(start = 8.dp), size = 18.dp)
    }
    HorizontalDivider(Modifier.padding(start = 40.dp), color = p.line)
}

@Composable
private fun PageColumn(content: @Composable () -> Unit) {
    // no wider than a form (kit `BREITE-FENSTER.md`, rule 13), also on a wide window
    Column(Modifier.formWidth().fillMaxSize().verticalScroll(rememberScrollState()).padding(start = 16.dp, end = 16.dp, bottom = 24.dp)) { content() }
}

@Composable
fun NotifyPage(model: DayletModel) {
    LaunchedEffect(Unit) { model.loadNotify() }
    PageColumn {
        HorizontalDivider(color = dl.line)
        model.notify?.let { NotifySection(model, it) }
    }
}

@Composable
fun DisplayPage() {
    PageColumn {
        HorizontalDivider(color = dl.line)
        Section("Hell oder dunkel", shared = false) {
            Body("Folgt dem System. Das Farbthema folgt.", quiet = true)
        }
        Section("Anzeige", shared = true) {
            Body("Sonne zählt von 7 bis 22 Uhr.")
        }
    }
}

/** The steps to choose from before an appointment, in minutes; `null` is none. */
private val STEPS = listOf(null, 0, 5, 10, 15, 30, 60, 120, 1440)

/** *Benachrichtigungen* (benachrichtigungen.md §3): on or off here, the general times for all devices. */
@Composable
private fun NotifySection(model: DayletModel, n: NotifySettings) {
    val context = LocalContext.current
    val settings = LocalNotifySettings.current
    Section("Dieses Handy", shared = false) {
        Setting("Auf diesem Handy erinnern", if (n.enabled) "an" else "aus") { model.notifyHere(!n.enabled) }
        if (n.enabled && !model.mayNotify) {
            Body("Android lässt Daylet noch keine Meldungen zeigen.")
            Spacer(Modifier.height(10.dp))
            Fill("Erlauben", settings)
        }
        if (n.enabled && model.mayNotify) {
            if (context.getSystemService(ActivityManager::class.java).isBackgroundRestricted) {
                Body("Das Handy hält Daylet im Hintergrund an. Erinnerungen können ausfallen.")
                Spacer(Modifier.height(10.dp))
                Fill("App-Einstellungen öffnen", {
                    context.startActivity(
                        Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null)),
                    )
                })
            }
            Setting("Ton, Vibration, Sperrbildschirm", "›", onClick = settings)
            Setting("Testmeldung senden", "›") { Reminders.test(context) }
            Spacer(Modifier.height(4.dp))
            Body("Erinnert deine bisherige Kalender-App weiter, kommt alles doppelt. Schalte es dort ab.", quiet = true)
        }
    }
    if (!n.enabled) return
    Section("Erinnerungen", shared = true) {
        Choice("Termine mit Uhrzeit", Words.before(n.timed), STEPS, { Words.before(it) }) { model.changeNotify(n.copy(timed = it)) }
        DayRuleRows("Ganztägige Termine", n.allDay) { model.changeNotify(n.copy(allDay = it)) }
        DayRuleRows("Geburtstage", n.birthday) { model.changeNotify(n.copy(birthday = it)) }
        Spacer(Modifier.height(4.dp))
        Body("Steht am Termin selbst eine Erinnerung, gilt diese.", quiet = true)
        Setting("Abends, was heute noch offen ist", if (n.open.on) "an" else "aus") {
            model.changeNotify(n.copy(open = n.open.copy(on = !n.open.on)))
        }
        if (n.open.on) TimeSetting(n.open.at) { model.changeNotify(n.copy(open = n.open.copy(at = it))) }
    }
}

/** Eve, day or never, and the time; changing the day brings its usual time. */
@Composable
private fun DayRuleRows(label: String, rule: DayRule, onChange: (DayRule) -> Unit) {
    Choice(label, Words.noticeDay(rule.on), listOf("eve", "day", "never"), { Words.noticeDay(it) }) {
        if (it != rule.on) {
            onChange(DayRule(it, when (it) { "eve" -> "18:00"; "day" -> "09:00"; else -> rule.at }))
        }
    }
    if (rule.on != "never") TimeSetting(rule.at) { onChange(rule.copy(at = it)) }
}

/** The time (`HH:MM`) of the setting above. */
@Composable
private fun TimeSetting(at: String, onChange: (String) -> Unit) {
    val context = LocalContext.current
    Setting("Uhrzeit", at, indent = true) {
        val (h, m) = at.split(":").map { it.toInt() }
        TimePickerDialog(context, R.style.TimeDialog, { _, hour, minute -> onChange("%02d:%02d".format(Locale.ROOT, hour, minute)) }, h, m, true).show()
    }
}

/** A setting with its value on the right; a tap changes it or leads on. */
@Composable
fun Setting(label: String, value: String, indent: Boolean = false, onClick: () -> Unit) {
    val p = dl
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 44.dp)
            .clip(RoundedCornerShape(8.dp))
            .clickable(role = Role.Button, onClick = onClick),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            label,
            fontSize = 15.sp,
            color = if (indent) p.ink2 else p.ink,
            modifier = Modifier.padding(start = if (indent) 16.dp else 0.dp),
        )
        // a long value breaks, not its label
        Text(value, fontSize = 15.sp, color = p.accentInk, textAlign = TextAlign.End, modifier = Modifier.weight(1f).padding(start = 12.dp))
    }
}

/** A setting whose values open in a list. */
@Composable
fun <T> Choice(label: String, value: String, options: List<T>, name: (T) -> String, onChoose: (T) -> Unit) {
    val p = dl
    var open by remember { mutableStateOf(false) }
    Box(Modifier.fillMaxWidth()) {
        Setting(label, value) { open = true }
        Box(Modifier.align(Alignment.BottomEnd)) {
            DropdownMenu(open, onDismissRequest = { open = false }, containerColor = p.raised) {
                for (o in options) {
                    DropdownMenuItem(
                        text = { Text(name(o), fontSize = 15.sp, color = if (name(o) == value) p.accentInk else p.ink) },
                        onClick = { open = false; onChoose(o) },
                    )
                }
            }
        }
    }
}

/** The search (app-beschreibung.md §6): first what comes, then what was, then the own types. */
@Composable
fun SearchPage(model: DayletModel) {
    val p = dl
    val today = model.day?.today ?: LocalDate.now().toString()
    val found = model.found
    val focus = remember { FocusRequester() }
    val keyboard = LocalSoftwareKeyboardController.current
    // back from a hit, the words are marked: typing starts anew
    var field by remember { mutableStateOf(TextFieldValue(model.query, TextRange(0, model.query.length))) }
    LaunchedEffect(Unit) {
        focus.requestFocus()
        model.readForSearch()
    }
    Column(Modifier.formWidth().fillMaxSize().imePadding().padding(horizontal = 16.dp)) {
        BasicTextField(
            field,
            {
                if (it.text != field.text) model.search(it.text)
                field = it
            },
            singleLine = true,
            textStyle = TextStyle(fontSize = 16.sp, color = p.ink),
            cursorBrush = SolidColor(p.accent),
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions = KeyboardActions(onSearch = { keyboard?.hide() }),
            modifier = Modifier.fillMaxWidth().focusRequester(focus),
            decorationBox = { inner ->
                Row(
                    Modifier
                        .heightIn(min = 48.dp)
                        .clip(RoundedCornerShape(12.dp))
                        .background(p.raised)
                        .border(1.dp, p.line, RoundedCornerShape(12.dp))
                        .padding(start = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(Modifier.weight(1f)) {
                        if (field.text.isEmpty()) Text("Termin, Ort, Vorbereitung oder Typ", fontSize = 16.sp, color = p.ink3)
                        inner()
                    }
                    if (field.text.isNotEmpty()) Quiet("✕", "Leeren", {
                        field = TextFieldValue("")
                        model.search("")
                        focus.requestFocus()
                        keyboard?.show()
                    })
                }
            },
        )
        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 24.dp)) {
            if (found != null) {
                for ((title, hits) in listOf("Kommend" to found.coming, "Vergangen" to found.past)) {
                    if (hits.isEmpty()) continue
                    item { ZoneTitle(title) }
                    items(hits) { h -> HitRow(h.title, listOf(Words.hitLine(h, today), Words.hitMore(h, today))) { model.openHit(h) } }
                }
                if (found.types.isNotEmpty()) {
                    item { ZoneTitle("Typen") }
                    items(found.types) { t -> HitRow(t.name, listOf(t.preparations.joinToString(", "))) { model.openType(t.id) } }
                }
                if (found.more) item { Remark("Es gibt noch mehr Treffer. Ein weiteres Wort hilft.") }
                if (!model.searchReading && found.coming.isEmpty() && found.past.isEmpty() && found.types.isEmpty()) {
                    item { Remark(Words.foundNothing(found)) }
                }
            }
            val state = when {
                model.searchReading && model.query.isNotEmpty() -> "Frühere und spätere Termine werden noch gelesen …"
                model.searchIncomplete -> "Nicht alle Termine ließen sich lesen. Es können Treffer fehlen."
                model.query.isEmpty() -> "Gesucht wird zwei Jahre zurück und ein Jahr voraus."
                else -> null
            }
            if (state != null) item { Remark(state) }
        }
    }
}

@Composable
private fun Remark(text: String) = Box(Modifier.padding(top = 16.dp)) { Body(text, quiet = true) }

/** One line of the search with what there is to know about it. */
@Composable
private fun HitRow(title: String, lines: List<String>, onOpen: () -> Unit) {
    val p = dl
    Column(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .clip(RoundedCornerShape(8.dp))
            .clickable(role = Role.Button, onClick = onOpen)
            .padding(vertical = 8.dp),
    ) {
        Text(title, fontSize = 16.sp, fontWeight = FontWeight.Medium, color = p.ink)
        for (line in lines) if (line.isNotEmpty()) Text(line, fontSize = 14.sp, lineHeight = 19.sp, color = p.ink2)
    }
}

/** Own types (lead per mark, remove, add) and the catalog to take over. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun TypesPage(model: DayletModel) {
    val p = dl
    val types = model.types ?: return
    val list = rememberLazyListState()
    val sought = model.soughtType
    LaunchedEffect(sought) {
        val at = types.own.indexOfFirst { it.id == sought }
        // before it: the line and the title
        if (at >= 0) list.scrollToItem(2 + at)
    }
    DisposableEffect(Unit) { onDispose { model.soughtType = null } }
    LazyColumn(
        state = list,
        modifier = Modifier.formWidth().fillMaxSize().imePadding(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 24.dp),
    ) {
        item { HorizontalDivider(color = p.line) }
        item { ZoneTitle("Deine Typen", "${types.own.size}") }
        items(types.own, key = { it.id }) { t ->
            var editing by remember(t.id) { mutableStateOf(false) }
            var nameDraft by remember(t.id, t.name) { mutableStateOf(t.name) }
            var cuesDraft by remember(t.id, t.cues) { mutableStateOf(t.cues.joinToString(", ")) }
            Column(Modifier.fillMaxWidth().padding(vertical = 8.dp)) {
                if (editing) {
                    OutlinedTextField(
                        value = nameDraft,
                        onValueChange = { nameDraft = it },
                        label = { Text("Name") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Spacer(Modifier.height(6.dp))
                    OutlinedTextField(
                        value = cuesDraft,
                        onValueChange = { cuesDraft = it },
                        label = { Text("Stichworte (mit Komma getrennt)") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Spacer(Modifier.height(8.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        Fill("Sichern", {
                            val trimmed = nameDraft.trim()
                            if (trimmed.isNotEmpty()) {
                                val cues = cuesDraft.split(",").map { it.trim() }.filter { it.isNotEmpty() }
                                model.updateType(t.id, trimmed, cues)
                                editing = false
                            }
                        })
                        Quiet("Abbrechen", "Ändern abbrechen", {
                            nameDraft = t.name
                            cuesDraft = t.cues.joinToString(", ")
                            editing = false
                        })
                    }
                } else {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text(t.name, fontSize = 16.sp, fontWeight = FontWeight.SemiBold, color = if (t.id == sought) p.accentInk else p.ink)
                            Text("Erkennung: ${t.cues.joinToString(", ").ifEmpty { "keine Stichworte" }}", fontSize = 13.sp, color = p.ink2)
                        }
                        Quiet("Ändern", "${t.name} ändern", { editing = true }, color = p.ink2)
                        Quiet("Löschen", "${t.name} löschen", { model.deleteType(t) }, color = p.ink3)
                    }
                }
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
