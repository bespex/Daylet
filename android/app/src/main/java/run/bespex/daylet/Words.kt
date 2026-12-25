package run.bespex.daylet

import java.time.LocalDate
import java.time.LocalDateTime
import java.time.LocalTime
import java.time.format.DateTimeFormatter
import java.util.Locale

// How Daylet says things: the sentence under the sun bar, the hints under *Voraus*, dates. The core
// only says what kind of thing it is (app-beschreibung.md §2); this is the twin of the desktop's
// `desktop/src/lib/words.ts`. German for now; English comes with i18n.

object Dates {
    fun parse(date: String): LocalDate = LocalDate.parse(date)

    fun shift(date: String, days: Long): String = parse(date).plusDays(days).toString()

    /** Saturday or Sunday. */
    fun weekend(date: String): Boolean = parse(date).dayOfWeek.value >= 6
}

object Words {
    private val WEEKDAYS = listOf("Mo", "Di", "Mi", "Do", "Fr", "Sa", "So")
    private val MONTH = DateTimeFormatter.ofPattern("MMMM", Locale.GERMAN)
    private val WEEKDAY = DateTimeFormatter.ofPattern("EEEE", Locale.GERMAN)
    private val MONTHS = listOf("Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez")

    /** "Mo", "Di", … */
    fun weekday(date: String): String = WEEKDAYS[Dates.parse(date).dayOfWeek.value - 1]

    /** The weekday where the weekend is marked: "Mo" … "Fr", "SA", "SO". */
    fun weekdayMarked(date: String): String = weekday(date).let { if (Dates.weekend(date)) it.uppercase() else it }

    /** "17" */
    fun dayOfMonth(date: String): String = Dates.parse(date).dayOfMonth.toString()

    /** Why the account or the sync did not work (`daylet_view::problem`). */
    fun problem(p: SyncProblem): String = when (p.kind) {
        "address" -> "Diese Adresse geht nicht. Sie muss mit https:// beginnen."
        "network" -> "Der Server ist nicht erreichbar. Prüfe deine Internetverbindung."
        "unauthorized" -> "Benutzername oder Passwort stimmt nicht. Viele Anbieter verlangen ein eigenes Anwendungspasswort."
        "notFound" -> "Unter dieser Adresse gibt es keinen Kalender. Dein Anbieter nennt die Adresse für CalDAV."
        "noLists" -> "Dein Anbieter lässt Daylet keine Aufgabenlisten anlegen. Lege dort zwei Aufgabenlisten mit den Namen " +
            "„Daylet“ und „Daylet · Typen“ an, dann findet Daylet sie."
        "keyring" -> "Das Passwort lässt sich auf dem Handy nicht speichern oder lesen. Trenne das Konto und verbinde es neu."
        "server" -> "Der Server antwortet anders als erwartet (${p.detail})."
        else -> "Daylet konnte das nicht speichern (${p.detail})."
    }

    /** How the sync stands. */
    fun syncState(s: SyncStatus): String {
        val last = if (s.on != null && s.at != null) "${shortDate(s.on)} um ${s.at} Uhr" else ""
        val problem = s.problem ?: return if (last.isEmpty()) "Noch nicht abgeglichen." else "Abgeglichen $last."
        val waiting = when (s.waiting) {
            0 -> ""
            1 -> " Eine Änderung wartet."
            else -> " ${s.waiting} Änderungen warten."
        }
        return problem(problem) + waiting + if (last.isEmpty()) "" else " Zuletzt abgeglichen $last."
    }

    /** "Do, 17.12." */
    fun shortDate(date: String): String {
        val d = Dates.parse(date)
        return "${weekday(date)}, ${d.dayOfMonth}.${d.monthValue}."
    }

    /** "Montag", "Dienstag", … */
    fun weekdayLong(date: String): String = Dates.parse(date).format(WEEKDAY)

    /** Behind the weekday in the head: "18. Dez"; another year is added ("5. Jan 2027"). */
    fun headDate(date: String, today: String): String {
        val d = Dates.parse(date)
        val year = if (d.year != Dates.parse(today).year) " ${d.year}" else ""
        return "${d.dayOfMonth}. ${MONTHS[d.monthValue - 1]}$year"
    }

    /** "Heute", "Morgen" or "Do 17." – the target of ↑ and of a resolution. */
    fun dayName(date: String, today: String): String = when (date) {
        today -> "Heute"
        Dates.shift(today, 1) -> "Morgen"
        else -> "${weekday(date)} ${dayOfMonth(date)}."
    }

    /** "16" for 16:00, "15:30" otherwise. */
    fun clock(hhmm: String): String {
        val (h, m) = hhmm.split(":")
        return if (m == "00") h.toInt().toString() else "${h.toInt()}:$m"
    }

    /** The sentence under the bar. */
    fun phrase(p: Phrase, today: Boolean): String = when (p) {
        Phrase.WholeDay -> "Ganzer Tag frei"
        Phrase.MostlyFree -> "Fast ganzer Tag frei"
        is Phrase.FreeFrom -> when (p.part) {
            "afternoon" -> "Freier Nachmittag ab ${clock(p.from)} Uhr"
            "evening" -> "Freier Abend ab ${clock(p.from)} Uhr"
            else -> "Ab ${clock(p.from)} Uhr alles frei"
        }
        // "Vormittag" only when it is one: free until early afternoon at most
        is Phrase.FreeUntil ->
            if (p.part == "morning" && p.until <= "13:00") "Vormittag frei bis ${clock(p.until)} Uhr"
            else "Frei bis ${clock(p.until)} Uhr"
        is Phrase.FreeBetween -> "Frei von ${clock(p.from)} bis ${clock(p.until)} Uhr"
        Phrase.Busy -> if (today) "Kaum Luft heute" else "Kaum Luft"
        Phrase.DayOver -> ""
    }

    /** "noch 2 Schatten offen" */
    fun shadowCount(open: Int): String = if (open == 0) "schattenfrei" else "noch $open Schatten offen"

    /**
     * A free stretch in the week list: "den ganzen Tag frei", "frei bis 11" from the frame's start, "frei ab 15:30" to
     * its end, else "frei 12:40–14:30".
     */
    fun free(from: String, until: String, frameStart: Int, frameEnd: Int): String {
        fun minutes(hhmm: String) = hhmm.split(":").let { it[0].toInt() * 60 + it[1].toInt() }
        return when {
            minutes(from) <= frameStart && minutes(until) >= frameEnd -> "den ganzen Tag frei"
            minutes(from) <= frameStart -> "frei bis ${clock(until)}"
            minutes(until) >= frameEnd -> "frei ab ${clock(from)}"
            else -> "frei ${clock(from)}–${clock(until)}"
        }
    }

    /** "14.–20. Dez", over a month's end "28. Dez – 3. Jan". */
    fun weekRange(first: String, last: String): String {
        val a = Dates.parse(first)
        val b = Dates.parse(last)
        return if (a.monthValue == b.monthValue) "${a.dayOfMonth}.–${b.dayOfMonth}. ${MONTHS[b.monthValue - 1]}"
        else "${a.dayOfMonth}. ${MONTHS[a.monthValue - 1]} – ${b.dayOfMonth}. ${MONTHS[b.monthValue - 1]}"
    }

    /** The short form beside the sentence under the bar: "3 offen", "schattenfrei". */
    fun shadowShort(open: Int): String = if (open == 0) "schattenfrei" else "$open offen"

    fun lead(lead: Lead): String = when (lead) {
        Lead.SameDay -> "am Tag"
        Lead.DayBefore -> "am Vortag"
        Lead.ThreeDays -> "ab 3 Tagen vorher"
        Lead.OneWeek -> "ab 1 Woche vorher"
    }

    /** The small note behind a preparation under *Voraus*; empty for none. */
    fun hint(h: Hint, today: String): String = when (h) {
        Hint.None -> ""
        is Hint.Intended -> "für ${dayName(h.date, today)}"
        Hint.Possible -> "jetzt möglich"
        is Hint.ByLead -> lead(h.lead)
    }

    /** Why Daylet suggests something: „erkannt über Kontakte“. */
    fun reason(r: Reason): String = when (r) {
        Reason.Contacts -> "erkannt über Kontakte"
        is Reason.Calendar -> "erkannt über den Kalender"
        is Reason.Keyword -> "erkannt am Wort „${r.word}“"
    }

    /** "15 Minuten vorher", "zum Beginn", "keine": a reminder before an appointment. */
    fun before(minutes: Int?): String = when {
        minutes == null -> "keine"
        minutes == 0 -> "zum Beginn"
        minutes % 1440 == 0 -> if (minutes == 1440) "1 Tag vorher" else "${minutes / 1440} Tage vorher"
        minutes % 60 == 0 -> if (minutes == 60) "1 Stunde vorher" else "${minutes / 60} Stunden vorher"
        else -> "$minutes Minuten vorher"
    }

    /** A reminder before an all-day event, counted from its midnight: "am Vorabend, 18:00". */
    fun beforeDay(minutes: Int): String {
        val days = Math.floorDiv(minutes + 1439, 1440)
        val clock = Math.floorMod(-minutes, 1440).let { "%02d:%02d".format(Locale.ROOT, it / 60, it % 60) }
        return when {
            days <= 0 -> "am Tag, $clock"
            days == 1 -> "am Vortag, $clock"
            days == 7 -> "1 Woche vorher, $clock"
            else -> "$days Tage vorher, $clock"
        }
    }

    /** "Freitag, 18. Dezember"; another year is added. */
    fun longDay(date: String, today: String): String {
        val d = Dates.parse(date)
        val year = if (d.year != Dates.parse(today).year) " ${d.year}" else ""
        return "${weekdayLong(date)}, ${d.dayOfMonth}. ${d.format(MONTH)}$year"
    }

    /** Beside "Heute" the whole date, beside "Mittwoch" the rest of it: "23. Dezember". */
    fun whichDay(date: String, today: String): String =
        longDay(date, today).let { if (spokenDay(date, today) == weekdayLong(date)) it.substringAfter(", ") else it }

    /** "Januar 2027" */
    fun month(date: String): String = Dates.parse(date).let { "${it.format(MONTH)} ${it.year}" }

    /** "Jan", "Feb", … */
    fun monthShort(month: Int): String = MONTHS[month - 1]

    /** "Januar", "Februar", … */
    fun monthLong(date: String): String = Dates.parse(date).format(MONTH)

    /** "Heute", "Morgen" or the weekday: how one would say it. */
    fun spokenDay(date: String, today: String): String = when (date) {
        today -> "Heute"
        Dates.shift(today, 1) -> "Morgen"
        else -> weekdayLong(date)
    }

    /** "Sa 19. Dez" */
    fun dayAndMonth(date: String, today: String): String = "${weekday(date)} ${headDate(date, today)}"

    /** How many of the calendars count. */
    fun calendars(chosen: Int, all: Int): String = when {
        all == 0 -> "Keine Kalender gefunden"
        chosen < all -> "$chosen von $all Kalendern zählen"
        all == 1 -> "1 Kalender zählt"
        all == 2 -> "Beide Kalender zählen"
        else -> "Alle $all Kalender zählen"
    }

    /** Why Daylet offers a place: whose address it is, or that it was there before. */
    fun placeSource(o: PlaceOffer): String = o.contact?.let { "$it, aus dem Adressbuch" } ?: "wie schon einmal"

    /** Minutes since midnight as "14:30". */
    fun clockOf(minutes: Int): String = "%02d:%02d".format(Locale.ROOT, minutes / 60, minutes % 60)

    /** "Heute, 14:30 – 15:30", "Morgen, ganztägig", "Freitag, 22:00 – Sa 19. Dez, 07:00" */
    fun when_(t: EventTime, today: String): String {
        val day = spokenDay(t.first, today)
        val last = dayAndMonth(t.last, today)
        return when {
            t.allDay -> if (t.last == t.first) "$day, ganztägig" else "$day bis $last"
            t.first != t.last -> "$day, ${t.from} – $last, ${t.until}"
            t.from == t.until -> "$day, ${t.from}"
            else -> "$day, ${t.from} – ${t.until}"
        }
    }

    /** Below the bar an event is placed on: whether it fits there. */
    fun fit(t: EventTime, clashes: List<String>, now: LocalDateTime): String = when {
        t.last < now.toLocalDate().toString() -> "Dieser Tag ist schon vorbei."
        t.allDay -> ""
        Dates.parse(t.last).atTime(LocalTime.parse(t.until)) <= now -> "Diese Zeit ist schon vorbei."
        clashes.isNotEmpty() -> "Überschneidet sich mit: ${clashes.joinToString(", ")}"
        else -> "Passt, da ist frei."
    }

    /** "wöchentlich": the repetition of a new event, by its `RRULE`. */
    fun rule(rule: String?): String = when (rule) {
        "FREQ=DAILY" -> "täglich"
        "FREQ=WEEKLY" -> "wöchentlich"
        "FREQ=MONTHLY" -> "monatlich"
        "FREQ=YEARLY" -> "jährlich"
        else -> "wiederholt sich nie"
    }

    /** "jeden Freitag": a series, as the core names it. */
    fun repeats(kind: String, date: String): String = when (kind) {
        "daily" -> "jeden Tag"
        "weekly" -> "jeden ${weekdayLong(date)}"
        "monthly" -> "jeden Monat"
        "yearly" -> "jedes Jahr"
        else -> "wiederholt sich"
    }

    /** "Alle Freitage": the whole series as a choice. */
    fun wholeSeries(kind: String, date: String): String = when (kind) {
        "daily" -> "Alle Tage"
        "weekly" -> "Alle ${weekdayLong(date)}e"
        else -> "Alle Termine der Serie"
    }

    /** "45 Min", "1 Std", "1 Std 30 Min" */
    fun length(minutes: Long): String = listOfNotNull(
        (minutes / 60).takeIf { it > 0 }?.let { "$it Std" },
        (minutes % 60).takeIf { it > 0 || minutes == 0L }?.let { "$it Min" },
    ).joinToString(" ")

    /** On a button: "30 Min", "1½ Std", "2 Std". */
    fun shortLength(minutes: Int): String = when {
        minutes < 60 -> "$minutes Min"
        minutes % 60 == 30 -> "${minutes / 60}½ Std"
        else -> length(minutes.toLong())
    }

    /** The beginning *Frei* looks from: "ab jetzt", "ab Aug 2027", "ab 24. Mär 2027". */
    fun freeFrom(from: LocalDate?, today: LocalDate): String = when {
        from == null -> "ab jetzt"
        from.dayOfMonth == 1 -> "ab ${monthShort(from.monthValue)} ${from.year}"
        else -> "ab ${headDate(from.toString(), today.toString())}"
    }

    /** The week from [monday] on: "Diese Woche", "Nächste Woche", "4.–10. Jan 2027". */
    fun freeWeek(monday: LocalDate, today: LocalDate): String {
        val last = monday.plusDays(6)
        return when {
            today in monday..last -> "Diese Woche"
            today.plusWeeks(1) in monday..last -> "Nächste Woche"
            else -> weekRange(monday.toString(), last.toString()) + if (last.year != today.year) " ${last.year}" else ""
        }
    }

    /** "Di 5.1."; the week above says the year. */
    fun freeDay(date: String, today: LocalDate): String =
        if (date == today.toString()) "Heute" else Dates.parse(date).let { "${weekday(date)} ${it.dayOfMonth}.${it.monthValue}." }

    /** "ganzer Tag", "ab 18 Uhr", "18–19:30 Uhr" */
    fun freeSpan(t: FreeTime, window: FreeWindow): String {
        val from = clock(clockOf(t.from))
        return when {
            t.allDay -> "ganzer Tag"
            // an evening ends when one likes
            window == FreeWindow.Evening && t.until >= 22 * 60 -> "ab $from Uhr"
            else -> "$from–${clock(clockOf(t.until))} Uhr"
        }
    }

    /** "Sommerurlaub · davor Arbeit bis 17" */
    fun beside(t: FreeTime): String = (
        listOfNotNull(t.offered?.let { "angeboten: $it" }) + t.wholeDay + listOfNotNull(
            t.after?.let { "davor ${it.title} bis ${clock(clockOf(it.at))}" }
                ?: t.before?.let { "danach ${it.title} um ${clock(clockOf(it.at))}" },
        )
    ).joinToString(" · ")

    // ---- asking others ---------------------------------------------------------------------------

    /** What a round is about if nobody said. */
    const val SOMETHING = "Treffen"

    /** "Di 29.12.", with the year when it is far away: "Fr 24.12.2027". */
    fun offerDay(date: String, today: LocalDate): String {
        val d = Dates.parse(date)
        return "${weekday(date)} ${d.dayOfMonth}.${d.monthValue}.${if (d > today.plusMonths(9)) "${d.year}" else ""}"
    }

    /** "18–20 Uhr", "ganzer Tag" */
    fun offerSpan(t: EventTime): String = when {
        t.allDay && t.last != t.first -> "bis ${Dates.parse(t.last).let { "${weekday(t.last)} ${it.dayOfMonth}.${it.monthValue}." }}"
        t.allDay -> "ganzer Tag"
        t.from == t.until && t.first == t.last -> "${clock(t.from)} Uhr"
        else -> "${clock(t.from)}–${if (t.until == "00:00") "24" else clock(t.until)} Uhr"
    }

    /** An offer on a small button: the day, or the time too where a day is offered twice. */
    fun offerShort(offers: List<EventTime>, i: Int, today: LocalDate): String {
        val t = offers[i]
        val twice = !t.allDay && offers.count { it.first == t.first } > 1
        return if (twice) "${weekday(t.first)} ${clock(t.from)} Uhr" else offerDay(t.first, today)
    }

    /** The question to the others, as text for any chat. */
    fun askOthers(title: String, offers: List<EventTime>, today: LocalDate): String {
        val what = title.trim().ifEmpty { SOMETHING }
        val times = offers.map { "${offerDay(it.first, today)} ${offerSpan(it)}" }
        times.singleOrNull()?.let { return "$what: Passt es euch $it?" }
        return "$what: Wann passt es euch?\n" +
            times.withIndex().joinToString("\n") { (i, t) -> "${i + 1}) $t" } + "\nSchreibt einfach die Nummern."
    }

    /** What the others hear once it is settled. */
    fun decided(title: String, t: EventTime, today: LocalDate): String =
        "$title: Es wird ${offerDay(t.first, today)} ${offerSpan(t)}. Bis dann!"

    /** "2 Antworten · Mo 4.1. passt allen bisher" */
    fun roundState(r: Round, today: LocalDate): String {
        val n = r.answers.size
        if (r.over) return "Alle Zeiten sind vorbei"
        if (n == 0) return "noch keine Antwort"
        val best = r.best.firstOrNull()
        val suits = r.answers.count { best in it.suits }
        return (if (n == 1) "1 Antwort" else "$n Antworten") + " · " + when {
            best == null -> "nichts passt bisher"
            r.best.size > 1 -> "${r.best.size} Zeiten gleichauf"
            else -> "${offerDay(r.offers[best].first, today)} passt" + if (n == 1) "" else if (suits == n) " allen bisher" else " $suits von $n"
        }
    }

    /** Below an offer: who can. */
    fun whoCan(r: Round, i: Int): String = r.answers.filter { i in it.suits }.joinToString(", ") { it.name }
        .ifEmpty { if (r.answers.isEmpty()) "noch offen" else "passt bisher niemandem" }

    fun goOn(n: Int): String = when (n) {
        0 -> "Weiter"
        1 -> "Weiter mit 1 Zeit"
        else -> "Weiter mit $n Zeiten"
    }

    fun nothingFree(window: FreeWindow, minutes: Int): String =
        if (window == FreeWindow.WholeDay) "kein ganzer Tag frei" else "nichts frei für ${shortLength(minutes)}"

    /** "am Vorabend", "am Tag", "nie" */
    fun noticeDay(on: String): String = when (on) {
        "eve" -> "am Vorabend"
        "day" -> "am Tag"
        else -> "nie"
    }

    /**
     * The line under the title of a reminder: "10:00–11:00 · Marktplatz 1", "Sa, 19.12.". Never "morgen": the
     * message may still stand there the day after.
     */
    fun noticeText(m: NoticeMessage, today: String): String = if (m.evening) m.open.joinToString(", ") { openPrep(it, today) } else listOfNotNull(
        if (m.date != today) shortDate(m.date) else if (m.slot == null) "Heute" else null,
        m.slot?.let { if (it.start == it.end) it.start else "${it.start}–${it.end}" },
        m.place.lineSequence().first().trim().ifEmpty { null },
    ).joinToString(" · ")

    fun noticeTitle(m: NoticeMessage): String = when {
        !m.evening -> m.title
        m.open.size == 1 -> "Heute noch offen"
        else -> "Heute noch offen: ${m.open.size}"
    }

    /** "Geschenk besorgen (Lea, morgen)"; the message in the evening goes at midnight, so *morgen* stays true. */
    fun openPrep(p: OpenPrep, today: String): String {
        val day = when (p.date) {
            today -> "heute"
            Dates.shift(today, 1) -> "morgen"
            else -> dayAndMonth(p.date, today)
        }
        return "${p.title} (${p.event}, $day)"
    }

    /** On a lock screen that hides contents. */
    fun noticePublic(m: NoticeMessage): String = when {
        m.evening -> "Vorbereitungen offen"
        m.birthday -> "Geburtstag"
        m.slot != null -> "Termin um ${m.slot.start}"
        else -> "Ganztägiger Termin"
    }

    /** Under an appointment of the day: "bis 15:30 · Marktplatz 1"; a birthday says it in its title. */
    fun below(a: AgendaEntry, today: String): String = listOfNotNull(
        when {
            a.calendar == null && a.slot == null -> null
            a.slot == null -> "ganztägig" + (a.later?.let { " bis ${dayAndMonth(it.date, today)}" } ?: "")
            a.later != null -> "bis ${dayAndMonth(a.later.date, today)}, ${a.later.time}"
            a.slot.start == a.slot.end -> null
            else -> "bis ${a.slot.end}"
        },
        a.place.lineSequence().first().trim().ifEmpty { null },
        if (a.paused) "pausiert, du hast frei" else null,
    ).joinToString(" · ")

    /** On the chip of an event: "Reise?", "Frei oder weg?" while Daylet asks, then "Reise · weg", "Frei". */
    fun chip(c: Chip): String =
        if (c.open) c.typeName?.let { "$it?" } ?: "Frei oder weg?"
        else listOfNotNull(c.typeName, "frei".takeIf { c.span?.free == true }, "weg".takeIf { c.span?.away == true })
            .joinToString(" · ").replaceFirstChar { it.uppercase() }

    /** When the event of a chip is: its days, or its day and time. */
    fun chipWhen(c: Chip, today: String): String =
        c.span?.let { spanDays(it, today) } ?: (dayAndMonth(c.date, today) + (c.slot?.let { ", ${it.start}" } ?: ""))

    /** When and where a hit of the search is. */
    fun hitLine(h: Hit, today: String): String {
        val days = if (h.until != null) "${dayAndMonth(h.date, today)} – ${dayAndMonth(h.until, today)}"
        else dayAndMonth(h.date, today) + (h.slot?.let { ", ${it.start}" } ?: "")
        return if (h.place.isBlank()) days else "$days · ${h.place}"
    }

    /** What else a hit has to say: the preparation that was found, when a series was on last. */
    fun hitMore(h: Hit, today: String): String =
        listOfNotNull(h.preparation?.let { "Vorher: $it" }, h.last?.let { "zuletzt ${dayAndMonth(it, today)}" }).joinToString(" · ")

    /** Nothing fits, and where it was looked for. */
    fun foundNothing(f: SearchFound): String =
        "Nichts gefunden" + (if (f.from != null && f.to != null) " von ${month(f.from)} bis ${month(f.to)}" else "") + "."

    /** How much else is on in the time of an entry. */
    fun during(n: Int): String = when (n) {
        0 -> "Sonst nichts in dieser Zeit"
        1 -> "1 Termin in dieser Zeit"
        else -> "$n Termine in dieser Zeit"
    }

    /** How far off a follow-up is. */
    fun laterStep(step: String): String = when (step) {
        "fourWeeks" -> "In 4 Wochen"
        "threeMonths" -> "In 3 Monaten"
        "sixMonths" -> "In 6 Monaten"
        else -> "In 1 Jahr"
    }

    /** What the answer to a chip was. */
    fun chipSaid(c: Chip, fits: Boolean, free: Boolean, away: Boolean): String {
        val absence = c.span?.let { absence(free, away) }
        if (c.typeName == null) return "${c.title}: $absence."
        val type = if (fits) "Übernommen" else "„${c.typeName}“ passt nicht"
        return listOfNotNull(type, absence).joinToString(", ") + "."
    }

    /** How far a day is from today: "Heute", "Morgen", "in 3 Tagen", "vor 2 Wochen". */
    fun distance(date: String, today: String): String {
        val days = java.time.temporal.ChronoUnit.DAYS.between(Dates.parse(today), Dates.parse(date)).toInt()
        val n = kotlin.math.abs(days)
        val far = if (n >= 14) "${n / 7} Wochen" else "$n Tagen"
        return when (days) {
            0 -> "Heute"
            1 -> "Morgen"
            -1 -> "Gestern"
            else -> if (days > 0) "in $far" else "vor $far"
        }
    }

    /** The days of an entry: "Mo 21. Dez – So 3. Jan", or the one day. */
    fun spanDays(s: AbsenceSpan, today: String): String =
        if (s.until == s.date) dayAndMonth(s.date, today) else "${dayAndMonth(s.date, today)} – ${dayAndMonth(s.until, today)}"

    /** What was said about an entry. */
    fun absence(free: Boolean, away: Boolean): String = when {
        free && away -> "frei und weg"
        free -> "frei"
        away -> "weg"
        else -> "weder frei noch weg"
    }
}
