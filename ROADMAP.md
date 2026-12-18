# ROADMAP: Eigene Daten und Kalender des Handys

Ziel: Daylet merkt sich seine Daten dauerhaft, liest am Handy die echten Kalender und gleicht seine
eigenen Daten über CalDAV zwischen Desktop und Handy ab, auch nach Offline-Zeiten.

Stand: 2026-12-18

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
- [ ] T8 Abgleich der Daylet-Sammlung
- [ ] T9 Desktop: Verbindung einrichten und regelmäßig abgleichen

Prüfung: Offline abgehakt, wieder online, der Eintrag steht abgehakt auf dem Server und in einer anderen Aufgaben-App.

## E4: Handy und Desktop gekoppelt

Status: offen

Ziel: Handy und Desktop zeigen dieselben Vorbereitungen, Typen und Einstellungen.

Voraussetzung: E2, E3

- [ ] T10 Android: Kopplung und Hintergrund-Abgleich (Stufe „Mit Desktop“)

Prüfung: Am Handy abgehakt, am Desktop nach dem nächsten Abgleich abgehakt, und umgekehrt.
