package run.bespex.daylet

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import run.bespex.daylet.kit.SHEET_WIDTH

/**
 * The sheet of a preparation (app-beschreibung.md §4): its name, the event it is for, its tick, the
 * lead for this one event, resolving it for today, the event, removing it. What is changed here is
 * Daylet's own and counts at once; only the name waits until the sheet goes.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PrepSheet(model: DayletModel, prep: Preparation) {
    val p = dl
    val today = model.day?.today ?: return
    var title by remember(prep.id) { mutableStateOf(prep.title) }
    val close = {
        if (title.isNotBlank() && title.trim() != prep.title) model.renamePrep(prep.id, title.trim())
        model.prep = null
    }
    ModalBottomSheet(
        onDismissRequest = close,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        sheetMaxWidth = SHEET_WIDTH,
        containerColor = p.sheet,
        contentColor = p.ink,
        dragHandle = { BottomSheetDefaults.DragHandle(color = p.lineStrong) },
    ) {
        Column(
            Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(start = 20.dp, end = 20.dp, bottom = 16.dp),
        ) {
            Written(title, "Vorbereitung", TextStyle(fontSize = 23.sp, lineHeight = 29.sp, fontWeight = FontWeight.SemiBold), last = true) {
                title = it.replace("\n", " ")
            }
            Text(
                "für ${prep.event}, ${Words.dayAndMonth(prep.date, today)}",
                fontSize = 16.sp, color = p.ink2, modifier = Modifier.padding(top = 4.dp, bottom = 6.dp),
            )
            PrepRow(
                title = if (prep.done) "Erledigt" else "Noch offen",
                done = prep.done, strike = false, box = 34.dp, onToggle = { model.toggle(prep.id) },
            )
            Text(
                "Wann möchtest du daran denken?",
                fontSize = 13.sp, color = p.ink3, modifier = Modifier.padding(top = 10.dp, bottom = 8.dp),
            )
            LeadChips(prep.lead) { model.leadPrep(prep.id, it) }
            Column(Modifier.fillMaxWidth().padding(top = 18.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                if (prep.mayLayBack) SheetButton("Zurück nach Voraus legen", Modifier.fillMaxWidth()) { model.intend(prep.id, null) }
                else if (prep.mayIntend) SheetButton("Für heute vornehmen", Modifier.fillMaxWidth()) { model.intend(prep.id, today) }
                if (model.usesPhone && model.editing == null) {
                    SheetButton("Termin ansehen", Modifier.fillMaxWidth()) {
                        close()
                        model.openEvent(prep.calendar, prep.uid, prep.date, prep.slot, prep.event)
                    }
                }
                Box(
                    Modifier
                        .fillMaxWidth()
                        .heightIn(min = 48.dp)
                        .clip(RoundedCornerShape(14.dp))
                        .clickable(role = Role.Button) { model.removePreparation(prep) },
                    contentAlignment = Alignment.Center,
                ) { Text("Entfernen", fontSize = 16.sp, color = p.ink2) }
            }
        }
    }
}

/** The four leads of a preparation. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun LeadChips(lead: Lead, onPick: (Lead) -> Unit) {
    val p = dl
    val shape = RoundedCornerShape(12.dp)
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        for (l in Lead.entries) {
            val on = l == lead
            Box(
                Modifier
                    .heightIn(min = 40.dp)
                    .clip(shape)
                    .border(if (on) 1.5.dp else 1.dp, if (on) p.ink else p.line, shape)
                    .clickable(role = Role.RadioButton) { onPick(l) }
                    .semantics { selected = on }
                    .padding(horizontal = 12.dp),
                contentAlignment = Alignment.Center,
            ) { Text(Words.lead(l), fontSize = 15.sp, color = if (on) p.ink else p.ink2, maxLines = 1) }
        }
    }
}

/**
 * Preparations whose event left its day without saying where to: Daylet asks instead of dropping them,
 * and offers the nearest day the event is on.
 */
@Composable
fun LostCard(l: Lost, today: String, onAnswer: (String?) -> Unit) {
    val p = dl
    val shape = RoundedCornerShape(14.dp)
    Column(
        Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(p.raised)
            .border(1.dp, p.lineStrong, shape)
            .padding(start = 14.dp, end = 10.dp, top = 12.dp, bottom = 8.dp),
    ) {
        Text("Kurz gefragt", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = p.ink2)
        Text(
            "${l.title} ist am ${Words.dayAndMonth(l.date, today)} nicht mehr im Kalender.",
            fontSize = 16.sp, fontWeight = FontWeight.SemiBold, color = p.ink,
        )
        Text("Vorbereitet war: ${l.preparations.joinToString(", ")}", fontSize = 14.sp, color = p.ink2, modifier = Modifier.padding(top = 2.dp))
        @OptIn(ExperimentalLayoutApi::class)
        FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
            Quiet("Entfernen", "Vorbereitungen entfernen", { onAnswer(null) })
            val to = "Mitnehmen zu ${Words.dayAndMonth(l.to, today)}"
            Quiet(to, to, { onAnswer(l.to) }, color = p.accentInk)
        }
    }
}
