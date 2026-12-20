# TODO

<!-- Nächste Kennungen: T41, I10. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen, notwendige Abklärungen -->
- [ ] T14 Was fehlt Daylet, um die Kalender-App zu ersetzen?
  - Warum: Das ist seit 2026-12-18 das Ziel. Termine anlegen, ändern und löschen geht am Handy. Zu klären:
    zu- und absagen, „dieser und alle folgenden“.
  - Siehe: I2, benutzerfuehrung.md, termine-bearbeiten.md, app-beschreibung.md §1, umsetzung.md#33-daylets-eigene-daten-im-kalender

- [ ] T34 Zeigen andere Kalender-Apps die Termine des Desktops zur richtigen Zeit?
  - Warum: Der Desktop schreibt neue Termine in UTC und neue Serien ohne Zeitzone, weil er keine `VTIMEZONE`
    mitschreibt. Gegen Radicale stimmt das; ob mailbox.org, DAVx⁵ und Thunderbird eine Serie ohne Zone über die
    Sommerzeit richtig zeigen, ist ungeprüft.
  - Fertig, wenn: geprüft oder `VTIMEZONE` mitgeschrieben.
  - Siehe: termine-bearbeiten.md#desktop-über-caldav
- [ ] T35 Desktop: Einladungen erkennen, wenn der Benutzer des Kontos keine E-Mail-Adresse ist
  - Warum: Ob ein Termin von anderen kommt oder abgesagt ist, liest der Kern am Vergleich mit dem Benutzernamen.
    Heißt der Benutzer nicht wie seine Adresse, gilt eine Einladung als eigener Termin. Nach einer Änderung über
    das Blatt fehlt die Erkennung abgesagter Termine bis zum nächsten Lesen des Kontos.
  - Zu klären: die Adresse aus `calendar-user-address-set` des Servers lesen oder in *Verbindungen* angeben lassen.

- [ ] T36 Soll sich der Rahmen der Sonne (heute fest 7 bis 22 Uhr) einstellen lassen?
  - Warum: Die Aufgabe für die Einstellungen am Desktop nannte ihn; das Handy zeigt ihn nur an. Der Desktop zeigt ihn
    deshalb vorerst auch nur an. Einstellbar bräuchte er eine Einstellung im Kern, für alle Geräte.

## Aufgaben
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
- [ ] T38 Android: Widget-Layouts von 1×1 bis 4×4
  - Warum: Das Widget soll bei knappem Platz den nächsten sinnvollen Schritt zeigen und auf großen Flächen den Tag samt kommender Ereignisse und Vorbereitungen verständlich machen.
  - Fertig, wenn: 1×1 und 2×1 ohne Datum auskommen; 4×2 das gut lesbare zweizeilige Kurzdatum (z. B. „Do.“ / „22. Okt.“) mit mehr Platz für den Termin zeigt; und 4×4 heutige Termine, den Geburtstagsgeschenk-Hinweis für morgen sowie den Zelturlaub mit erledigter Buchung und offener Packliste untereinander gruppiert. Leere Tage wirken positiv, Freizeit und Reise wie Tagesinformationen statt TODO-Zeilen.
  - [ ] Layouts und Kürzung nach der verfügbaren Widget-Fläche festlegen, einschließlich Verhalten zwischen den Zielgrößen.
  - [ ] Ereignisse, Vorbereitungen, freie Tage und Abwesenheiten mit Daylets Farben und Typografie darstellen.
  - [ ] Plus-Aktion zum Anlegen eines Termins und Öffnen des passenden Tages beziehungsweise Ereignisses verdrahten.
  - Siehe: .scratch/android-widget-konzept/Konzept.md#großes-widget-4×4, .scratch/android-widget-konzept/index.html
- [ ] T39 Android: Einstellungen je Widget-Instanz
  - Warum: Unterschiedliche Launcher-Hintergründe und Nutzerwünsche brauchen konfigurierbare Darstellung, ohne dass mehrere Widgets einander ihre Auswahl überschreiben.
  - Fertig, wenn: jede Widget-Instanz Transparenz von 0 bis 100 Prozent, *System/Hell/Dunkel*, Wochentag ein/aus, Kalendertag ein/aus und Datumsform *Lang/Kurz* separat speichern kann; Jahr wird nie gerendert; und eine Änderung sofort die Vorschau und genau diese Instanz aktualisiert.
  - [ ] Konfiguration mit verständlicher Live-Vorschau und gut lesbaren Beschriftungen erstellen.
  - [ ] Einstellungen dauerhaft der Widget-Instanz zuordnen und beim Aktualisieren wieder anwenden.
  - [ ] Transparenz-Endpunkte, Theme-Auswahl, beide Datumsschalter und Kurz-/Langform prüfen.
  - Siehe: .scratch/android-widget-konzept/Konzept.md#einstellungen-je-widget, .scratch/android-widget-konzept/index.html
- [ ] T40 Android: Widget-Interaktion und Lebenszyklus absichern
  - Warum: Ein Widget ist ein dauerhafter Einstiegspunkt; seine Aktionen und Inhalte müssen auch nach Prozessende, Größenänderung und Berechtigungswechsel sinnvoll bleiben.
  - Fertig, wenn: Plus direkt „Neuer Termin“ öffnet, Termin-/Vorbereitungsziele in den passenden Daylet-Kontext führen, Größenänderungen ohne abgeschnittene Inhalte neu rendern und fehlende Kalenderberechtigung beziehungsweise leere Daten verständliche Zustände zeigen.
  - [ ] Deep Links und eindeutige PendingIntents pro Widget-Instanz implementieren.
  - [ ] Größenwechsel, mehrere Widget-Instanzen, Neustart und Prozess-Neustart durchspielen.
  - [ ] Aktualität und Darstellbarkeit an hellen/dunklen Launchern sowie bei maximaler Transparenz prüfen.
  - Siehe: .scratch/android-widget-konzept/Konzept.md#interaktion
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
