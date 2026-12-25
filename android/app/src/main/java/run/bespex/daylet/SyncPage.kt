package run.bespex.daylet

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.coroutines.launch
import run.bespex.daylet.core.DayletException
import run.bespex.daylet.core.readPairing

private enum class Way { None, Scan, Type }

/**
 * *Verbindungen → Abgleich mit dem Desktop*: set up by the desktop's code or by typing the account; then how
 * the last sync went. The password is held only until it is checked and is not kept over a rotation.
 */
@Composable
fun SyncSection() {
    val sync = (LocalContext.current.applicationContext as DayletApp).sync
    val status by sync.status.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    var way by remember { mutableStateOf(Way.None) }
    var busy by remember { mutableStateOf(false) }
    var failed by remember { mutableStateOf<String?>(null) }

    fun connect(typed: String, user: String, password: String, provider: String? = null) {
        if (busy) return
        busy = true
        failed = null
        scope.launch {
            val problem = sync.connect(typed, user, password, provider)
            busy = false
            failed = problem?.let(Words::problem)
            if (problem == null) way = Way.None
        }
    }

    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        val login = status.login
        if (login != null) {
            Line(listOfNotNull(login.provider, login.user).joinToString(" · "))
            Line(Words.syncState(status), bad = status.problem != null, live = true)
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                SheetButton(if (status.running) "Gleicht ab …" else "Jetzt abgleichen", filled = true, enabled = !status.running) { scope.launch { sync.run() } }
                SheetButton("Trennen") { scope.launch { sync.disconnect() } }
            }
            return@Column
        }
        when {
            // the form stays, so a wrong password does not empty it
            way == Way.Type -> Account(busy, onCancel = { failed = null; way = Way.None }) { typed, user, password -> connect(typed, user, password) }
            busy -> Line("Daylet meldet sich an und gleicht ab …", live = true)
            way == Way.None -> {
                Line(
                    "Vorbereitungen, Typen, Antworten zu „frei“ und „weg“ und gemeinsame Einstellungen sind dann auf " +
                        "beiden Geräten gleich. Am Desktop: Verbindungen, „Code zeigen“.",
                )
                Line("Zum Lesen des Codes braucht Daylet kurz die Kamera – das Bild bleibt auf dem Handy.")
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    SheetButton("Code scannen", filled = true) { failed = null; way = Way.Scan }
                    SheetButton("Zugang eintippen") { failed = null; way = Way.Type }
                }
            }
            else -> {
                QrScanner(Modifier) { text ->
                    try {
                        val p = json.decodeFromString<Pairing>(readPairing(text))
                        connect(p.address, p.user, p.password, p.provider)
                    } catch (e: DayletException) {
                        failed = if (e.message.orEmpty().contains("newer")) "Dieser Code ist von einem neueren Daylet. Aktualisiere Daylet auf dem Handy."
                        else "Das ist kein Code von Daylet."
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    SheetButton("Abbrechen") { failed = null; way = Way.None }
                    SheetButton("Zugang eintippen") { failed = null; way = Way.Type }
                }
            }
        }
        failed?.let { Line(it, bad = true, live = true) }
    }
}

@Composable
private fun Account(busy: Boolean, onCancel: () -> Unit, onConnect: (String, String, String) -> Unit) {
    var typed by remember { mutableStateOf("") }
    var user by remember { mutableStateOf("") }
    var password by remember { mutableStateOf("") }
    Line("Dasselbe Konto wie am Desktop.")
    Entry("E-Mail-Adresse oder Server", typed, KeyboardType.Uri) { typed = it }
    Entry("Benutzername, falls anders", user, KeyboardType.Email) { user = it }
    Entry("Passwort", password, KeyboardType.Password, last = true) { password = it }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        SheetButton("Abbrechen", enabled = !busy) { onCancel() }
        SheetButton(if (busy) "Meldet sich an …" else "Verbinden", filled = true, enabled = !busy && typed.isNotBlank() && password.isNotEmpty()) {
            onConnect(typed.trim(), user.trim(), password)
        }
    }
}

@Composable
private fun Entry(label: String, value: String, type: KeyboardType, last: Boolean = false, onChange: (String) -> Unit) {
    val p = dl
    BasicTextField(
        value,
        onChange,
        singleLine = true,
        textStyle = TextStyle(fontSize = 16.sp, color = p.ink),
        cursorBrush = SolidColor(p.accent),
        keyboardOptions = KeyboardOptions(autoCorrectEnabled = false, keyboardType = type, imeAction = if (last) ImeAction.Done else ImeAction.Next),
        visualTransformation = if (type == KeyboardType.Password) PasswordVisualTransformation() else VisualTransformation.None,
        modifier = Modifier.fillMaxWidth().semantics { contentDescription = label },
        decorationBox = { inner ->
            Box(
                Modifier
                    .clip(RoundedCornerShape(12.dp))
                    .background(p.raised)
                    .border(1.dp, p.line, RoundedCornerShape(12.dp))
                    .padding(horizontal = 14.dp, vertical = 13.dp),
            ) {
                if (value.isEmpty()) Text(label, fontSize = 16.sp, color = p.ink3)
                inner()
            }
        },
    )
}

@Composable
private fun Line(text: String, bad: Boolean = false, live: Boolean = false) {
    val p = dl
    Text(
        text,
        fontSize = 15.sp,
        lineHeight = 21.sp,
        color = if (bad) p.accentInk else p.ink,
        modifier = if (live) Modifier.semantics { liveRegion = LiveRegionMode.Polite } else Modifier,
    )
}
