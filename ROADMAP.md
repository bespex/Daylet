# ROADMAP: Eigene Daten und Kalender des Handys

Ziel: Daylet merkt sich seine Daten dauerhaft, liest am Handy die echten Kalender und gleicht seine
eigenen Daten über CalDAV zwischen Desktop und Handy ab, auch nach Offline-Zeiten. Es erinnert an Termine, und der
Desktop kann, was das Handy kann.

Stand: 2026-12-25

## E1: Offline speichern

Status: in Arbeit

Ziel: Haken, Typen und Einstellungen überstehen einen Neustart, jede Änderung steht für den Abgleich bereit.

- [x] T3 Lokaler Speicher im Kern (SQLite)
- [x] T4 Warteschlange für Änderungen
- [x] T5 Daylet-Block lesen und schreiben (`VTODO` ↔ Vorbereitung, Typ, Einstellungen, Ignoriert)

Prüfung: Tests im Kern grün; Desktop-Vorschau und Handy behalten einen Haken nach dem Neustart.

## E2: Android allein

Status: in Arbeit

Ziel: Das Handy zeigt die echten Termine und Geburtstage und speichert Daylets Daten lokal.

Voraussetzung: E1

- [x] T6 Android: Kalender und Kontakte des Handys lesen (Stufe „Allein“)

Prüfung: Auf dem Handy mit DAVx⁵ erscheinen Termine und Geburtstage ohne Doppel, ein Haken bleibt erhalten.

## E3: Abgleich über CalDAV

Status: in Arbeit

Ziel: Der Desktop liest seine Kalender über CalDAV/CardDAV und gleicht die Daylet-Listen mit dem Server ab.

Voraussetzung: E1

- [x] T7 CalDAV-Client `daylet-dav`
- [x] T11 Desktop: Termine und Geburtstage über CalDAV/CardDAV lesen
- [x] T23 Desktop: Konto einrichten, Kalender wählen
- [x] T8 Abgleich der Daylet-Sammlung
- [x] T9 Desktop: Daylet-Listen wählen und regelmäßig abgleichen

Prüfung: Offline abgehakt, wieder online, der Eintrag steht abgehakt auf dem Server und in einer anderen Aufgaben-App.

## E4: Handy und Desktop gekoppelt

Status: gebaut, Abnahme offen (T56)

Ziel: Handy und Desktop zeigen dieselben Vorbereitungen, Typen und Einstellungen.

Voraussetzung: E2, E3

- [x] T10 Android: Kopplung und Hintergrund-Abgleich (Stufe „Mit Desktop“)

Prüfung: Am Handy abgehakt, am Desktop nach dem nächsten Abgleich abgehakt, und umgekehrt.

## E5: Erinnerungen an Termine am Handy

Status: in Arbeit

Ziel: Das Handy erinnert zuverlässig an Termine und Geburtstage, die alte Kalender-App kann dort schweigen.

Voraussetzung: E2

- [x] T13 Einstellbare Benachrichtigungen: Termine am Handy

Prüfung: Verschobener und abgesagter Termin, Neustart und Tiefschlaf im Emulator; eine Woche am Handy ohne Ausfall.

## E6: Vorbereitungen melden

Status: erledigt

Ergebnis: Was heute noch offen ist, meldet sich einmal am Abend, am Handy und am Desktop, und lässt sich dort erledigen oder auf morgen legen.

- [x] T15 Offene Vorbereitungen melden

## E7: Regeln und Tagesüberblick

Status: offen

Ziel: Erinnerungen lassen sich je Kalender und je Typ einstellen, ein Überblick am Morgen ist möglich.

Voraussetzung: E5

- [ ] T16 Erinnerungen je Kalender und je Typ, Tagesüberblick
- [ ] T55 *Jetzt möglich* melden, wenn der Vorlauf beginnt

Prüfung: Tests im Kern für jede Ebene der Rangfolge.

## E8: Erinnerungen am Desktop

Status: erledigt

Ergebnis: Der Desktop erinnert über die Meldungen des Systems, wenn man es einschaltet, holt nach dem Aufwachen nach und hat Einstellungen wie das Handy, dazu den Start beim Anmelden.

## E9: Termine anlegen und bearbeiten am Handy

Status: in Arbeit

Ziel: Termine lassen sich am Handy ansehen, anlegen, verschieben, ändern und löschen, samt eigener Erinnerung.

Voraussetzung: E5

- [x] T18 Vorhandene Termine am Handy bearbeiten, mit eigener Erinnerung
- [x] T20 Benutzerführung für Termine: ansehen, verschieben, anlegen, löschen, Tag wählen
- [x] T22 Ort aus Adressbuch und früheren Terminen vorschlagen
- [x] T24 Leiste unten: Plus in der Mitte, Tag und Ausblick links, Typen und Einstellungen rechts

Prüfung: Die Änderung steht nach dem Abgleich auch in einer anderen Kalender-App; Serien bleiben vollständig.

## E10: Desktop: Tag und Woche wie am Handy

Status: erledigt

Ergebnis: Kopf mit Datum und Monat, große Wochenleiste im Sonnenband, Tagesliste wie am Handy mit Menüs an Maus und Tastatur.

## E11: Desktop: Termine ansehen

Status: erledigt

Ergebnis: Ein Klick auf einen Termin (Tag, *Voraus*, Woche) zeigt sein Blatt wie am Handy, gelesen aus dem Kalenderobjekt.

## E12: Desktop: Termine ändern

Status: erledigt

Ergebnis: Termine werden am Desktop wie am Handy angelegt, verschoben, bearbeitet und gelöscht, über CalDAV geschrieben, mit Ortsvorschlag.

## E13: Android: Widget-Daten und Aktualisierung

Status: erledigt

Ergebnis: Das Android-Widget liest Daylets heutige Termine und Vorbereitungen aus dem Kern und aktualisiert nach App- sowie Kalenderänderungen.

## E14: Android: Widget-Layouts von 1×1 bis 4×4

Status: erledigt

Ergebnis: Das Widget zeigt je nach Platz Tagesinhalt, das große zweizeilige Kurzdatum oder den mehrtägigen Ausblick untereinander; Plus öffnet „Neuer Termin“.

## E15: Android: Widget-Einstellungen je Instanz

Status: erledigt

Ergebnis: Jede Widget-Instanz speichert eigene Transparenz-, Theme- und Datumseinstellungen, mit Live-Vorschau bei der Konfiguration.

## E16: Android: Widget-Interaktion und Lebenszyklus

Status: erledigt

Ergebnis: Widget-Aktionen öffnen den passenden Daylet-Kontext; Datenänderungen aktualisieren die Widgets, und Einstellungen sowie Klickziele bleiben je Instanz getrennt.

## E17: Desktop: Lesezugang für Assistenten

Status: erledigt

Ergebnis: `daylet mcp` gibt einem KI-Assistenten Termine, Vorbereitungen und freie Zeit zum Lesen; ändern kann er nichts.
Spex trägt über `daylet mcp --spex` ein, was der Mensch dort bestätigt hat.
Die Brille unter dem Sonnenband und auf dem Terminblatt öffnet Spex mit diesem Tag oder Termin.

## E18: Gemeinsame Bausteine

Status: gebaut, Abnahme offen

Ziel: Kalender- und Kontaktzugriff und die Verbindung zu den Geschwistern kommen aus dem Kit; für den Nutzer ändert sich nichts.

Voraussetzung: Kit K7

- [x] T46 `daylet-dav` und das Lesen der Adressbücher ins Kit geben
- [x] T47 Auf den gemeinsamen Baustein `bespex-spexlet` umstellen

Prüfung: Tests grün; Konto, Abgleich, `daylet mcp` und Spex laufen wie vorher.

## E19: Kontakte und Konten

Status: offen

Ziel: Daylet findet Personen für Spex und bietet sein Konto den Geschwistern an.

Voraussetzung: E18

- [x] T48 Kontakte ganz lesen, Werkzeug `find_contact`
- [ ] T49 Konten anbieten und angebotene übernehmen

Prüfung: Maillet übernimmt das Konto mit einem Klick; in `accounts.json` steht kein Passwort.

## E20: Verbinden

Status: offen

Ziel: Termine kennen die Mail, aus der sie kommen, und die Aufgabe, die sie vorbereitet.

Voraussetzung: E18, Tasqlet 3.5

- [ ] T50 Werkzeuge für die Geschwister: `draft`, `open`, `links`, `undo`
- [ ] T51 Vorbereitung in Tasqlet planen

Prüfung: Eine Vorbereitung in Tasqlet planen und dort erledigen, der Schatten schrumpft; ohne Tasqlet fehlt nur der Knopf.

## E21: Termine und Mail

Status: offen

Ziel: Einladungen und freie Zeiten gehen ohne Abtippen zwischen Maillet und Daylet hin und her.

Voraussetzung: E20

- [ ] T52 Werkzeug `busy`: belegte Zeiten ohne Titel und Ort
- [ ] T53 Zugesagte Einladung aus Maillet eintragen
- [ ] T54 *Schreiben an …* am Termin

Prüfung: Eine zugesagte, dann verschobene Einladung steht einmal und zur neuen Zeit im Kalender.

## E22: Der Chip am Termin und die Suche

Status: erledigt

Ziel: Jeder Termin zeigt an einer Stelle, was Daylet zu ihm fragt oder anbietet; alles andere findet man.

Gebaut am 2026-12-25 (app-beschreibung.md §3).

- [x] T57 Suche auf beiden Geräten
- [x] T58 Neue Funktionen am Chip: Anrufen, Schreiben, Folgetermin

Prüfung: Auf beiden Geräten durchgespielt, Tests im Kern für Treffer und Funktionen.

## E23: Jeden Termin von überall öffnen

Status: offen

Ziel: In jeder Ansicht öffnet ein Tipp oder Klick auf einen Termin sein Blatt zum Ansehen, Bearbeiten und Löschen.

- [ ] T59 Android: Termine in Wochenliste und Monat direkt öffnen
- [ ] T60 Desktop: Termine in den Planer-Wochen und im Hover-Kärtchen direkt öffnen

Prüfung: Alle Ansichten auf beiden Geräten durchgespielt, mit Serie, mehrtägigem Termin und Geburtstag.

## E24: Die Kalender-App ablösen

Status: offen

Ziel: Was der Durchsicht gegen die Vision (2026-12-24) nach noch fehlt, damit Daylet andere Kalender-Apps ersetzt (T14).

Voraussetzung: E4 abgenommen (T56)

- [ ] T61 Android 0.1.0 veröffentlichen
- [ ] T62 Desktop: mehrere Konten
- [ ] T35 Desktop: Einladungen sicher erkennen
- [ ] T63 Einladungen beantworten: zusagen, vielleicht, absagen
- [ ] T64 Serien: „dieser und alle folgenden“ ändern und löschen
- [ ] T65 Eigene Typen löschen, umbenennen und ihre Stichworte ändern
- [ ] T66 Desktop: freie Zeiten nach Dauer suchen und *Andere fragen*
- [ ] T34 Prüfen, ob andere Kalender-Apps die Termine des Desktops zur richtigen Zeit zeigen

Prüfung: Vier Wochen ohne andere Kalender-App, ohne ausgefallene Erinnerung und ohne verlorene Vorbereitung.
