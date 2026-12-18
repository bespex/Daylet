# TODO

<!-- Nächste Kennungen: T12, I3. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen, notwendige Abklärungen -->

## Aufgaben
- [ ] T7 CalDAV-Client `daylet-dav`
  - Warum: Grundlage für den Abgleich auf beiden Geräten.
  - Fertig, wenn: Erkennung aus der Adresse, beide Listen anlegen oder auswählen (Pfad merken),
    `PUT` mit `If-Match`/`If-None-Match`, `DELETE`, `sync-collection` mit Rückfall auf ctag.
  - Getestet automatisch gegen einen lokalen Radicale, gegen mailbox.org nur von Hand (entschieden
    2026-12-18).
  - Läuft auf Desktop und Handy (über `android/ffi`): Das Handy braucht ihn für Daylets eigene Listen.
- [ ] T11 Desktop: Termine und Geburtstage über CalDAV/CardDAV lesen
  - Warum: Der Desktop liest dieselben Kalender wie das Handy, nur direkt vom Server statt über
    DAVx⁵ und das System.
  - Fertig, wenn: Gewählte Kalender und Kontakt-Geburtstage im Tag stehen, Wiederholungen aufgelöst
    (`calcard`), der Geburtstagskalender des Servers ausgeblendet, und dieselbe Vorbereitung am
    Desktop und am Handy zum selben Termin gehört (UID und Vorkommen, §3.2).
  - Siehe: umsetzung.md#31-desktop-nur-caldav-und-carddav
- [ ] T8 Abgleich der Daylet-Sammlung
  - Warum: Vorbereitungen, Typen und Einstellungen sollen auf beiden Geräten gleich sein, auch nach
    Offline-Zeiten.
  - Fertig, wenn: Warteschlange geleert, Änderungen anderer übernommen, Konflikt nach §3.3 aufgelöst,
    Vergangenes am Folgetag gelöscht, und zwei Speicher gegen denselben Server übereinstimmen (Test).
  - Siehe: umsetzung.md#33-daylets-eigene-daten-im-kalender
- [ ] T9 Desktop: Verbindung einrichten und regelmäßig abgleichen
  - Fertig, wenn: Unteransicht „Verbindungen“ Adresse und Anwendungspasswort annimmt (Schlüsselbund),
    die Listen wählt und der Abgleich beim Start, nach Änderungen und in Abständen läuft.
- [ ] T10 Android: Kopplung und Hintergrund-Abgleich (Stufe „Mit Desktop“)
  - Warum: Termine kommen am Handy von DAVx⁵, Daylets eigene Listen schreibt die App aber selbst über
    CalDAV (T7), weil Android die Zugangsdaten von DAVx⁵ nicht herausgibt.
  - Fertig, wenn: Zugang per QR-Code vom Desktop oder Eingabe, Ablage im Keystore, Abgleich über
    WorkManager, und eine Änderung am Handy erscheint am Desktop.

## Ideen
<!-- Entwürfe. Nicht ohne ausdrückliche Freigabe umsetzen. -->
- I1 Wochenansicht als Liste im Stil eines Kalenderblatts
  - Herunterziehen oder Herauszoomen zeigt die Kalenderwoche Mo–So als Liste der Termine je Tag (KW, die nächste
    per Wischen), auf Handy und Desktop; ersetzt das heutige Wochen-Sonnenbild. Kein Raster, keine Monatsansicht
    (entschieden 2026-12-18). Gewählt: links Wochentag klein und Tag groß, rechts die Termine mit der Farbe ihres
    Kalenders, dazwischen die freien Stücke des Tages; heute die Linie für jetzt mit der Uhrzeit rechts. Entwurf
    lokal unter `.scratch/kalenderansicht/`.
- I2 Termin aus einer Frei-Zeile anlegen
  - Tippen auf „frei 12:40–14:30“ in der Wochenliste legt dort einen Termin an. Wäre das erste Mal, dass Daylet
    in die Kalender schreibt (bisher: nie, umsetzung.md §3.3); braucht am Handy `WRITE_CALENDAR`, am Desktop
    Schreiben über CalDAV. Setzt I1 voraus.
