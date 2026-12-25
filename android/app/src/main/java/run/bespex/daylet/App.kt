package run.bespex.daylet

import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.rememberScrollState
import run.bespex.daylet.kit.LocalRailColors
import run.bespex.daylet.kit.LocalWide
import run.bespex.daylet.kit.NOTE_WIDTH
import run.bespex.daylet.kit.RailColors
import run.bespex.daylet.kit.SubRail
import run.bespex.daylet.kit.TWO_COLUMNS
import run.bespex.daylet.kit.isWideWindow
import run.bespex.daylet.kit.sideInsets

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.viewmodel.compose.viewModel
import java.time.LocalTime
import kotlinx.coroutines.delay

private val TITLES = mapOf(
    Page.Free to "Wann passt es?",
    Page.Search to "Suche",
    Page.Settings to "Einstellungen",
    Page.Connections to "Verbindungen",
    Page.Notify to "Benachrichtigungen",
    Page.Display to "Darstellung",
    Page.Types to "Typen & Katalog",
)

/**
 * The one column of app-beschreibung.md §7 (Android): head, sun band with the week strip, then
 * suggestion, *Heute* and *Voraus*. The week grows out of the strip (tap the handle or "KW",
 * pull it down, or pinch); a sideways swipe changes the day, on the band and in the week the week. The [BottomBar] has the day, the free times,
 * the plus, the types and the settings.
 */
@Composable
fun App(model: DayletModel = viewModel()) {
    BackHandler(enabled = model.page != Page.Day || model.zoom != Zoom.Week) {
        if (model.page != Page.Day) model.page = model.page.parent
        else model.zoomTo(Zoom.Week)
    }

    // Calendars and contacts: ask once at the first start, read anew whenever the app comes back.
    // Once Android no longer asks, "Zugriff erlauben" leads to the app's system settings.
    val context = LocalContext.current
    var asked by rememberSaveable { mutableStateOf(false) }
    val permissions = rememberLauncherForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) {
        model.refreshPhone()
    }
    val askAccess: () -> Unit = {
        // Android asks again after one "no"; after the second only the settings help
        val activity = context as? Activity
        val blocked = asked && activity != null &&
            phonePermissions.none { activity.shouldShowRequestPermissionRationale(it) }
        if (blocked) {
            context.startActivity(
                Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null)),
            )
        } else {
            asked = true
            permissions.launch(phonePermissions + Manifest.permission.WRITE_CALENDAR)
        }
    }
    LaunchedEffect(Unit) {
        // only unasked: whoever said "no" once sees the card instead of the dialog at every start
        val activity = context as? Activity
        val unasked = activity == null || phonePermissions.none { activity.shouldShowRequestPermissionRationale(it) }
        if (model.usesPhone && !hasPhoneAccess(context) && unasked) askAccess()
    }

    // Reminders need a permission of their own, asked once the calendars may be read.
    val notifyPermission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        model.loadNotify()
        (context.applicationContext as DayletApp).remind()
    }
    val openNotifySettings: () -> Unit = {
        context.startActivity(
            Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName),
        )
    }
    LaunchedEffect(model.access) {
        val refused = (context as? Activity)?.shouldShowRequestPermissionRationale(Manifest.permission.POST_NOTIFICATIONS) == true
        if (model.access == true && model.notify?.enabled == true && !model.mayNotify && !refused) {
            notifyPermission.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }
    // Who allowed reading before Daylet could edit: the same group, Android grants it without asking.
    val writePermission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {}
    LaunchedEffect(model.editing != null) {
        if (model.editing != null && !mayWrite(context)) writePermission.launch(Manifest.permission.WRITE_CALENDAR)
    }
    LifecycleResumeEffect(Unit) {
        model.refreshPhone()
        onPauseOrDispose {}
    }

    CompositionLocalProvider(LocalAskAccess provides askAccess, LocalNotifySettings provides openNotifySettings) {
        Frame(model)
        model.editing?.let { EventSheet(model, it) }
        model.prep?.let { PrepSheet(model, it) }
        if (model.choosingDay) DaySheet(model)
        model.invite?.takeIf { it.onSheet }?.let { InviteSheet(model, it) }
        model.rounds.find { it.id == model.viewing }?.let { RoundSheet(model, it) }
        model.told?.let { ToldSheet(model, it) }
    }
}

/** What leads to the system's permission dialog or settings (see [App]). */
val LocalAskAccess = staticCompositionLocalOf<() -> Unit> { {} }

/** Opens Android's settings for Daylet's messages: allowing them, sound, lock screen. */
val LocalNotifySettings = staticCompositionLocalOf<() -> Unit> { {} }

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Frame(model: DayletModel) {
    val p = dl
    val page = model.page
    // Minutes since midnight for the line in today's bar; once a minute is enough.
    var nowMinutes by remember { mutableStateOf(minutesNow()) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(30_000)
            nowMinutes = minutesNow()
        }
    }
    LaunchedEffect(model.notice) {
        if (model.notice != null) {
            // time enough to think better of it
            delay(if (model.notice?.undo != null) 8_000 else 4_000)
            model.notice = null
        }
    }

    // Wide (kit `BREITE-FENSTER.md`): from 600 dp, a phone on its side or a tablet. The bar stands at the left then, the sub pages
    // have a rail of their own with the way back, and the camera cut-out and a system bar at the side are kept clear.
    val wide = isWideWindow()
    val railColors = RailColors(page = p.bg, line = p.line, ink = p.ink, muted = p.ink3, accent = p.accentInk)
    val askAccess = LocalAskAccess.current
    val onPage: (Page) -> Unit = {
        if (it == Page.Types) model.loadTypes()
        if (it == Page.Day) {
            model.load(null)
            model.zoomTo(Zoom.Week)
        }
        model.page = it
    }
    val onNew: () -> Unit = {
        when {
            !model.usesPhone -> model.notice = Notice("Daylet zeigt Beispieldaten, Termine lassen sich nicht anlegen.")
            model.access == false -> askAccess()
            else -> model.newEvent()
        }
    }
    val pages = @Composable { box: Modifier ->
        Box(box) {
            val day = model.day
            when (page) {
                Page.Free -> FreePage(model)
                Page.Types -> TypesPage(model)
                Page.Settings -> SettingsPage(model)
                Page.Connections -> ConnectionsPage(model)
                Page.Notify -> NotifyPage(model)
                Page.Display -> DisplayPage()
                Page.Search -> SearchPage()
                Page.Day, Page.Week -> if (day != null) DayPage(model, day, nowMinutes)
            }
            NoticeSpot(model, Modifier.align(Alignment.BottomCenter))
        }
    }
    val nightChrome = (page == Page.Day || page == Page.Week) && model.zoom == Zoom.Day && model.phase == DayPhase.Evening
    val frameBg by animateColorAsState(
        if (nightChrome) p.phaseColors(DayPhase.Evening).bandTop else p.bg,
        tween(420),
        label = "frameBg",
    )
    CompositionLocalProvider(LocalWide provides wide, LocalRailColors provides railColors) {
    Box(Modifier.fillMaxSize().background(frameBg).sideInsets(wide)) {
        // Away while something is typed on a page; under a sheet it stays where it is.
        val bar = page != Page.Search && !(WindowInsets.isImeVisible && model.editing == null)
        val sub = page == Page.Search || page.parent == Page.Settings
        if (wide) Row(Modifier.fillMaxSize()) {
            if (sub) SubRail(
                { RailLogo(back = true, label = if (page.parent == Page.Settings) "Zurück zu Einstellungen" else "Zurück zum Tag") { model.page = page.parent } },
                TITLES[page],
            ) else Box(Modifier.statusBarsPadding()) {
                SideRail(page, alert = model.usesPhone && model.access == false, onSearch = { model.page = Page.Search }, onPage = onPage, onNew = onNew)
            }
            Column(Modifier.weight(1f).fillMaxHeight().statusBarsPadding()) {
                if (sub) Spacer(Modifier.height(12.dp)) else Head(model)
                pages(Modifier.weight(1f))
            }
        } else Column(Modifier.fillMaxSize().statusBarsPadding()) {
            Head(model)
            pages(Modifier.weight(1f).then(if (bar) Modifier.consumeWindowInsets(WindowInsets.navigationBars) else Modifier))
            if (bar) BottomBar(page, alert = model.usesPhone && model.access == false, onPage = onPage, onNew = onNew)
        }
        model.error?.let {
            Text(
                it,
                color = p.onToast,
                fontSize = 13.sp,
                modifier = Modifier
                    .align(Alignment.TopCenter)
                    .statusBarsPadding()
                    .padding(12.dp)
                    .clip(RoundedCornerShape(10.dp))
                    .background(p.toast)
                    .padding(12.dp),
            )
        }
    }
    }
}

/** The notice above the bottom bar. */
@Composable
private fun NoticeSpot(model: DayletModel, modifier: Modifier) {
    AnimatedVisibility(
        model.notice != null,
        enter = fadeIn(),
        exit = fadeOut(),
        modifier = modifier.navigationBarsPadding().imePadding().padding(16.dp).widthIn(max = NOTE_WIDTH),
    ) {
        model.notice?.let { n -> NoticeBar(n) { n.undo?.invoke(); model.notice = null } }
    }
}

private fun minutesNow(): Int = LocalTime.now().let { it.hour * 60 + it.minute }

/** Logo with magnifier (or the way back) and on the right the date/period or the page's title. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun Head(model: DayletModel) {
    val p = dl
    val page = model.page
    val day = model.day
    val sub = page != Page.Day && page != Page.Week
    val nightChrome = !sub && model.zoom == Zoom.Day && model.phase == DayPhase.Evening
    val phaseNight = p.phaseColors(DayPhase.Evening)
    val inkColor by animateColorAsState(if (nightChrome) phaseNight.ink else p.ink, tween(350), label = "headInk")
    val subColor by animateColorAsState(if (nightChrome) phaseNight.ink3 else p.ink3, tween(350), label = "headSub")
    val dotAccent by animateColorAsState(if (nightChrome) phaseNight.accent else p.accent, tween(350), label = "headDot")

    Row(
        Modifier.fillMaxWidth().padding(start = 8.dp, end = 14.dp, top = 8.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        // Wide, the logo stands in the rail: the head is only the title, on the left (kit `BREITE-FENSTER.md`, rule 10).
        val wide = LocalWide.current
        if (!wide) Logo(
            back = sub,
            label = if (!sub) "Suchen" else if (page.parent == Page.Settings) "Zurück zu Einstellungen" else "Zurück zum Tag",
            modifier = Modifier.alignByBaseline(),
            ink = inkColor,
            accent = dotAccent,
        ) {
            model.page = if (sub) page.parent else Page.Search
        }
        val title = if (page == Page.Free && model.invite != null) "Andere fragen" else TITLES[page]
        val variants = when {
            title != null -> listOf(title, title.substringBefore(" & ")).map { AnnotatedString(it) }
            day == null -> emptyList()
            else -> when (model.zoom) {
                Zoom.Month -> {
                    val mFirst = model.shownMonth
                    val year = Dates.parse(mFirst).year.toString()
                    listOf(headLine(Words.monthLong(mFirst), year))
                }
                Zoom.Week -> Words.weekRange(day.week.first().date, day.week.last().date).let {
                    listOf(headLine("KW ${day.weekNumber}", it), AnnotatedString(it))
                }
                Zoom.Day -> listOf(Words.weekdayLong(day.date), Words.weekday(day.date)).map {
                    headLine(it, Words.headDate(day.date, day.today))
                }
            }
        }
        val subHint = if (sub || day == null) null else when (model.zoom) {
            Zoom.Day -> (if (day.date == day.today) "Heute · " else "") + "Doppeltipp für Woche"
            Zoom.Week -> "Doppeltipp für Monat"
            Zoom.Month -> "Monatsansicht"
        }
        Box(Modifier.weight(1f), contentAlignment = if (wide) Alignment.CenterStart else Alignment.CenterEnd) {
            val choose = !sub && day != null
            Column(
                Modifier
                    .clip(RoundedCornerShape(8.dp))
                    .combinedClickable(
                        enabled = choose,
                        role = Role.Button,
                        onClickLabel = "Tag wählen",
                        onClick = { model.choosingDay = true },
                        onDoubleClick = { model.zoomOut() },
                    )
                    .padding(horizontal = 6.dp, vertical = 4.dp),
                horizontalAlignment = if (wide) Alignment.Start else Alignment.End,
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    HeadTitle(variants, inkColor, Modifier.weight(1f, fill = false))
                    if (choose) Arrow(Modifier.padding(start = 6.dp))
                }
                if (subHint != null) {
                    Row(
                        Modifier.padding(top = 2.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(5.dp),
                    ) {
                        Text(subHint, fontSize = 11.sp, color = subColor, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        ZoomDots(model.zoom, activeColor = dotAccent, mutedColor = subColor)
                    }
                }
            }
        }
    }
}

/** "**Freitag** 18. Dez" */
private fun headLine(strong: String, rest: String): AnnotatedString = buildAnnotatedString {
    withStyle(SpanStyle(fontWeight = FontWeight.Bold)) { append(strong) }
    append(" $rest")
}

/** The first of [variants] (longest first) that fits on one line; the last one is cut off if need be. */
@Composable
private fun HeadTitle(variants: List<AnnotatedString>, color: Color, modifier: Modifier) {
    if (variants.isEmpty()) return
    // dp, not sp: as large as the drawn name beside it, whatever the font scale
    val size = with(LocalDensity.current) { LogoTextSize.toSp() }
    val style = LocalTextStyle.current.merge(
        TextStyle(color = color, fontSize = size, lineHeight = size * 1.25f, letterSpacing = 0.sp, fontFamily = LogoFont),
    )
    val measurer = rememberTextMeasurer()
    BoxWithConstraints(modifier) {
        val text = variants.firstOrNull {
            measurer.measure(it, style, softWrap = false, maxLines = 1).size.width <= constraints.maxWidth
        } ?: variants.last()
        Text(text, style = style, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

/** A sideways swipe: to the left [onNext], to the right [onPrevious]; taps and scrolling stay as they are. */
internal fun Modifier.swipe(key: Any, onPrevious: () -> Unit, onNext: () -> Unit): Modifier = pointerInput(key) {
    var swiped = 0f
    detectHorizontalDragGestures(
        onDragStart = { swiped = 0f },
        onDragEnd = {
            if (swiped < -72.dp.toPx()) onNext()
            if (swiped > 72.dp.toPx()) onPrevious()
        },
    ) { _, dx -> swiped += dx }
}

/** Two fingers together zoom out (Day -> Week -> Month), apart zoom in (Month -> Week -> Day). */
internal fun Modifier.pinch(onOut: () -> Unit, onIn: () -> Unit): Modifier = pointerInput(Unit) {
    awaitEachGesture {
        awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
        var zoom = 1f
        var fired = false
        do {
            val e = awaitPointerEvent(PointerEventPass.Initial)
            if (e.changes.count { it.pressed } >= 2) {
                zoom *= e.calculateZoom()
                e.changes.forEach { it.consume() }
                if (!fired && zoom < 0.78f) { fired = true; onOut() }
                if (!fired && zoom > 1.28f) { fired = true; onIn() }
            }
        } while (e.changes.any { it.pressed })
    }
}

@Composable
private fun DayPage(model: DayletModel, day: Day, nowMinutes: Int) {
    val zoom = model.zoom
    // The week list's line for now and its free stretches move with the clock.
    LaunchedEffect(nowMinutes, zoom) { if (zoom == Zoom.Month) model.load() }

    val pinchMod = Modifier.fillMaxSize().pinch(onOut = { model.zoomOut() }, onIn = { model.zoomIn() })

    // Wide on standard Week level: sun band on the left, day list beside it.
    if (LocalWide.current && zoom == Zoom.Week) {
        BoxWithConstraints(pinchMod) {
            if (maxWidth >= TWO_COLUMNS) Row(Modifier.fillMaxSize()) {
                Column(Modifier.weight(0.42f).fillMaxHeight().verticalScroll(rememberScrollState())) { SunBand(model, day, nowMinutes) }
                Box(Modifier.width(1.dp).fillMaxHeight().background(dl.line))
                Box(Modifier.weight(0.58f).fillMaxHeight()) { DayList(model, day) }
            } else Column(Modifier.fillMaxSize()) {
                SunBand(model, day, nowMinutes)
                DayList(model, day)
            }
        }
        return
    }

    AnimatedContent(
        targetState = zoom,
        transitionSpec = {
            fadeIn(tween(220)) togetherWith fadeOut(tween(180))
        },
        modifier = pinchMod,
        label = "zoomLevel",
    ) { level ->
        Column(Modifier.fillMaxSize()) {
            when (level) {
                Zoom.Month -> {
                    MonthTopBand(model, day)
                    MonthWeekList(model, day)
                }
                Zoom.Week -> {
                    SunBand(model, day, nowMinutes)
                    DayList(model, day)
                }
                Zoom.Day -> {
                    DayTopBand(model, day)
                    DayPhaseDetails(model, day)
                }
            }
        }
    }
}

/**
 * The standard week sun band (constant height [ZOOM_BAND_HEIGHT]): header with KW and T|W|M pills,
 * 7-day week strip (double-tap zooms into day phases), sun bar with subtle hour ticks, and summary line.
 */
@Composable
private fun SunBand(model: DayletModel, day: Day, nowMinutes: Int) {
    val p = dl
    val isToday = day.date == day.today
    Column(
        Modifier
            .fillMaxWidth()
            .height(ZOOM_BAND_HEIGHT)
            .background(Brush.verticalGradient(listOf(p.band, lerp(p.band, p.bg, 0.42f))))
            .swipe(day.date, onPrevious = { model.step(-7) }, onNext = { model.step(7) }),
    ) {
        BandNavRow(
            label = buildAnnotatedString {
                withStyle(SpanStyle(fontWeight = FontWeight.Bold, color = p.accentInk)) { append("KW ${day.weekNumber}") }
                append(" · ${Words.weekRange(day.week.first().date, day.week.last().date)}")
            },
            prevLabel = "Vorige Woche",
            nextLabel = "Nächste Woche",
            zoom = Zoom.Week,
            inkColor = p.ink2,
            mutedColor = p.ink3,
            pillBg = p.ink.copy(alpha = 0.08f),
            pillActiveBg = p.bg,
            pillActiveInk = p.accentInk,
            onPrev = { model.step(-7) },
            onNext = { model.step(7) },
            onDoubleTapLabel = { model.zoomOut() },
            onZoom = { model.zoomTo(it) },
        )

        Spacer(Modifier.height(2.dp))

        WeekSlide(day) { shown ->
            Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp), horizontalArrangement = Arrangement.SpaceBetween) {
                for (d in shown.week) {
                    WeekStripDay(
                        d = d,
                        day = shown,
                        modifier = Modifier.weight(1f),
                        onClick = { model.select(d.date) },
                        onDoubleClick = {
                            model.select(d.date)
                            model.zoomTo(Zoom.Day)
                        },
                    )
                }
            }
        }

        Spacer(Modifier.weight(1f))

        Column {
            Column(Modifier.padding(start = 18.dp, end = 18.dp, bottom = 7.dp)) {
                SunBar(day.sun, shadow = day.open > 0, now = if (isToday) nowMinutes else null, height = 14)
                Row(
                    Modifier.fillMaxWidth().padding(top = 6.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    for (h in listOf("07", "12", "17", "22")) {
                        Text(h, fontSize = 10.sp, color = p.ink3.copy(alpha = 0.8f))
                    }
                }
                Spacer(Modifier.height(4.dp))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        if (day.source == "phone" && model.access == false) "" else Words.phrase(day.sun.phrase, isToday),
                        fontSize = 13.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = p.ink,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    if (day.open > 0) {
                        Box(Modifier.padding(start = 10.dp, end = 5.dp).size(7.dp).clip(CircleShape).background(p.shadow))
                        Text(
                            Words.shadowShort(day.open),
                            fontSize = 13.sp,
                            color = p.ink2,
                            maxLines = 1,
                            modifier = Modifier.semantics { contentDescription = Words.shadowCount(day.open) },
                        )
                    }
                }
            }
            HorizontalDivider(color = p.line)
        }
    }
}

/**
 * What was said about the entries of the day, or that nothing was said yet (unless the card in the
 * list asks just that). A tap opens the cards to change it.
 */
@Composable
private fun AbsenceMark(model: DayletModel, day: Day) {
    val p = dl
    val away = day.spans.any { it.away }
    val free = day.spans.any { it.free }
    val open = day.spans.any { !it.answered && !(it.uid == day.question?.uid && it.date == day.question.date) }
    if (!away && !free && !open) return
    var placing by remember(day.date) { mutableStateOf(false) }
    Column(Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(
            Modifier
                .heightIn(min = 32.dp)
                .clip(CircleShape)
                .background(p.bg)
                .border(1.dp, if (away || free) p.free else p.lineStrong, CircleShape)
                .clickable(role = Role.Button, onClickLabel = "Frei oder weg ändern") { placing = !placing }
                .padding(horizontal = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(5.dp),
        ) {
            if (away) {
                LineIcon(Icons.Train, size = 15.dp, color = p.ink)
                Text("Verreist", fontSize = 13.sp, color = p.ink)
            }
            if (away && free) Text("·", fontSize = 13.sp, color = p.ink)
            if (free) Text("$SUN Frei", fontSize = 13.sp, color = p.ink)
            if (!away && !free) Text("Einordnen", fontSize = 13.sp, color = p.ink2)
        }
        if (placing) {
            for (s in day.spans) AbsenceCard(s, day.today) { f, a ->
                placing = false
                model.answer(s, f, a)
            }
        }
    }
}

/**
 * Shows [content] for the week of [day]; when the week changes, the old one slides out and the new
 * one in from the side it comes from. Another day in the same week does not move anything.
 */
@Composable
internal fun WeekSlide(day: Day, modifier: Modifier = Modifier, content: @Composable (Day) -> Unit) {
    AnimatedContent(
        targetState = day,
        contentKey = { it.week.firstOrNull()?.date },
        transitionSpec = {
            val forward = (targetState.week.firstOrNull()?.date ?: "") > (initialState.week.firstOrNull()?.date ?: "")
            val sign = if (forward) 1 else -1
            (slideInHorizontally(tween(260)) { sign * it } + fadeIn(tween(260)))
                .togetherWith(slideOutHorizontally(tween(260)) { -sign * it } + fadeOut(tween(200)))
                .using(SizeTransform(clip = true))
        },
        modifier = modifier,
        label = "week",
    ) { shown -> content(shown) }
}

/** The bracket under days off, open upwards; it runs on into the neighbouring days. */
private fun DrawScope.bracket(color: Color, begins: Boolean, ends: Boolean) {
    val r = 6.dp.toPx()
    val y = size.height - 2.dp.toPx()
    val left = if (begins) size.width * 0.12f else 0f
    val right = if (ends) size.width * 0.88f else size.width
    val path = Path()
    if (begins) {
        path.moveTo(left, y - r)
        path.quadraticTo(left, y, left + r, y)
    } else path.moveTo(left, y)
    if (ends) {
        path.lineTo(right - r, y)
        path.quadraticTo(right, y, right, y - r)
    } else path.lineTo(right, y)
    drawPath(path, color, style = Stroke(2.dp.toPx()))
}

/** One day in the strip: weekday, number, a sun line as long as the free time, a dot for shadow. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun WeekStripDay(d: WeekDay, day: Day, modifier: Modifier, onClick: () -> Unit, onDoubleClick: () -> Unit) {
    val p = dl
    val selected = d.date == day.date
    val past = d.date < day.today
    val isToday = d.date == day.today
    Column(
        modifier
            .drawWithContent {
                drawContent()
                if (d.free) bracket(p.free, d.freeBegins, d.freeEnds)
            }
            .clip(RoundedCornerShape(10.dp))
            .background(if (selected) p.bg else Color.Transparent)
            .combinedClickable(role = Role.Button, onClick = onClick, onDoubleClick = onDoubleClick)
            .padding(top = 6.dp, bottom = 9.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(Words.weekdayMarked(d.date), fontSize = 12.sp, color = if (isToday || Dates.weekend(d.date)) p.accentInk else if (past) p.ink3 else p.ink2)
        Text(
            Words.dayOfMonth(d.date),
            fontSize = 16.sp,
            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
            color = if (past) p.ink3 else p.ink,
        )
        Spacer(Modifier.height(4.dp))
        Box(Modifier.fillMaxWidth(0.72f).height(3.dp), contentAlignment = Alignment.Center) {
            Box(
                Modifier
                    .fillMaxWidth(d.sun.freePercent.coerceIn(25, 100) / 100f)
                    .height(3.dp)
                    .clip(CircleShape)
                    .then(if (past) Modifier.background(p.lineStrong) else Modifier.background(p.sunBrush)),
            )
        }
        Spacer(Modifier.height(4.dp))
        Box(
            Modifier
                .size(4.dp)
                .clip(CircleShape)
                .background(if (d.open > 0 && !past) p.shadow else androidx.compose.ui.graphics.Color.Transparent),
        )
    }
}

/** The grip under the band: tap or pull down for the week, push up for the day. */
@Composable
private fun Handle(week: Boolean, onWeek: (Boolean) -> Unit) {
    val p = dl
    var pulled by remember { mutableStateOf(0f) }
    Box(
        Modifier
            .fillMaxWidth()
            .height(22.dp)
            .clickable(role = Role.Button) { onWeek(!week) }
            .semantics { contentDescription = if (week) "Woche einklappen" else "Woche aufziehen" }
            .pointerInput(week) {
                detectVerticalDragGestures(
                    onDragStart = { pulled = 0f },
                    onDragEnd = {
                        if (pulled > 24.dp.toPx()) onWeek(true)
                        if (pulled < -24.dp.toPx()) onWeek(false)
                    },
                ) { change, dy ->
                    change.consume()
                    pulled += dy
                }
            },
        contentAlignment = Alignment.Center,
    ) {
        Box(Modifier.width(36.dp).height(4.dp).clip(CircleShape).background(p.lineStrong))
    }
}

/**
 * The week as a list in the style of a calendar sheet: per day the weekday and date on the left, on
 * the right the appointments with the colour of their calendar, the free stretches between them and,
 * today, the line for now with the time. A tap opens the day; a sideways swipe changes the week.
 */
@Composable
private fun WeekList(day: Day, onStep: (Long) -> Unit, onSelect: (String) -> Unit) {
    WeekSlide(day, Modifier.fillMaxSize().swipe(day.date, onPrevious = { onStep(-7) }, onNext = { onStep(7) })) { shown ->
        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(start = 12.dp, end = 16.dp, top = 4.dp, bottom = 48.dp)) {
            items(shown.week, key = { it.date }) { d ->
                WeekListDay(d, shown, onSelect)
                HorizontalDivider(color = dl.line)
            }
        }
    }
}

@Composable
private fun WeekListDay(d: WeekDay, day: Day, onSelect: (String) -> Unit) {
    val p = dl
    val past = d.date < day.today
    val isToday = d.date == day.today
    Row(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(10.dp))
            .clickable { onSelect(d.date) }
            .alpha(if (past) 0.5f else 1f)
            .padding(vertical = 8.dp),
    ) {
        Column(Modifier.width(44.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            val ink = if (isToday) p.accentInk else p.ink
            Text(Words.weekdayMarked(d.date), fontSize = 12.sp, color = if (isToday || Dates.weekend(d.date)) p.accentInk else p.ink3)
            Text(Words.dayOfMonth(d.date), fontSize = 20.sp, lineHeight = 24.sp, fontWeight = FontWeight.Medium, color = ink)
            Box(
                Modifier
                    .padding(top = 3.dp)
                    .size(5.dp)
                    .clip(CircleShape)
                    .background(if (d.open > 0 && !past) p.shadow else androidx.compose.ui.graphics.Color.Transparent),
            )
        }
        Column(Modifier.weight(1f).padding(start = 8.dp)) {
            if (d.entries.isEmpty()) {
                Text("nichts", fontSize = 13.sp, color = p.ink3, modifier = Modifier.padding(top = 4.dp, bottom = 2.dp))
            }
            for (e in d.entries) {
                when (e) {
                    is SheetEntry.Event -> SheetEvent(e)
                    is SheetEntry.Free -> Text(
                        "\u2600\uFE0E " + Words.free(e.from, e.until, d.sun.frameStart, d.sun.frameEnd),
                        fontSize = 12.sp,
                        color = p.accentInk,
                        modifier = Modifier.padding(start = 11.dp, top = 1.dp, bottom = 1.dp),
                    )
                    is SheetEntry.Now -> NowLine(e.time)
                }
            }
        }
    }
}

/** One appointment: a stroke in its calendar's colour, the time, the title, the open preparations. */
@Composable
private fun SheetEvent(e: SheetEntry.Event) {
    val p = dl
    val stroke = when {
        e.birthday -> p.accent
        e.color != null -> runCatching { androidx.compose.ui.graphics.Color(android.graphics.Color.parseColor(e.color)) }
            .getOrDefault(p.lineStrong)
        else -> p.lineStrong
    }
    Row(
        Modifier.fillMaxWidth().padding(vertical = 2.dp).height(IntrinsicSize.Min).alpha(if (e.past || e.paused) 0.5f else 1f),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.width(3.dp).fillMaxHeight().clip(RoundedCornerShape(2.dp)).background(stroke))
        Text(
            e.slot?.start ?: "ganzt.",
            fontSize = 12.sp,
            color = p.ink3,
            modifier = Modifier.padding(start = 8.dp).width(44.dp),
        )
        Text(
            e.title,
            fontSize = 14.sp,
            textDecoration = if (e.paused) TextDecoration.LineThrough else null,
            color = p.ink,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f, fill = false).padding(vertical = 2.dp),
        )
        if (e.open > 0) {
            Box(Modifier.padding(start = 6.dp, end = 4.dp).size(6.dp).clip(CircleShape).background(p.shadow))
            Text("${e.open} offen", fontSize = 12.sp, color = p.ink3, maxLines = 1)
        }
    }
}

/** Today's line for now, the time at its right end. */
@Composable
private fun NowLine(time: String) {
    val p = dl
    Row(Modifier.fillMaxWidth().padding(vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        Canvas(Modifier.weight(1f).height(8.dp)) {
            val y = size.height / 2
            drawCircle(p.ink, 4.dp.toPx(), Offset(4.dp.toPx(), y))
            drawLine(p.ink, Offset(4.dp.toPx(), y), Offset(size.width, y), 2.dp.toPx())
        }
        Text(time, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = p.ink, modifier = Modifier.padding(start = 6.dp))
    }
}

/** Suggestion, *Heute* and *Voraus*; swiping sideways changes the day. */
@Composable
private fun DayList(model: DayletModel, day: Day) {
    val p = dl
    val viewedName = Words.dayName(day.date, day.today)
    val noAccess = day.source == "phone" && model.access == false
    val list = rememberLazyListState()
    // Come from a reminder: the event into view, marked for a moment. The events may still be read.
    val focused = day.agenda.indexOfFirst { it.uid == model.focus }
    // a preparation stands under its event; one for a later day stands for itself
    val own = day.due.filter { d -> d.eventDate == day.date && day.agenda.any { it.uid == d.uid } }
    val others = day.due - own.toSet()
    LaunchedEffect(model.focus, day.date, focused >= 0) {
        if (focused < 0) return@LaunchedEffect
        // before it: the cards, if any
        val row = listOf(noAccess, day.lost != null || day.question != null || day.suggestion != null).count { it } + focused
        val seen = list.layoutInfo.let { l -> l.visibleItemsInfo.any { it.index == row && it.offset + it.size <= l.viewportEndOffset } }
        if (!seen) list.animateScrollToItem(row)
        delay(4_000)
        model.focus = null
    }
    val contentBg = if (p.dark) lerp(p.bg, Color.Black, 0.22f) else lerp(p.bg, p.panel, 0.6f)
    LazyColumn(
        Modifier
            .fillMaxSize()
            .background(contentBg)
            .swipe(day.date, onPrevious = { model.step(-1) }, onNext = { model.step(1) })
            .imePadding(),
        state = list,
        contentPadding = PaddingValues(start = 20.dp, end = 10.dp, top = 12.dp, bottom = 24.dp),
    ) {
        if (noAccess) {
            item(key = "access") {
                Box(Modifier.padding(end = 10.dp, bottom = 12.dp)) { AccessCard() }
            }
        }
        item(key = "absence-mark") {
            AbsenceMark(model, day)
        }
        val lost = day.lost
        if (lost != null) {
            item(key = "lost") {
                Box(Modifier.padding(end = 10.dp, bottom = 8.dp)) { LostCard(lost, day.today) { model.settle(lost, it) } }
            }
        }
        val question = day.question.takeIf { lost == null }
        if (question != null) {
            item(key = "question") {
                Box(Modifier.padding(end = 10.dp, bottom = 8.dp)) {
                    AbsenceCard(question, day.today) { free, away -> model.answer(question, free, away) }
                }
            }
        }
        day.suggestion?.takeIf { question == null && lost == null }?.let { s ->
            item(key = "suggestion") {
                Box(Modifier.padding(end = 10.dp, bottom = 8.dp)) {
                    SuggestionCard(s, onAccept = { model.accept(s, it) }, onDismiss = { model.dismiss(s) })
                }
            }
        }
        items(day.agenda.size, key = { "a$it" }) { i ->
            val a = day.agenda[i]
            AgendaRow(model, day, a)
            if (day.agenda.indexOfFirst { it.uid == a.uid } == i) {
                for (e in own.filter { it.uid == a.uid }) {
                    Box(Modifier.padding(start = TIME)) { PrepRow(e.title, e.done, box = 32.dp, onToggle = { model.toggle(e.id) }, onOpen = { model.openPrep(e.id) }) }
                }
            }
        }
        for (r in model.rounds) {
            val here = r.offers.filter { day.date in it.first..it.last }
            items(here.size, key = { "o${r.id}/$it" }) { i -> OfferedRow(r.title, here[i]) { model.viewing = r.id } }
        }
        items(others, key = { "d" + it.id }) { e ->
            PrepRow(
                title = e.title,
                done = e.done,
                note = if (e.eventDate == day.date) e.event
                else "${e.event}, ${if (e.eventDate == Dates.shift(day.today, 1)) "morgen" else Words.dayAndMonth(e.eventDate, day.today)}",
                box = TIME,
                down = e.intended && e.eventDate != day.date && !e.done,
                onToggle = { model.toggle(e.id) },
                onOpen = { model.openPrep(e.id) },
                onDown = { model.intend(e.id, null) },
            )
        }
        if (day.ahead.isNotEmpty()) {
            item(key = "voraus") {
                Column(Modifier.padding(end = 10.dp)) {
                    if (day.agenda.isNotEmpty() || others.isNotEmpty()) HorizontalDivider(Modifier.padding(top = 14.dp), color = p.line)
                    Text("Voraus", fontSize = 13.sp, color = p.ink3, modifier = Modifier.padding(top = 12.dp, bottom = 4.dp))
                }
            }
        }
        items(day.ahead, key = { "g" + it.uid + it.date }) { g -> AheadCard(model, day, g, viewedName) }
        if (day.source == "example") {
            item(key = "status") {
                Text(
                    "Beispieldaten · noch kein Kalender verbunden",
                    fontSize = 13.sp,
                    color = p.ink3,
                    modifier = Modifier.padding(top = 20.dp).clickable { model.page = Page.Connections },
                )
            }
        }
    }
}

/**
 * The column on the left edge of the day: times, the days under *Voraus*, boxes that stand for
 * themselves. It grows with the type.
 */
internal val TIME: Dp @Composable get() = with(LocalDensity.current) { 16.sp.toDp() * 3.9f }

/** One appointment: when it starts, what it is, below it until when and where. A tap shows it. */
@Composable
internal fun AgendaRow(
    model: DayletModel,
    day: Day,
    a: AgendaEntry,
    ink: Color = dl.ink,
    ink3: Color = dl.ink3,
    accentSoft: Color = dl.accentSoft,
) {
    val mark by animateColorAsState(if (a.uid == model.focus) accentSoft else accentSoft.copy(alpha = 0f), label = "focus")
    Row(
        Modifier
            .fillMaxWidth()
            .drawBehind {
                // reaches a little past the text, which stays in its column
                val r = 8.dp.toPx()
                drawRoundRect(mark, Offset(-r, 0f), Size(size.width + r, size.height), CornerRadius(r, r))
            }
            .clickable(enabled = model.usesPhone, role = Role.Button, onClickLabel = "Termin ansehen") {
                model.openEvent(a.calendar, a.uid, a.date, a.own, a.title)
            }
            .heightIn(min = 44.dp)
            .padding(vertical = 9.dp)
            .alpha(if (a.past || a.paused) 0.5f else 1f),
    ) {
        Text(a.slot?.start.orEmpty(), fontSize = 16.sp, color = ink, maxLines = 1, softWrap = false, modifier = Modifier.width(TIME).alignByBaseline())
        Column(Modifier.weight(1f).alignByBaseline()) {
            Text(
                a.title, fontSize = 16.sp, fontWeight = FontWeight.Medium, color = ink,
                textDecoration = if (a.paused) TextDecoration.LineThrough else null,
            )
            val below = Words.below(a, day.today)
            if (below.isNotEmpty()) Text(below, fontSize = 13.sp, lineHeight = 18.sp, color = ink3, maxLines = 2, overflow = TextOverflow.Ellipsis)
        }
    }
}

/** One event under *Voraus*: its day, its title, its preparations and the offer to learn the type. */
@Composable
private fun AheadCard(model: DayletModel, day: Day, g: AheadGroup, viewedName: String) {
    val p = dl
    Column(Modifier.fillMaxWidth().padding(vertical = 2.dp).alpha(if (g.open == 0) 0.6f else 1f)) {
        Row(
            Modifier
                .fillMaxWidth()
                .clickable(enabled = model.usesPhone, role = Role.Button, onClickLabel = "Termin ansehen") {
                    model.openEvent(g.calendar, g.uid, g.date, g.slot, g.title)
                }
                .heightIn(min = 40.dp)
                .padding(vertical = 8.dp),
        ) {
            Text(
                "${Words.weekday(g.date)} ${Words.dayOfMonth(g.date)}.",
                fontSize = 16.sp, color = p.ink, maxLines = 1, softWrap = false, modifier = Modifier.width(TIME).alignByBaseline(),
            )
            Column(Modifier.weight(1f).alignByBaseline()) {
                Text(g.title, fontSize = 16.sp, fontWeight = FontWeight.Medium, color = p.ink)
                if (g.away) Text("während du weg bist", fontSize = 13.sp, color = p.ink3)
            }
        }
        Column(Modifier.padding(start = TIME)) {
            for (prep in g.preparations) {
                val dueThere = prep.hint is Hint.DueOnDay || (prep.hint is Hint.Intended && prep.hint.date == day.date)
                PrepRow(
                    title = prep.title,
                    done = prep.done,
                    note = Words.hint(prep.hint, day.date, day.today),
                    noteAccent = prep.hint is Hint.DueOnDay || prep.hint is Hint.Possible,
                    up = if (dueThere) "" else viewedName,
                    box = 32.dp,
                    onToggle = { model.toggle(prep.id) },
                    onOpen = { model.openPrep(prep.id) },
                    onUp = { model.intend(prep.id, day.date) },
                )
            }
            if (g.learn && g.preparations.isNotEmpty()) {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    Text("Für jeden „${g.title}“ merken?", fontSize = 13.sp, color = p.ink2, modifier = Modifier.weight(1f))
                    Quiet("Als Typ merken", "Als Typ merken", { model.learn(g) }, color = p.accentInk)
                }
            }
        }
    }
}

/** A field for a new preparation; *Fertig* on the keyboard adds it. */
@Composable
fun InlineAdd(placeholder: String = "Neue Vorbereitung …", onAdd: (String) -> Unit) {
    val p = dl
    var text by remember { mutableStateOf("") }
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }
    Row(Modifier.fillMaxWidth().padding(vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        BasicTextField(
            text,
            { text = it },
            singleLine = true,
            textStyle = TextStyle(fontSize = 15.sp, color = p.ink),
            cursorBrush = SolidColor(p.accent),
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(onDone = { if (text.isNotBlank()) onAdd(text.trim()) }),
            modifier = Modifier.weight(1f).focusRequester(focus),
            decorationBox = { inner ->
                Box(
                    Modifier
                        .clip(RoundedCornerShape(10.dp))
                        .background(p.raised)
                        .padding(horizontal = 12.dp, vertical = 11.dp),
                ) {
                    if (text.isEmpty()) Text(placeholder, fontSize = 15.sp, color = p.ink3)
                    inner()
                }
            },
        )
        Spacer(Modifier.width(8.dp))
        Fill("Dazu", { onAdd(text.trim()) }, enabled = text.isNotBlank())
    }
}

/** Daylet may not read calendars and contacts yet: why it needs them, and the way there. */
@Composable
private fun AccessCard() {
    val p = dl
    val ask = LocalAskAccess.current
    Column(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(p.raised)
            .border(1.dp, p.line, RoundedCornerShape(14.dp))
            .padding(16.dp),
    ) {
        Text("Kalender und Kontakte", fontSize = 15.sp, fontWeight = FontWeight.SemiBold, color = p.ink)
        Text(
            "Daylet liest Termine und Geburtstage vom Handy, um zu zeigen, was sie noch brauchen. " +
                "Geändert wird dort nur, was du in Daylet bearbeitest.",
            fontSize = 14.sp,
            color = p.ink2,
            lineHeight = 20.sp,
            modifier = Modifier.padding(top = 4.dp, bottom = 12.dp),
        )
        Fill("Zugriff erlauben", ask)
    }
}
