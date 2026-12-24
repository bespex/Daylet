package run.bespex.daylet

import android.content.Context
import android.content.Intent
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.time.LocalDate
import java.time.LocalDateTime
import kotlinx.serialization.Serializable

/** Who can when; [suits] are indices into the offers. */
@Serializable
data class RoundAnswer(val name: String, val suits: List<Int>)

/** Times offered to others (*Andere fragen*), as the core keeps them. */
@Serializable
data class Round(
    val id: String = "",
    val title: String,
    val offers: List<EventTime>,
    val answers: List<RoundAnswer> = emptyList(),
    /** The offers that suit most. */
    val best: List<Int> = emptyList(),
    /** Every time offered is over. */
    val over: Boolean = false,
)

/** A question to others in the making: times are ticked on *Frei*, then the sheet asks for the rest. */
class Invite(title: String = "") {
    var title by mutableStateOf(title)
    val offers = mutableStateListOf<EventTime>()

    /** The sheet is open; else the list with its boxes. */
    var onSheet by mutableStateOf(false)
}

/** The event of a round stands: what the others may hear, and the notice with the way back. */
class Told(val text: String, val notice: Notice)

/** Hand [text] to whatever the user chats with. */
fun shareText(context: Context, text: String) {
    val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text)
    context.startActivity(Intent.createChooser(send, null))
}

/** An open round above the free times. */
@Composable
fun RoundCard(r: Round, today: LocalDate, onClick: () -> Unit) {
    val p = dl
    Column(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(p.panel)
            .clickable(role = Role.Button, onClickLabel = "Antworten ansehen", onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 11.dp),
    ) {
        Text(r.title, fontSize = 16.sp, fontWeight = FontWeight.SemiBold, color = p.ink)
        Text(Words.roundState(r, today), fontSize = 13.sp, lineHeight = 18.sp, color = p.ink2)
    }
}

/** A time offered to others, on its day: pale, for nothing is decided. */
@Composable
fun OfferedRow(title: String, t: EventTime, onClick: () -> Unit) {
    val p = dl
    Row(
        Modifier
            .fillMaxWidth()
            .clickable(role = Role.Button, onClickLabel = "Antworten ansehen", onClick = onClick)
            .heightIn(min = 44.dp)
            .padding(vertical = 9.dp)
            .alpha(0.75f),
    ) {
        Text(if (t.allDay) "" else t.from, fontSize = 16.sp, color = p.ink3, maxLines = 1, softWrap = false, modifier = Modifier.width(TIME).alignByBaseline())
        Column(Modifier.weight(1f).alignByBaseline()) {
            Text("$title?", fontSize = 16.sp, color = p.ink2)
            Text(
                (if (t.allDay) "" else "bis ${Words.clock(t.until)} · ") + "angeboten, noch nicht entschieden",
                fontSize = 13.sp, lineHeight = 18.sp, color = p.ink3,
            )
        }
    }
}

// ---- asking -------------------------------------------------------------------------------------

/** Title, time and length of every offer, what the message will say, *Teilen*. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun InviteSheet(model: DayletModel, invite: Invite) = AskSheet("Andere fragen", { invite.onSheet = false }) {
    val p = dl
    val context = LocalContext.current
    val today = LocalDate.now()
    var open by remember { mutableIntStateOf(if (invite.offers.size == 1) 0 else -1) }
    WithNames(model, title = true, onChange = { invite.title = it.replace("\n", " ") }) { change ->
        Written(invite.title, "Worum geht es?", last = true, onChange = change)
        invite.title
    }
    Label("Zeiten, die du anbietest")
    Column {
        invite.offers.forEachIndexed { i, t ->
            // the times are values to touch, the arrow has the rest
            FlowRow(Modifier.fillMaxWidth().padding(vertical = 4.dp), itemVerticalAlignment = Alignment.CenterVertically) {
                Text(Words.offerDay(t.first, today), fontSize = 16.sp, fontWeight = FontWeight.SemiBold, color = p.ink, modifier = Modifier.weight(1f))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (t.allDay) Text(Words.offerSpan(t), fontSize = 16.sp, color = p.ink2)
                    else {
                        Touchable { Clock(t.from, "Beginn", true, size = 17) { model.changeOffer(invite, i, "from", "time" to it) } }
                        Text(" – ", fontSize = 17.sp, color = p.ink3)
                        Touchable { Clock(t.until, "Ende", true, size = 17) { model.changeOffer(invite, i, "until", "time" to it) } }
                    }
                    Box(
                        Modifier
                            .size(44.dp)
                            .clip(RoundedCornerShape(10.dp))
                            .clickable(role = Role.Button) { open = if (open == i) -1 else i }
                            .semantics {
                                contentDescription = "Mehr zu dieser Zeit"
                                stateDescription = if (open == i) "aufgeklappt" else "zugeklappt"
                            },
                        contentAlignment = Alignment.Center,
                    ) { Arrow(if (open == i) Modifier.rotate(180f) else Modifier) }
                }
            }
            if (open == i) OfferEditor(model, invite, i) { open = it }
            HorizontalDivider(color = p.line)
        }
    }
    Label("So sieht die Nachricht aus")
    Message(Words.askOthers(invite.title, invite.offers, today))
    Buttons {
        SheetButton("Zurück", Modifier.weight(1f)) { invite.onSheet = false }
        SheetButton("Teilen", Modifier.weight(1f), filled = true) {
            model.sendInvite(invite)?.let { shareText(context, Words.askOthers(it.title, it.offers, today)) }
        }
    }
}

/** Time and length of one offer, with the sun bar of the event's sheet. */
@Composable
private fun OfferEditor(model: DayletModel, invite: Invite, i: Int, onOpen: (Int) -> Unit) {
    val p = dl
    val t = invite.offers[i]
    Column(Modifier.fillMaxWidth().padding(bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        val room = remember(t, model.version) { model.roomFor(t) }
        if (!t.allDay && room != null) {
            PlaceBar(room, t) { model.changeOffer(invite, i, "from", "time" to it) }
            Text(Words.fit(t, room.clashes, LocalDateTime.now()), fontSize = 14.sp, color = p.ink2)
        }
        Grid(FREE_LENGTHS, 3) { minutes, cell ->
            Option(Words.shortLength(minutes), !t.allDay && t.minutes == minutes.toLong(), cell) {
                model.changeOffer(invite, i, "length", "minutes" to minutes)
            }
        }
        Option("Ganztägig", t.allDay, Modifier.fillMaxWidth()) { model.changeOffer(invite, i, "allDay", "on" to !t.allDay) }
        Column(Modifier.offset(x = (-10).dp)) {
            if (!t.allDay) Quiet("Noch eine Uhrzeit am selben Tag", "Noch eine Uhrzeit am selben Tag", {
                model.anotherTime(invite, i)
                onOpen(i + 1)
            }, color = p.accentInk)
            if (invite.offers.any { it.allDay != t.allDay || !t.allDay && (it.from != t.from || it.minutes != t.minutes) }) {
                val all = if (t.allDay) "Alle ganztägig" else "${Words.offerSpan(t)} an allen Tagen"
                Quiet(all, all, {
                    model.sameTime(invite, i)
                    onOpen(-1)
                }, color = p.accentInk)
            }
            if (invite.offers.size > 1) Quiet("Diese Zeit weglassen", "Diese Zeit weglassen", {
                onOpen(-1)
                invite.offers.removeAt(i)
            })
        }
    }
}

/** A frame that says: this can be touched. */
@Composable
private fun Touchable(content: @Composable () -> Unit) =
    Box(Modifier.clip(RoundedCornerShape(10.dp)).border(1.dp, dl.lineStrong, RoundedCornerShape(10.dp)).padding(horizontal = 9.dp)) { content() }

// ---- the answers --------------------------------------------------------------------------------

/** Who can when, *Nehmen*, and a line to enter the next answer. */
@Composable
fun RoundSheet(model: DayletModel, r: Round) = AskSheet(r.title, { model.viewing = null }) {
    val p = dl
    val context = LocalContext.current
    val keyboard = LocalFocusManager.current
    val today = LocalDate.now()
    val numbered = r.offers.size > 1
    var who by remember(r.id) { mutableStateOf("") }
    val suits = remember(r.id) { mutableStateListOf<Int>() }
    fun number(i: Int) = if (numbered) "${i + 1}) " else ""

    Text(Words.roundState(r, today), fontSize = 14.sp, color = p.ink2)
    Column {
        r.offers.forEachIndexed { i, t ->
            val best = i in r.best
            val offer = "${Words.offerDay(t.first, today)} ${Words.offerSpan(t)}"
            Row(Modifier.fillMaxWidth().padding(vertical = 9.dp), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f).padding(end = 10.dp)) {
                    Text(number(i) + offer, fontSize = 16.sp, fontWeight = if (best) FontWeight.SemiBold else FontWeight.Normal, color = if (best) p.accentInk else p.ink)
                    Text(Words.whoCan(r, i), fontSize = 13.sp, lineHeight = 18.sp, color = p.ink3)
                }
                Box(Modifier.semantics { contentDescription = "$offer nehmen" }) {
                    if (best) Fill("Nehmen", { model.take(r, i) })
                    else Quiet("Nehmen", "$offer nehmen", { model.take(r, i) }, color = p.accentInk)
                }
            }
            HorizontalDivider(color = p.line)
        }
    }
    Label("Antwort eintragen")
    WithNames(model, title = false, except = r.answers.map { it.name }, onChange = { who = it.replace("\n", " ") }) { change ->
        Written(who, "Wer hat geantwortet?", last = true, onChange = change)
        who
    }
    // a known name shows what it said, to be corrected
    val known = r.answers.filter { a -> who.isBlank() || a.name.startsWith(who.trim(), ignoreCase = true) && a.name != who.trim() }
    if (known.isNotEmpty()) {
        Grid(known, 3) { a, cell ->
            Option(a.name, false, cell) {
                who = a.name
                suits.clear()
                suits += a.suits
            }
        }
    }
    if (who.isNotBlank()) {
        Label("Was passt?")
        Grid(r.offers.indices.toList(), if (numbered) 3 else 1) { i, cell ->
            Option(number(i) + Words.offerShort(r.offers, i, today), i in suits, cell) { if (!suits.remove(i)) suits += i }
        }
        val enter = {
            model.answerRound(r, who, suits.toList())
            who = ""
            suits.clear()
            keyboard.clearFocus()
        }
        // nothing ticked is an answer too, yet not the one to hit by mistake
        if (suits.isEmpty()) Quiet("Davon passt nichts", "Eintragen, dass nichts passt", enter, color = p.accentInk)
        else Fill("Eintragen", enter)
    }
    Buttons {
        SheetButton("Runde beenden", Modifier.weight(1f)) { model.endRound(r) }
        SheetButton("Erneut teilen", Modifier.weight(1f)) { shareText(context, Words.askOthers(r.title, r.offers, today)) }
    }
}

/** The event stands: tell the others, if one likes. */
@Composable
fun ToldSheet(model: DayletModel, told: Told) {
    val done = {
        model.told = null
        model.notice = told.notice
    }
    AskSheet("Termin steht", done) {
        val context = LocalContext.current
        Label("Den anderen Bescheid geben?")
        Message(told.text)
        Buttons {
            SheetButton("Fertig", Modifier.weight(1f)) { done() }
            SheetButton("Zusage teilen", Modifier.weight(1f), filled = true) {
                done()
                shareText(context, told.text)
            }
        }
    }
}

@Composable
private fun Label(text: String) = Text(text, fontSize = 13.sp, color = dl.ink3, modifier = Modifier.padding(top = 8.dp))

@Composable
private fun Message(text: String) = Text(
    text, fontSize = 14.sp, lineHeight = 20.sp, color = dl.ink,
    modifier = Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(dl.panel).padding(12.dp),
)

@Composable
private fun Buttons(content: @Composable RowScope.() -> Unit) =
    Row(Modifier.fillMaxWidth().padding(top = 10.dp), horizontalArrangement = Arrangement.spacedBy(10.dp), content = content)

/** Below the list while times are ticked. */
@Composable
fun InviteFoot(invite: Invite, onCancel: () -> Unit) {
    val p = dl
    Column(Modifier.fillMaxWidth().background(p.bg)) {
        HorizontalDivider(color = p.line)
        Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            SheetButton("Abbrechen", Modifier.weight(1f), onClick = onCancel)
            Spacer(Modifier.width(10.dp))
            SheetButton(Words.goOn(invite.offers.size), Modifier.weight(1.5f), filled = true, enabled = invite.offers.isNotEmpty()) {
                invite.offers.sortWith(compareBy({ it.first }, { it.from }))
                invite.onSheet = true
            }
        }
    }
}
