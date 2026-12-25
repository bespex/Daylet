# TODO

<!-- Nächste Kennungen: T59, I10. -->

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
- [ ] T56 Abgleich mit echtem Handy und Konto prüfen
  - Warum: Geprüft sind Emulator, Desktop und Testserver, nicht aber die Kamera, DAVx⁵ und ein echter Anbieter.
  - Fertig, wenn: das Handy den Code vom Bildschirm liest, die Kalender von DAVx⁵ als dieselben gelten wie am
    Desktop und ein Haken in beide Richtungen ankommt.
- [ ] T57 Suche auf beiden Geräten
  - Warum: Die Lupe im Kopf ist da, die Suche fehlt. „Wann war ich zuletzt beim Zahnarzt?“ geht sonst nur durch Blättern.
  - Fertig, wenn: Termine, Vorbereitungen und Typen gefunden werden und ein Treffer zum Tag führt.
  - Siehe: app-beschreibung.md §6
- [ ] T58 Neue Funktionen am Chip: Anrufen, Schreiben, Folgetermin
  - Warum: Sie nehmen den Weg über Telefon, Mail und Kalender ab, dort, wo der Termin steht.
  - Fertig, wenn: der Chip sie bei passenden Terminen auf beiden Geräten anbietet.
  - Siehe: app-beschreibung.md §3, T54
- [ ] T55 *Jetzt möglich* melden, wenn der Vorlauf beginnt
  - Warum: Für alles, was am Vorabend zu spät wäre. Zurückgestellt (2026-12-25), bis sich die Abendmeldung bewährt.
  - Fertig, wenn: sich die Meldung einschalten lässt; Vorgabe aus.
  - Siehe: benachrichtigungen.md#2-was-daylet-meldet
- [ ] T16 Erinnerungen je Kalender und je Typ, Tagesüberblick
  - Fertig, wenn: die Rangfolge aus dem Konzept gilt und im Kern für jede Ebene geprüft ist.
  - Siehe: benachrichtigungen.md#3-was-man-einstellen-kann
- [ ] T25 Android: *Frei* („Wann passt es?“) statt des Planers
  - Warum: Beantwortet „Wann habe ich abends drei Stunden?“. Der Planer doppelte die Zoomstufen der Hauptansicht.
  - Stand (2026-12-24): gebaut, im Emulator geprüft (auch dunkel, quer, große Schrift), nicht auf dem Handy mit echten Daten.
  - Siehe: benutzerfuehrung.md#frei-am-handy, .scratch/frei/index.html
- [ ] T41 Kern: Ausblick und Tageszeiten rechnen
  - Warum: Android rechnet beides in Kotlin; der Desktop braucht dasselbe.
  - Fertig, wenn: `outlook()` die Wochen mit freien Fenstern und Besonderem liefert, der Tag seine Tageszeiten kennt,
    Tests im Kern laufen und Android dieselben Felder benutzt.
  - Stand (2026-12-22): gebaut, im Emulator angesehen. Freie Tage (Urlaub) zählen bei „Wann passt es?“ mit.
  - Siehe: .scratch/desktop-plan/plan.md §2
- [ ] T42 Desktop: Zoomstufen W und M im Popover
  - Stand (2026-12-22): gebaut, in der Browser-Vorschau geprüft, nicht in der App mit echten Daten.
  - Siehe: .scratch/desktop-plan/plan.md §4
- [ ] T43 Desktop: Stufe T mit Tageszeiten und Farbstimmungen (hell und dunkel)
  - Stand (2026-12-22): wie T42.
  - Siehe: .scratch/desktop-plan/plan.md §4
- [ ] T44 Desktop: Planer-Fenster mit Horizont, Zeitachse 1/3/7 Tage, gewähltem Tag und Filtern
  - Stand (2026-12-22): gebaut, in der App unter X11 gegen Radicale geprüft; Wayland nicht.
  - Siehe: .scratch/desktop-plan/plan.md §3, §5
- [ ] T45 Desktop: Planer bedienen (Hover-Kärtchen, Ziehen zum Verschieben, Tastatur, rechte Maustaste)
  - Stand (2026-12-22): wie T44; ein gezogener Termin steht im Server, Rückgängig auch.
  - Siehe: .scratch/desktop-plan/plan.md §5

- [ ] T49 Konten anbieten und angebotene übernehmen
  - Erledigt: Daylet trägt sein Konto ohne Passwort in `~/.config/bespex/accounts.json` ein und beim Entfernen wieder aus.
  - Fertig, wenn: es ein Konto aus Maillet anbietet, wenn der Anbieter Kalender hat, und das Passwort erst nach dem Klick liest.
  - Siehe: ../../kit/docs/ZUSAMMENSPIEL.md §3.3
- [ ] T50 Werkzeuge für die Geschwister: `draft`, `open`, `links`, `undo`
  - Fertig, wenn: Maillet, Tasqlet und Spex das Blatt *Neuer Termin* vorausgefüllt öffnen, einen Termin zeigen, das Eingetragene zurücknehmen und fragen können, was auf eine Adresse verweist; `daylet://event/<UID>/<Tag>` öffnet den Termin.
- [ ] T51 Vorbereitung in Tasqlet planen
  - Warum: Eine Feier oder ein Umzug braucht mehrere Schritte; Daylet zeigt weiter nur eine Zeile.
  - Fertig, wenn: *In Tasqlet planen* die Aufgabe mit Verweis auf den Termin anlegt, die Zeile hinspringt und Daylet sie abhakt, sobald die Aufgabe fertig ist, mit Rückgängig. Auf einem Gerät ohne Tasqlet bleibt die Zeile von Hand abhakbar.
  - Siehe: app-beschreibung.md#4-eine-vorbereitung-im-detail, vision.md
- [ ] T52 Werkzeug `busy`: belegte Zeiten ohne Titel und Ort
  - Fertig, wenn: Maillet damit freie Zeiten einfügt und eine Einladung prüft; ein Test sichert, dass weder Titel noch Ort hinausgehen.
- [ ] T53 Zugesagte Einladung aus Maillet eintragen
  - Fertig, wenn: ein Termin aus einer Kalenderdatei mit seiner `UID` eingetragen wird und einer, den der Server schon angelegt hat, nicht doppelt entsteht. Änderung und Absage treffen denselben Termin.
  - Hinweis: hängt mit T14 (zu- und absagen) und T35 zusammen.
- [ ] T54 *Schreiben an …* am Termin
  - Fertig, wenn: Maillet eine neue Mail mit den Adressen der Teilnehmenden öffnet, bei Geburtstagen mit der des Kontakts. Personen einladen bleibt die Idee I5.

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
- I7 Termin aus Text oder Foto (KI)
  - Eine Nachricht, einen Brief oder ein Foto mit Daylet teilen; das Blatt *Neuer Termin* geht ausgefüllt auf. Die KI füllt
    nur das Blatt, gesichert wird von Hand. Ohne KI bleibt alles, wie es ist. Fortgeschickt wird nur, was man teilt.
  - Die KI läuft zuerst über einen eigenen Zugang in den Einstellungen; ein Modell auf dem Gerät kann später dazukommen.
  - Siehe: termin-aus-text.md
- I8 Vorbereitungen von der KI vorschlagen
  - Passt kein Typ („Kita-Fasching“), schlägt auf Tippen die KI ein bis drei Vorbereitungen mit Vorlauf vor. *Als Typ merken*
    macht daraus einen Typ, danach braucht es sie dafür nicht mehr. Baut auf I7 auf.
- I9 Andere fragen, wann es passt: weitere Schritte
  - Gebaut ist: Zeiten vorschlagen, als Text teilen, Antworten eintragen, *Nehmen* (benutzerfuehrung.md#frei-am-handy).
  - Später: ein Link ohne Server zum Antippen, verdichtete Wochen für weit voraus.
  - Siehe: .scratch/frei/index.html
