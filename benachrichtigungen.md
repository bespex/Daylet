# Daylet – Konzept Benachrichtigungen

Stand: 2026-12-19 · Status: freigegeben, Etappe N1 gebaut (Erinnerungen an Termine am Handy), N2 bis auf *Jetzt möglich* (2026-12-25), N4 und N5 am Desktop gebaut · Grundlage: [app-beschreibung.md](app-beschreibung.md),
[umsetzung.md](umsetzung.md)

Anlass (entschieden 2026-12-18): Daylet soll die Kalender-App ersetzen. Dann muss es auch an Termine
erinnern, und die Erinnerungen müssen sich einstellen lassen. Bisher galt „Keine Benachrichtigungen“.

## 1. Grundsätze

- **Verlässlich vor schön.** Eine verpasste Terminerinnerung ist schlimmer als eine zu viel.
- **Sonst ruhig.** Alles außer Terminen wird gebündelt und kommt nur, wenn etwas offen ist.
- **Ohne Einrichtung brauchbar.** Die Vorgaben passen; einstellen kann man, muss man aber nicht.
- **Erledigen, ohne die App zu öffnen.** Jede Meldung hat die Knöpfe, die man gerade braucht.
- **Alles auf dem Gerät.** Kein Server, kein Push-Dienst.

## 2. Was Daylet meldet

| Art | Wann (Vorgabe) | Beispiel | Vorgabe |
|---|---|---|---|
| **Termin mit Uhrzeit** | wie am Termin eingetragen, sonst 15 Minuten vorher | „Zahnarzt“ / „10:00–11:00 · Marktplatz 1“ / „Noch offen: Versichertenkarte einstecken“ | an |
| **Ganztägiger Termin** | wie am Termin eingetragen, sonst am Vorabend um 18:00 | „Müllabfuhr“ / „Sa, 19.12.“ | an |
| **Geburtstag** | am Tag um 9:00 | „Lea hat Geburtstag“ / „Heute“ | an |
| **Offene Vorbereitungen** | an dem Tag, an dem sie unter *Heute* stehen, um 18:00 | „Heute noch offen: Geschenk besorgen (Lea, morgen)“ | an |
| **Jetzt möglich** | wenn der Vorlauf beginnt, um 9:00 | „Ab heute möglich: Geschenk besorgen (Lea, Sa 19.12.)“ | aus |
| **Tagesüberblick** | morgens um 7:30 | „3 Termine, frei ab 15:30, 1 Vorbereitung offen“ | aus |

Regeln dazu:

- **Offene Vorbereitungen** kommen als **eine** Meldung am Tag, auch wenn es mehrere sind. Ist alles
  erledigt, kommt keine.
- Was abends schon die Meldung des Termins selbst sagt, steht nicht noch einmal in der Sammelmeldung: Die Tonne steht
  bei der Müllabfuhr. Hat ein Termin des Abends keine eigene Erinnerung, steht seine Vorbereitung in der Sammelmeldung.
- Die Sammelmeldung verschwindet um Mitternacht; was dann noch offen ist, meldet sich am nächsten Abend wieder.
- Vorbereitungen *am Tag* eines Termins mit Uhrzeit stehen in dessen Erinnerung, nicht in der
  Sammelmeldung: Um 18:00 wäre der Zahnarzt vorbei. Bei ganztägigen Terminen und Geburtstagen stehen sie
  in deren Meldung.
- **Jetzt möglich** ist für alles, was am Vorabend zu spät wäre, etwa ein bestelltes Geschenk.
- Hat ein Termin mehrere Erinnerungen (1 Tag und 15 Minuten vorher), gelten alle.
- Abgesagte Termine, abgelehnte Einladungen und Kalender, die nicht zählen, melden nichts.
- Derselbe Termin in zwei Kalendern meldet sich einmal (dieselben Doppel-Regeln wie in der Ansicht).

## 3. Was man einstellen kann

### Wo eine Erinnerung herkommt

Es gilt die erste Zeile, die etwas sagt:

| Rang | Ebene | Beispiel | Wo eingestellt |
|---|---|---|---|
| 1 | **dieser Termin** | „heute 1 Stunde vorher“, „stumm“ | am Termin in Daylet |
| 2 | **Kalender stumm** | „Feiertage: nie“ | *Einstellungen → Benachrichtigungen* |
| 3 | **Typ** | „Reise: 1 Tag und 2 Stunden vorher“ | *Typen & Katalog* |
| 4 | **im Termin eingetragen** | Erinnerung aus Kalender oder Einladung | kommt mit dem Termin |
| 5 | **Kalender, eigene Zeit** | „Arbeit: 5 Minuten vorher“ | *Einstellungen → Benachrichtigungen* |
| 6 | **allgemein** | „15 Minuten vorher“ | *Einstellungen → Benachrichtigungen* |

Der Typ steht vor der Erinnerung am Termin, weil man ihn in Daylet bewusst setzt, während viele Kalender
jedem neuen Termin von selbst eine Erinnerung geben. Ein Typ ohne eigene Angabe ändert nichts.

Auswahl statt freier Eingabe: *zum Beginn*, *5*, *10*, *15*, *30 Minuten*, *1*, *2 Stunden*, *1 Tag
vorher*, *keine*; höchstens zwei je Ebene. Für ganztägige Termine: *am Vorabend*, *am Tag*, *keine*, dazu die Uhrzeit.

### Seite *Einstellungen → Benachrichtigungen*

```
Auf diesem Gerät benachrichtigen          [an]     nur hier

TERMINE                                            alle Geräte
  Mit Uhrzeit              15 Minuten vorher
  Ganztägig                am Vorabend, 18:00
  Geburtstage              am Tag, 9:00
  Je Kalender              Arbeit: 5 Min · Feiertage: stumm

VORBEREITUNGEN                                     alle Geräte
  Heute noch offen         18:00          [an]
  Jetzt möglich            9:00           [aus]

TAGESÜBERBLICK             7:30           [aus]    alle Geräte

Ton, Vibration, Sperrbildschirm   ›                nur hier
Testmeldung senden                ›
```

- **Ton, Vibration, Sperrbildschirm** stellt man in Android ein, je Art getrennt. Daylet führt dorthin und
  baut nichts davon nach. *Nicht stören* gilt wie bei jeder App.
- Eigene Ruhezeiten gibt es nicht: Terminerinnerungen will man, der Rest hat eine feste Uhrzeit.
- Fehlt die Berechtigung oder bremst das Handy Daylet im Hintergrund, steht das oben auf der Seite, mit
  dem Weg zur passenden Systemeinstellung.

## 4. Die Meldung selbst

| Art | Knöpfe | Tippen öffnet |
|---|---|---|
| Termin | **Später**, **Route** (nur mit Ort) | den Tag mit dem Termin |
| Termin mit genau einer offenen Vorbereitung | **Erledigt**, **Später**, **Route** (nur mit Ort) | den Tag mit dem Termin |
| Sammelmeldung, eine Vorbereitung | **Erledigt**, **Morgen** (nur, wenn das vor dem Ereignis noch geht) | *Heute* |
| Sammelmeldung, mehrere | keine, da unklar wäre, welche gemeint ist | *Heute* |
| Geburtstag | **Erledigt**, wenn genau eine Vorbereitung offen ist | den Tag mit dem Geburtstag |
| Überblick | keine | den Tag |

- **Antippen** öffnet Daylet auf dem Tag des Termins, rollt zu ihm und hebt ihn kurz hervor (entschieden 2026-12-18).
- *Später* heißt in 10 Minuten, aber spätestens zum Beginn; bei ganztägigen Terminen in einer Stunde.
- Die Meldung zu einem Termin nennt das Datum statt „morgen“: Sie kann am nächsten Tag noch dastehen. Die
  Sammelmeldung sagt „morgen“, sie geht um Mitternacht.
- *Morgen* nimmt die Vorbereitung für den nächsten Tag vor, wie *↑* in der App.
- Eine Terminerinnerung verschwindet von selbst, wenn der Termin vorbei ist.
- Wird etwas in der App erledigt, verschwindet es auch aus der Meldung.
- Auf dem Sperrbildschirm steht bei verborgenen Inhalten nur „Termin um 10:00“.

## 5. Umsetzung

### Im Kern (Rust, für beide Apps)

- Ein neuer Teil `notify` in `daylet-core` rechnet aus Terminen, Vorbereitungen und Einstellungen eine
  Liste: `{id, Zeitpunkt, Art, Termin, offene Vorbereitungen}`. Reine Funktion ohne Uhr und Netz, daher
  vollständig mit Tests prüfbar.
- Die `id` bleibt gleich, solange Termin und Zeitpunkt gleich sind. Der lokale Speicher merkt sich, was schon
  gemeldet, verschoben oder weggewischt ist; so kommt nichts doppelt.
- Das gemeinsame Format der Termine (`source.rs`) bekommt zwei Felder: **Erinnerungen** und **Ort**.
- Wortlaut in `Words.kt` und `words.ts`, wie überall.

### Wo die Einstellungen liegen

| Was | Ablage |
|---|---|
| Zeiten, Regeln je Kalender | Eintrag „Einstellungen“ in „Daylet · Typen“ (umsetzung.md §3.3) |
| Erinnerung eines Typs | beim Typ |
| Erinnerung eines einzelnen Termins | als Erinnerung am Termin selbst, am Handy im Blatt des Termins unter *Bearbeiten* ([benutzerfuehrung.md](benutzerfuehrung.md)) |
| Ein/Aus je Gerät, Gemeldetes, Verschobenes | nur lokal |

### Android

1. **Erinnerungen lesen:** aus `CalendarContract.Reminders`; DAVx⁵ soll sie dort ablegen (am Handy zu prüfen).
2. **Wecken:** Es ist immer nur der **nächste** Zeitpunkt gestellt, minutengenau (`AlarmManager`, Berechtigung
   `USE_EXACT_ALARM`, für Kalender-Apps vorgesehen und ohne Rückfrage erteilt).
3. **Beim Auslösen:** Kalender neu lesen, Liste neu rechnen, Fälliges zeigen, den nächsten Wecker stellen.
   Verschobene oder abgesagte Termine melden sich so nicht mehr zur alten Zeit.
4. **Neu stellen** nach jeder Änderung in der App, nach Änderungen am Kalender (`JobScheduler` beobachtet ihn), spätestens täglich,
   nach Neustart, App-Update, Uhr- oder Zeitzonenwechsel.
5. **Nachholen:** War das Handy aus, erscheint, was noch nicht vorbei ist; der Rest entfällt still.
6. **Je Art ein Kanal** (Termine mit Uhrzeit; ganztägige und Geburtstage; offene Vorbereitungen; später Überblick), damit Ton und Wichtigkeit getrennt einstellbar sind.
7. **Ein Kern je App-Prozess** (`DayletApp`), damit Meldung und App denselben Stand haben.

Verworfen: das Erinnerungssignal des Android-Kalenders. Es kennt nur Erinnerungen, die am Termin stehen,
keine Vorgaben je Kalender oder Typ.

### Desktop

Daylet läuft im Tray und stellt sich selbst den Zeitgeber; angezeigt wird über die Benachrichtigungen des
Systems. Ist Daylet beendet, kommt nichts. Nach dem Aufwachen wird nachgeholt wie am Handy.

Gebaut (`desktop/src-tauri/src/reminders.rs`):

- Gezeigt wird über `org.freedesktop.Notifications` direkt (zbus), nicht über `notify-rust`: So steht je Termin eine
  Meldung, die sich ersetzen und wieder wegnehmen lässt, und ein einziger Hörer nimmt alle Knöpfe an.
- Der Zeitgeber schaut zum nächsten Zeitpunkt, mindestens jede Minute; so wird nach dem Aufwachen nachgeholt.
  Nach jedem Lesen des Kontos und jeder Änderung der Einstellungen schaut er sofort.
- Eine Meldung bleibt stehen, bis der Termin vorbei ist; danach nimmt Daylet sie weg. Neu gesendet wird sie nur,
  wenn sich ihr Text ändert, sonst springt sie auf manchem Desktop jedes Mal wieder auf.
- Knöpfe: *Anzeigen* (öffnet das Popover auf dem Tag, der Termin leuchtet kurz auf), *Später*, *Route*; steht ein Link
  im Ort, *Link öffnen* (Videokonferenz). *Erledigt* und *Morgen* für Vorbereitungen.
- Aus, bis man es unter *Einstellungen* einschaltet (`Data::notify_off_until_chosen`); dort auch *Testmeldung*.
  Ist ein Konto verbunden, fragt Daylet genau einmal, ob es erinnern und beim Anmelden starten soll (`StartCard.svelte`).
- Lässt sich eine Meldung nicht zeigen, versucht Daylet es bis zum Ende des Termins wieder, mindestens jede Minute.

## 6. Grenzen

| Fall | Folge |
|---|---|
| Alte Kalender-App meldet weiter | Alles kommt doppelt. Daylet weist beim Einschalten darauf hin; abschalten muss man es dort. |
| Termin woanders geändert | Daylet weiß es erst nach dem Abgleich (Handy: DAVx⁵). |
| Handy im Tiefschlaf | Android lässt je App nur etwa alle neun Minuten einen Wecker zu; dicht folgende Erinnerungen können etwas später kommen. |
| Hersteller beendet Apps im Hintergrund | Erinnerungen fallen aus, bis Daylet vom Akkusparen ausgenommen ist. |
| App vom Nutzer zwangsweise beendet | Keine Meldungen bis zum nächsten Öffnen. |
| Handy und Desktop sind beide an | Beide melden. Wegwischen wird nicht abgeglichen, Erledigtes schon (nach E4 der Roadmap). |

## 7. Etappen

In der Roadmap E5 (N1) bis E9 (N5). N1 ist gebaut und im Emulator geprüft; die Woche am Handy steht aus.

| | Inhalt | Prüfung |
|---|---|---|
| **N1** | Android: Termine, ganztägige Termine und Geburtstage; allgemeine Zeiten, Schalter je Gerät, *Später*, *Route* | Ein verschobener und ein abgesagter Termin, Neustart und Nachtruhe im Emulator; eine Woche am Handy ohne Ausfall |
| **N2** | Offene Vorbereitungen mit *Erledigt* und *Morgen*; *Jetzt möglich* | Haken aus der Meldung steht in der App, erledigt heißt still |
| **N3** | Regeln je Kalender und je Typ; Tagesüberblick | Tests im Kern für jede Ebene aus §3 |
| **N4** | Desktop | Meldung aus dem Tray, Nachholen nach dem Aufwachen |
| **N5** | Erinnerung am einzelnen Termin | Am Handy gebaut, am Desktop mit dem Bearbeiten von Terminen |

Erst nach N1 lässt sich die alte Kalender-App am Handy stumm schalten.

## 8. Entschieden (2026-12-18)

1. **Vorgaben** aus §2: 15 Minuten, 18:00, 9:00.
2. **Offene Vorbereitungen** sind von Anfang an eingeschaltet (ab N2).
3. **Desktop:** meldet erst, wenn man ihn einschaltet.
