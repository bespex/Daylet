# ROADMAP: Eigene Daten und Kalender des Handys

Ziel: Daylet merkt sich seine Daten dauerhaft, liest am Handy die echten Kalender und gleicht seine
eigenen Daten über CalDAV zwischen Desktop und Handy ab, auch nach Offline-Zeiten. Es erinnert an Termine, und der
Desktop kann, was das Handy kann.

Stand: 2026-12-20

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

Status: offen

Ziel: Handy und Desktop zeigen dieselben Vorbereitungen, Typen und Einstellungen.

Voraussetzung: E2, E3

- [ ] T10 Android: Kopplung und Hintergrund-Abgleich (Stufe „Mit Desktop“)

Prüfung: Am Handy abgehakt, am Desktop nach dem nächsten Abgleich abgehakt, und umgekehrt.

## E5: Erinnerungen an Termine am Handy

Status: in Arbeit

Ziel: Das Handy erinnert zuverlässig an Termine und Geburtstage, die alte Kalender-App kann dort schweigen.

Voraussetzung: E2

- [x] T13 Einstellbare Benachrichtigungen: Termine am Handy

Prüfung: Verschobener und abgesagter Termin, Neustart und Tiefschlaf im Emulator; eine Woche am Handy ohne Ausfall.

## E6: Vorbereitungen melden

Status: offen

Ziel: Was heute noch offen ist, meldet sich einmal am Abend und lässt sich dort erledigen.

Voraussetzung: E5

- [ ] T15 Offene Vorbereitungen melden

Prüfung: Ein Haken aus der Meldung steht in der App; ist alles erledigt, kommt keine Meldung.

## E7: Regeln und Tagesüberblick

Status: offen

Ziel: Erinnerungen lassen sich je Kalender und je Typ einstellen, ein Überblick am Morgen ist möglich.

Voraussetzung: E5

- [ ] T16 Erinnerungen je Kalender und je Typ, Tagesüberblick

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

Status: offen

Ziel: Das Widget ordnet Termine, freie Zeit, Reisen und zukünftige Vorbereitungen passend zur verfügbaren Fläche an.

Voraussetzung: E13

- [ ] T38 Android: Widget-Layouts von 1×1 bis 4×4

Prüfung: 1×1 und 2×1 zeigen kein Datum, 4×2 bietet ein gut lesbares zweizeiliges Kurzdatum und 4×4 zeigt Heute, morgen und nächste wichtige Ereignisse untereinander ohne abgeschnittene Inhalte.

## E15: Android: Widget-Einstellungen je Instanz

Status: offen

Ziel: Transparenz, Erscheinungsbild und Datum lassen sich je Widget einstellen.

Voraussetzung: E14

- [ ] T39 Android: Einstellungen je Widget-Instanz

Prüfung: Jede Instanz behält ihre eigene Auswahl für Transparenz, System/Hell/Dunkel, Wochentag, Kalendertag und Lang-/Kurzform; das Jahr wird nie angezeigt.

## E16: Android: Widget-Interaktion und Lebenszyklus

Status: offen

Ziel: Das Widget öffnet passende Daylet-Aktionen und bleibt nach Größenwechseln, Neustarts und Datenänderungen verlässlich.

Voraussetzung: E13, E14, E15

- [ ] T40 Android: Widget-Interaktion und Lebenszyklus absichern

Prüfung: Plus öffnet „Neuer Termin“, Ereignisse führen in ihren Daylet-Kontext, mehrere Widget-Instanzen bleiben unabhängig und Zustände ohne Datenzugriff sind verständlich.
