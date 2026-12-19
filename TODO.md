# TODO

<!-- Nächste Kennungen: T34, I10. -->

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
- [ ] T9 Desktop: Daylet-Listen wählen und regelmäßig abgleichen
  - Warum: Das Konto lässt sich einrichten, gelesen werden aber nur Termine und Geburtstage.
  - Fertig, wenn: „Verbindungen“ die Daylet-Listen anlegt oder wählt und der Abgleich beim Start, nach Änderungen und
    in Abständen läuft.
- [ ] T10 Android: Kopplung und Hintergrund-Abgleich (Stufe „Mit Desktop“)
  - Warum: Termine kommen am Handy von DAVx⁵, Daylets eigene Listen schreibt die App aber selbst über
    CalDAV (T7), weil Android die Zugangsdaten von DAVx⁵ nicht herausgibt.
  - Fertig, wenn: Zugang per QR-Code vom Desktop oder Eingabe, Ablage im Keystore, Abgleich über
    WorkManager, und eine Änderung am Handy erscheint am Desktop.
  - [ ] Schalter „Geburtstage aus Kontakten“ auch am Handy (die Einstellung gibt es, nur der Desktop zeigt sie).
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
- [ ] T19 Desktop: Termine über CalDAV schreiben
  - Warum: Am Desktop kommen Termine nur über CalDAV; ändern heißt dort das Kalenderobjekt neu schreiben.
  - Fertig, wenn: anlegen, ändern und löschen gehen, für einen Termin allein (Ausnahme, `EXDATE`) und für die Serie,
    mit `If-Match`; ein Konflikt mit dem Server fällt auf und wird nicht überschrieben. Getestet gegen Radicale.
  - Siehe: termine-bearbeiten.md, benutzerfuehrung.md#12-offen
- [ ] T21 Android: Blatt einer Vorbereitung
  - Warum: Ein Tipp auf eine Vorbereitung soll sie zeigen wie einen Termin; heute lässt sie sich nur abhaken.
  - Fertig, wenn: Vorlauf, *Für heute vornehmen*, *Termin ansehen* und *Entfernen* mit Rückgängig dort gehen.
  - Siehe: app-beschreibung.md#4-eine-vorbereitung-im-detail, benutzerfuehrung.md#2-regeln-die-überall-gelten
- [ ] T25 Android: Ausblick bauen
  - Warum: Beantwortet „Passt dir der 9.?“ und „Wann sehen wir uns?“. Das Icon ist schon in der Leiste, die Seite leer.
  - Fertig, wenn: alle Wochen untereinander stehen, je Tag ein aufrechter Sonnenbalken (7 bis 22 Uhr, Termine dunkel),
    darunter je Woche das Besondere ohne Regelmäßiges, Mehrtägiges als Streifen.
  - [ ] „Wann passt es?“: *Abend*, *Ganzer Tag*, *Wochenende* lassen Freies aufleuchten (rechnet der Kern).
  - [ ] Tipp auf einen Tag zeigt seine Termine, mit *Tag öffnen* und *Termin hier*.
  - [ ] Umschalten auf einen kompakten Monat: Punkte je Termin, darunter der gewählte Tag.
  - Siehe: app-beschreibung.md#android (zu klären: ob das Datum oben dann auch dorthin führt)
- [ ] T33 Desktop: Termine nachlesen, wenn man weit blättert
  - Warum: Der Desktop liest 14 Tage zurück und 120 voraus; weiter weg zeigen Monat und Tag alles frei.
  - Fertig, wenn: wie am Handy (`reach`) ein Tag oder Monat außerhalb nachgelesen wird und danach stimmt.
- [~] T27 Desktop: Tagesliste wie am Handy, mit Menüs an Maus und Tastatur
  - Warum: Am Handy stehen Ende und Ort unter dem Termin und die Vorbereitungen unter ihrem Termin; der Desktop
    zeigt noch die alte Liste.
  - Fertig, wenn: Tag und *Voraus* wie am Handy aufgebaut sind, Aktionen beim Überfahren erscheinen und die rechte
    Maustaste ein Menü mit denselben Aktionen öffnet.
- [ ] T28 Desktop: Termine über CalDAV im Einzelnen lesen
  - Warum: Das Blatt braucht Notiz, Wiederholung, Gäste, Einladung, Erinnerungen und ob der Kalender schreibbar ist.
  - Fertig, wenn: der Kern das zu einem Termin aus dem gelesenen Kalenderobjekt liefert, mit Tests.
- [ ] T29 Desktop: Blatt eines Termins ansehen
  - Fertig, wenn: ein Klick auf einen Termin (Tag, *Voraus*, Woche) sein Blatt mittig zeigt wie am Handy: Zeit, Ort mit
    *Route*, Notiz, Vorbereitungen abhaken und ergänzen; Esc schließt es.
  - Siehe: benutzerfuehrung.md#3-ansehen
- [ ] T30 Desktop: Verschieben, Bearbeiten, Anlegen und Löschen im Blatt
  - Fertig, wenn: die Schritte des Handys gehen (Woche, Sonnenbalken mit der Maus ziehen, Dauer, *Mehr angeben*,
    Serienfrage, Löschen mit Rückgängig), `N` und ein Plus einen neuen Termin anlegen.
  - Siehe: benutzerfuehrung.md#4-verschieben
- [ ] T31 Desktop: Ort vorschlagen
  - Fertig, wenn: frühere Orte (zwei Jahre) und Adressen aus CardDAV wie am Handy einen Ort vorschlagen.
  - Siehe: benutzerfuehrung.md#3-ansehen
- [ ] T32 Desktop: Einstellungen wie am Handy (Benachrichtigungen, Darstellung, Start)
  - Warum: Die Seite *Einstellungen* ist am Desktop noch ein Platzhalter.
  - Fertig, wenn: Erinnerungen (alle Geräte), Rahmen der Sonne und *Beim Anmelden starten* sich dort einstellen lassen.

## Ideen
<!-- Entwürfe. Nicht ohne ausdrückliche Freigabe umsetzen. -->
- I2 Termin aus einer Frei-Zeile anlegen
  - Tippen auf „frei 12:40–14:30“ in der Wochenliste legt dort einen Termin an. Am Handy kann
    Daylet schon in die Kalender schreiben (termine-bearbeiten.md), am Desktop braucht es CalDAV. Für später.
- I3 Dauerhafte Meldung mit dem Tag
  - Eine stille, angeheftete Meldung am Handy: nächster Termin, freie Zeit, offene Vorbereitungen. Ausgeschaltet, bis
    man sie will. Baut auf dem Wecker der Erinnerungen auf.
- I5 Personen zu einem Termin einladen
  - *Einladen* im Blatt, Personen aus dem Adressbuch, die Einladung geht als Mail mit Kalenderdatei über Maillet hinaus.
  - Zu klären: ob der Kalender-Server die Einladung selbst verschickt (dann kommen Zusagen zurück, aber es drohen
    doppelte Mails), und was bei Verschieben und Absagen geschieht. Hängt mit T14 (zu- und absagen) zusammen.
- I6 Termin in Tasqlet planen
  - Für große Vorhaben (Feier, Umzug) legt *In Tasqlet planen* am Termin eine Aufgabe mit Termin und Datum an. Daylet zeigt
    nur eine Zeile dazu und hakt sie ab, wenn Tasqlet fertig ist. Für eine einzelne Vorbereitung ist das schon im Konzept.
  - Siehe: app-beschreibung.md#4-eine-vorbereitung-im-detail, vision.md
- I7 Termin aus Text oder Foto (KI)
  - Eine Nachricht, einen Brief oder ein Foto mit Daylet teilen; das Blatt *Neuer Termin* geht ausgefüllt auf. Die KI füllt
    nur das Blatt, gesichert wird von Hand. Ohne KI bleibt alles, wie es ist. Fortgeschickt wird nur, was man teilt.
  - Die KI läuft zuerst über einen eigenen Zugang in den Einstellungen; ein Modell auf dem Gerät kann später dazukommen.
  - Siehe: termin-aus-text.md
- I8 Vorbereitungen von der KI vorschlagen
  - Passt kein Typ („Kita-Fasching“), schlägt auf Tippen die KI ein bis drei Vorbereitungen mit Vorlauf vor. *Als Typ merken*
    macht daraus einen Typ, danach braucht es sie dafür nicht mehr. Baut auf I7 auf.
