package run.bespex.daylet

import android.content.ActivityNotFoundException
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import run.bespex.daylet.kit.SHEET_WIDTH

/**
 * The chip on an event (app-beschreibung.md §3): Daylet has something to offer here. Dashed, it asks;
 * filled, it is settled and offers what goes with the event. A tap opens [ChipSheet].
 */
@Composable
fun EventChip(model: DayletModel, chip: Chip, modifier: Modifier = Modifier, ink: Color = dl.ink, ink3: Color = dl.ink3) {
    val p = dl
    Row(
        modifier
            .heightIn(min = 40.dp)
            .clip(CircleShape)
            .clickable(role = Role.Button, onClickLabel = if (chip.open) "Beantworten" else "Was hier hilft") { model.chip = chip }
            .drawBehind {
                // drawn a little lower than it can be touched
                val inset = 3.dp.toPx()
                val size = size.copy(height = size.height - 2 * inset)
                val at = Offset(0f, inset)
                val r = CornerRadius(size.height / 2)
                if (!chip.open) drawRoundRect(p.free.copy(alpha = 0.14f), at, size, r)
                val line = 1.2.dp.toPx()
                drawRoundRect(
                    if (chip.open) ink3 else p.free,
                    at.copy(x = line / 2, y = at.y + line / 2), size.copy(size.width - line, size.height - line), r,
                    style = Stroke(line, pathEffect = if (chip.open) PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 3.dp.toPx())) else null),
                )
            }
            .padding(start = 14.dp, end = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(7.dp),
    ) {
        Text(
            Words.chip(chip), fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = ink,
            maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f, fill = false),
        )
        Arrow(color = ink3)
    }
}

/**
 * What stands behind a chip. While Daylet asks, all its questions at once, taken over together with
 * *Stimmt so*; then the functions that go with the event. Free and away can be changed any time and
 * count when the sheet goes.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ChipSheet(model: DayletModel, chip: Chip) {
    val p = dl
    val today = model.day?.today ?: return
    val context = LocalContext.current
    var free by remember(chip) { mutableStateOf(chip.span?.free == true) }
    var away by remember(chip) { mutableStateOf(chip.span?.away == true) }
    val chosen = remember(chip) { mutableStateListOf<Int>().apply { addAll(chip.preparations.indices) } }
    var listed by remember(chip) { mutableStateOf(false) }
    val close = {
        model.chip = null
        val span = chip.span
        if (!chip.open && span != null && (free != span.free || away != span.away)) model.answer(span, free, away)
    }
    val answer = { fits: Boolean -> model.answerChip(chip, fits, free, away, chosen.sorted()) }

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
            Text(chip.title, fontSize = 21.sp, lineHeight = 27.sp, fontWeight = FontWeight.SemiBold, color = p.ink)
            Text(
                listOfNotNull(Words.chipWhen(chip, today), chip.reason?.takeIf { chip.open }?.let(Words::reason)).joinToString(" · "),
                fontSize = 14.sp, lineHeight = 20.sp, color = p.ink2, modifier = Modifier.padding(top = 2.dp),
            )
            if (chip.span != null) {
                AbsenceToggles(free, away, Modifier.padding(top = 14.dp)) { f, a -> free = f; away = a }
            }
            if (chip.open) {
                if (chip.preparations.isNotEmpty()) {
                    Text("Vorher zu tun", fontSize = 13.sp, color = p.ink3, modifier = Modifier.padding(top = 16.dp, bottom = 2.dp))
                    chip.preparations.forEachIndexed { i, prep ->
                        Offered(prep, i in chosen) { if (it) chosen.add(i) else chosen.remove(i) }
                    }
                }
                Row(Modifier.fillMaxWidth().padding(top = 16.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    if (chip.typeName != null) {
                        SheetButton("Passt nicht", Modifier.weight(1f)) { answer(false) }
                        SheetButton("Stimmt so", Modifier.weight(1f), filled = true) { answer(true) }
                    } else {
                        val any = free || away
                        SheetButton(if (any) "Fertig" else "Nichts davon", Modifier.weight(1f), filled = any) { answer(false) }
                    }
                }
            } else {
                Column(Modifier.padding(top = 10.dp)) {
                    if ("during" in chip.actions) {
                        Act(Words.during(chip.during.size), Icons.Clock, enabled = chip.during.isNotEmpty(), open = listed) { listed = !listed }
                        if (listed) for (d in chip.during) Row(
                            Modifier
                                .fillMaxWidth()
                                .heightIn(min = 44.dp)
                                .clip(RoundedCornerShape(8.dp))
                                .clickable(enabled = model.usesPhone, role = Role.Button, onClickLabel = "Termin ansehen") {
                                    close()
                                    model.openEvent(d.calendar, d.uid, d.date, d.slot, d.title)
                                }
                                .padding(start = 34.dp, top = 4.dp, bottom = 4.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column {
                                Text(d.title, fontSize = 15.sp, color = p.ink)
                                Text(Words.dayAndMonth(d.date, today) + (d.slot?.let { ", ${it.start}" } ?: ""), fontSize = 13.sp, color = p.ink3)
                            }
                        }
                    }
                    if ("route" in chip.actions) Act("Route", Icons.Pin) {
                        close()
                        try {
                            routeTo(chip.place)?.let { context.startActivity(it) }
                        } catch (_: ActivityNotFoundException) {
                            model.notice = Notice("Auf dem Handy ist keine Karten-App.")
                        }
                    }
                    if ("celebrate" in chip.actions) Act("Zeit zum Feiern finden", Icons.Clock) {
                        close()
                        model.findTimeAround(chip.date)
                    }
                    if ("resting" in chip.actions) Act("Kalender, die dann ruhen", Icons.Note) {
                        close()
                        model.showCalendars()
                    }
                }
                if (chip.typeName != null) {
                    HorizontalDivider(Modifier.padding(vertical = 6.dp), color = p.line)
                    Act("Passt nicht", null, quiet = true) { answer(false) }
                }
            }
        }
    }
}

@Composable
private fun Act(
    text: String, icon: String?, quiet: Boolean = false, enabled: Boolean = true, open: Boolean? = null, onClick: () -> Unit,
) {
    val p = dl
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .clip(RoundedCornerShape(8.dp))
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (icon != null) LineIcon(icon, Modifier.padding(end = 14.dp))
        Text(text, fontSize = 16.sp, color = if (quiet || !enabled) p.ink2 else p.ink, modifier = Modifier.weight(1f))
        if (open != null && enabled) Arrow(Modifier.padding(end = 6.dp), up = open)
    }
}

/** A preparation to take over or not. */
@Composable
private fun Offered(prep: TypePrep, on: Boolean, onToggle: (Boolean) -> Unit) {
    val p = dl
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 44.dp)
            .clip(RoundedCornerShape(8.dp))
            .toggleable(on, role = Role.Checkbox, onValueChange = onToggle),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        val shape = RoundedCornerShape(5.dp)
        Box(
            Modifier
                .padding(start = 1.dp)
                .size(20.dp)
                .then(if (on) Modifier.background(p.accent, shape) else Modifier.background(lerp(p.sheet, p.bg, 0.5f), shape))
                .border(1.5.dp, if (on) p.accent else p.lineStrong, shape),
            contentAlignment = Alignment.Center,
        ) {
            // as large as its box, whatever the font scale
            val size = with(LocalDensity.current) { 13.dp.toSp() }
            if (on) Text("✓", fontSize = size, lineHeight = size, fontWeight = FontWeight.Bold, color = p.onAccent)
        }
        Text(prep.title, fontSize = 16.sp, color = p.ink, modifier = Modifier.weight(1f, fill = false))
        if (prep.lead != Lead.SameDay) Text(Words.lead(prep.lead), fontSize = 13.sp, color = p.ink3)
    }
}
