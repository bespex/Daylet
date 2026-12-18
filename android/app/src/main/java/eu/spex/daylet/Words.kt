package eu.spex.daylet

import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale

// How Daylet says things: the sentence under the sun bar, the hints under *Voraus*, dates. The core
// only says what kind of thing it is (app-beschreibung.md §2); this is the twin of the desktop's
// `desktop/src/lib/words.ts`. German for now; English comes with i18n.

object Dates {
    fun parse(date: String): LocalDate = LocalDate.parse(date)

    fun shift(date: String, days: Long): String = parse(date).plusDays(days).toString()
}

object Words {
    private val WEEKDAYS = listOf("Mo", "Di", "Mi", "Do", "Fr", "Sa", "So")
    private val WEEKDAY = DateTimeFormatter.ofPattern("EEEE", Locale.GERMAN)
    private val MONTHS = listOf("Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez")

    /** "Mo", "Di", … */
    fun weekday(date: String): String = WEEKDAYS[Dates.parse(date).dayOfWeek.value - 1]

    /** "17" */
    fun dayOfMonth(date: String): String = Dates.parse(date).dayOfMonth.toString()

    /** "Do, 17.12." */
    fun shortDate(date: String): String {
        val d = Dates.parse(date)
        return "${weekday(date)}, ${d.dayOfMonth}.${d.monthValue}."
    }

    /**
     * The title of a day in the head: "Heute", "Morgen", "Gestern", else the weekday ("Montag").
     */
    fun headTitle(date: String, today: String): String = when (date) {
        today -> "Heute"
        Dates.shift(today, 1) -> "Morgen"
        Dates.shift(today, -1) -> "Gestern"
        else -> Dates.parse(date).format(WEEKDAY)
    }

    /**
     * The line under it: "Fr 18. Dez" under a relative title, "21. Dez" under a weekday; another
     * year is added ("5. Jan 2027").
     */
    fun headDate(date: String, today: String): String {
        val d = Dates.parse(date)
        val relative = headTitle(date, today).let { it == "Heute" || it == "Morgen" || it == "Gestern" }
        val day = "${d.dayOfMonth}. ${MONTHS[d.monthValue - 1]}"
        val year = if (d.year != Dates.parse(today).year) " ${d.year}" else ""
        return (if (relative) "${weekday(date)} " else "") + day + year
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
    fun hint(h: Hint, viewed: String, today: String): String = when (h) {
        Hint.None -> ""
        is Hint.Intended -> "für ${dayName(h.date, today)}"
        Hint.DueOnDay -> if (viewed == today) "heute dran" else "an diesem Tag dran"
        Hint.Possible -> "jetzt möglich"
        is Hint.ByLead -> lead(h.lead)
    }

    /** Why Daylet suggests something: „erkannt über Kontakte“. */
    fun reason(r: Reason): String = when (r) {
        Reason.Contacts -> "erkannt über Kontakte"
        is Reason.Calendar -> "erkannt über den Kalender"
        is Reason.Keyword -> "erkannt am Wort „${r.word}“"
    }

    /** "10:00" or "ganztägig" */
    fun slot(slot: Slot?): String = slot?.start ?: "ganztägig"
}
