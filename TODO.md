# TODO

<!-- Nächste Kennungen: T22, I7. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen, notwendige Abklärungen -->
- [ ] T14 Was fehlt Daylet, um die Kalender-App zu ersetzen?
  - Warum: Das ist seit 2026-12-18 das Ziel. Termine anlegen, ändern und löschen geht am Handy. Zu klären:
    zu- und absagen, „dieser und alle folgenden“, Termine über mehrere Tage an jedem ihrer Tage.
  - Siehe: I2, benutzerfuehrung.md, termine-bearbeiten.md, app-beschreibung.md §1, umsetzung.md#33-daylets-eigene-daten-im-kalender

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
- [ ] T19 Desktop: Termine ansehen, anlegen, ändern und löschen
  - Fertig, wenn: dasselbe Blatt am Desktop Termine über CalDAV ändert und ein Konflikt mit dem Server auffällt.
  - Siehe: benutzerfuehrung.md#12-offen, termine-bearbeiten.md
- [ ] T21 Android: Blatt einer Vorbereitung
  - Warum: Ein Tipp auf eine Vorbereitung soll sie zeigen wie einen Termin; heute lässt sie sich nur abhaken.
  - Fertig, wenn: Vorlauf, *Für heute vornehmen*, *Termin ansehen* und *Entfernen* mit Rückgängig dort gehen.
  - Siehe: app-beschreibung.md#4-eine-vorbereitung-im-detail, benutzerfuehrung.md#2-regeln-die-überall-gelten

## Ideen
<!-- Entwürfe. Nicht ohne ausdrückliche Freigabe umsetzen. -->
- I2 Termin aus einer Frei-Zeile anlegen
  - Tippen auf „frei 12:40–14:30“ in der Wochenliste legt dort einen Termin an. Am Handy kann
    Daylet schon in die Kalender schreiben (termine-bearbeiten.md), am Desktop braucht es CalDAV. Für später.
- I3 Dauerhafte Meldung mit dem Tag
  - Eine stille, angeheftete Meldung am Handy: nächster Termin, freie Zeit, offene Vorbereitungen. Ausgeschaltet, bis
    man sie will. Baut auf dem Wecker der Erinnerungen auf.
- I4 Ort aus dem Adressbuch vorschlagen
  - Fehlt einem Termin der Ort, sucht Daylet im Titel nach einem Kontakt: einer Person („Geburtstagsfeier“ mit Namen) oder
    einer Praxis, Werkstatt, Firma („Zahnarzt“). Das Blatt zeigt „Ort: …?“ mit *Dazu*; *Route* geht danach wie sonst.
  - Nur Vorschlag, nie von selbst eingetragen. Bei mehreren Treffern wählen; die Wahl merkt sich der Typ („Zahnarzt“ ist
    diese Praxis). Gesucht wird nur auf dem Gerät. Die Erkennung gehört in den Kern, neben die Typen.
- I5 Personen zu einem Termin einladen
  - *Einladen* im Blatt, Personen aus dem Adressbuch, die Einladung geht als Mail mit Kalenderdatei über Maillet hinaus.
  - Zu klären: ob der Kalender-Server die Einladung selbst verschickt (dann kommen Zusagen zurück, aber es drohen
    doppelte Mails), und was bei Verschieben und Absagen geschieht. Hängt mit T14 (zu- und absagen) zusammen.
- I6 Termin in Tasqlet planen
  - Für große Vorhaben (Feier, Umzug) legt *In Tasqlet planen* am Termin eine Aufgabe mit Termin und Datum an. Daylet zeigt
    nur eine Zeile dazu und hakt sie ab, wenn Tasqlet fertig ist. Für eine einzelne Vorbereitung ist das schon im Konzept.
  - Siehe: app-beschreibung.md#4-eine-vorbereitung-im-detail, vision.md
