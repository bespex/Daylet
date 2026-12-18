# TODO

<!-- Nächste Kennungen: T21, I4. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen, notwendige Abklärungen -->
- [ ] T14 Was fehlt Daylet, um die Kalender-App zu ersetzen?
  - Warum: Das ist seit 2026-12-18 das Ziel. Vorhandene Termine ändern und löschen geht am Handy. Zu klären: Termine
    anlegen, zu- und absagen, „dieser und alle folgenden“, Blick über die Woche hinaus.
  - Anlegen ist im Konzept beschrieben: benutzerfuehrung.md#5-anlegen
  - Siehe: I2, termine-bearbeiten.md, app-beschreibung.md §1, umsetzung.md#33-daylets-eigene-daten-im-kalender
- [ ] T20 Termine ansehen, anlegen, ändern und löschen: Plan freigeben
  - Warum: Das Terminblatt wirkt unausgewogen und erklärt sich nicht von selbst, Anlegen fehlt.
  - Siehe: benutzerfuehrung.md

## Aufgaben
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
- [ ] T15 Offene Vorbereitungen melden
  - Fertig, wenn: abends eine Sammelmeldung kommt, *Erledigt* und *Morgen* aus der Meldung wirken, auch in der
    Terminerinnerung, und *Jetzt möglich* sich einschalten lässt.
  - Siehe: benachrichtigungen.md#2-was-daylet-meldet
- [ ] T16 Erinnerungen je Kalender und je Typ, Tagesüberblick
  - Fertig, wenn: die Rangfolge aus dem Konzept gilt und im Kern für jede Ebene geprüft ist.
  - Siehe: benachrichtigungen.md#3-was-man-einstellen-kann
- [ ] T17 Desktop: an Termine erinnern
  - Fertig, wenn: Meldungen aus dem Tray kommen (aus, bis man sie einschaltet), Erinnerungen der Termine über CalDAV
    gelesen und nach dem Aufwachen nachgeholt werden.
  - Siehe: benachrichtigungen.md#desktop
- [ ] T19 Desktop: Termine bearbeiten
  - Fertig, wenn: dasselbe Blatt am Desktop Termine über CalDAV ändert und ein Konflikt mit dem Server auffällt.
  - Siehe: termine-bearbeiten.md

## Ideen
<!-- Entwürfe. Nicht ohne ausdrückliche Freigabe umsetzen. -->
- I2 Termin aus einer Frei-Zeile anlegen
  - Tippen auf „frei 12:40–14:30“ in der Wochenliste legt dort einen Termin an. Am Handy kann
    Daylet schon in die Kalender schreiben (termine-bearbeiten.md), am Desktop braucht es CalDAV. Für später.
- I3 Dauerhafte Meldung mit dem Tag
  - Eine stille, angeheftete Meldung am Handy: nächster Termin, freie Zeit, offene Vorbereitungen. Ausgeschaltet, bis
    man sie will. Baut auf dem Wecker der Erinnerungen auf.
