# TODO

<!-- Nächste Kennungen: T12, I1. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen, notwendige Abklärungen -->

## Aufgaben
- [ ] T3 Lokaler Speicher im Kern (SQLite)
  - Warum: Bisher hält `daylet-view` alles im Speicher. Nach einem Neustart sind Haken und Typen weg.
  - Fertig, wenn: Vorbereitungen, eigene Typen, ignorierte Vorschläge und Einstellungen einen
    Neustart überstehen, auf Desktop und Handy.
  - [ ] eigenes Crate `daylet-store` (`rusqlite` mit `bundled`), Schema mit Version
  - [ ] Ids nach §3.3 fest aus Termin-UID, Vorkommen und Vorbereitung (`preparation_id`)
  - [ ] `daylet-view` liest und schreibt über den Speicher; Beispieldaten nur noch für die Vorschau
  - Siehe: umsetzung.md#33-daylets-eigene-daten-im-kalender
- [ ] T4 Warteschlange für Änderungen
  - Warum: Offline geänderte Einträge müssen beim nächsten Abgleich hinaus, in der richtigen Folge.
  - Fertig, wenn: Jede Änderung einen Eintrag in der Warteschlange hinterlässt, mehrere Änderungen am
    selben Eintrag zu einer zusammenfallen und Tests das zeigen.
- [ ] T5 Daylet-Block lesen und schreiben (`VTODO` ↔ Vorbereitung, Typ, Einstellungen, Ignoriert)
  - Warum: Das ist das Format auf dem Server. Es lässt sich ohne Netz vollständig testen.
  - Fertig, wenn: Hin und zurück verlustfrei, Text anderer Apps vor `---daylet---` und unbekannte
    Eigenschaften bleiben stehen (Tests mit `calcard`).
- [ ] T6 Android: Kalender und Kontakte des Handys lesen (Stufe „Allein“)
  - Warum: Das Handy zeigt bisher nur Beispieldaten.
  - Fertig, wenn: Nach erteilter Berechtigung die echten Termine und Geburtstage im Tag stehen und
    Haken über T3 erhalten bleiben.
  - [ ] Berechtigungen `READ_CALENDAR`, `READ_CONTACTS`, freundliche Ablehnung
  - [ ] Vorkommen aus `CalendarContract.Instances`, UID aus `Events.UID_2445`, Ersatz über Titel und
    Beginn ohne UID (§3.4)
  - [ ] Geburtstage aus `ContactsContract` (Typ 3), vCard-UID aus `RawContacts.SYNC1`; einen
    Geburtstagskalender vom Server ausblenden
  - [ ] Kalender wählen („welche Kalender zählen“), Adresse der Sammlung aus `CAL_SYNC1` merken
  - [ ] Kotlin liest nur roh und übergibt an den Kern; Erkennung und Ansicht bleiben in Rust
  - Siehe: umsetzung.md#32-android-kalender-des-handys-caldav-für-den-abgleich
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
