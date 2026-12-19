# ROADMAP: Eigene Daten und Kalender des Handys

Ziel: Daylet merkt sich seine Daten dauerhaft, liest am Handy die echten Kalender und gleicht seine
eigenen Daten über CalDAV zwischen Desktop und Handy ab, auch nach Offline-Zeiten. Es erinnert an Termine, und der
Desktop kann, was das Handy kann.

Stand: 2026-12-19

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
- [ ] T8 Abgleich der Daylet-Sammlung
- [ ] T9 Desktop: Daylet-Listen wählen und regelmäßig abgleichen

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

Status: offen

Ziel: Auch der Desktop erinnert an Termine, wenn man es einschaltet, und lässt sich einstellen wie das Handy.

Voraussetzung: E3, E5

- [ ] T32 Desktop: Einstellungen wie am Handy (Benachrichtigungen, Darstellung, Start)
- [ ] T17 Desktop: an Termine erinnern

Prüfung: Meldung aus dem Tray, Nachholen nach dem Aufwachen.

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

Ziel: Der Tag am Desktop zeigt dasselbe wie am Handy und lässt sich bequem mit Maus und Tastatur bedienen.

- [x] T26 Desktop: Kopf mit Datum, größere Wochenleiste, Monat zum Wählen
- [x] T27 Desktop: Tagesliste wie am Handy, mit Menüs an Maus und Tastatur
- [x] T33 Desktop: Termine nachlesen, wenn man weit blättert

Prüfung: Browser-Vorschau und Desktop-App zeigen Tag, Woche und Monat; jeder Tag ist mit Maus und Tastatur erreichbar.

## E11: Desktop: Termine ansehen

Status: in Arbeit

Ziel: Ein Klick auf einen Termin zeigt sein Blatt wie am Handy, mit Ort, Notiz, Wiederholung und Vorbereitungen.

Voraussetzung: E10

- [x] T28 Desktop: Termine über CalDAV im Einzelnen lesen
- [ ] T29 Desktop: Blatt eines Termins ansehen

Prüfung: Gegen einen Radicale öffnet jeder Termin sein Blatt; Geburtstage und fremde Einladungen zeigen nur, was geht.

## E12: Desktop: Termine ändern

Status: in Arbeit

Ziel: Termine lassen sich am Desktop anlegen, verschieben, bearbeiten und löschen, geschrieben über CalDAV.

Voraussetzung: E11

- [x] T19 Desktop: Termine über CalDAV schreiben
- [ ] T30 Desktop: Verschieben, Bearbeiten, Anlegen und Löschen im Blatt
- [ ] T31 Desktop: Ort vorschlagen

Prüfung: Gegen einen Radicale: anlegen, verschieben, eine Serie und einen ihrer Termine ändern, löschen und zurückholen;
eine andere Kalender-App sieht dasselbe.

