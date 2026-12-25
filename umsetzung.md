# Daylet – Plan der Umsetzung

Stand: 2026-12-16 · Grundlage: [vision.md](vision.md), [app-beschreibung.md](app-beschreibung.md),
Clickdummy `.scratch/clickdummy/` · Status: Vorschlag, Teile entschieden

**Entschieden 2026-12-16:**
- Kalender und Kontakte über CalDAV/CardDAV, möglichst viele Anbieter. **Google, iCloud und
  Microsoft sind kein Ziel.** Testanbieter ist **mailbox.org**.
- Auf dem Handy gleicht **DAVx⁵** Kalender und Kontakte ab; Daylet liest sie vom System (3.2).
- Daylets Daten dürfen in anderen Apps sichtbar sein, die mit demselben Konto verbunden sind.
- Ordner wie bei Tasqlet: `desktop/`, `android/`, `crates/`.
- **Anbieterliste wie bei Maillet:** neuer Datensatz `dav-providers/v1/` in `bespex/Data`
  (CalDAV/CardDAV-Adressen bekannter Anbieter, Hinweise wie App-Passwort), mit Schema, Prüfskript,
  mitgelieferter Kopie und Abruf von `main`. Bei der Einrichtung genügen E-Mail und Passwort;
  unbekannte Anbieter über `.well-known/caldav` oder Eingabe der Adresse.
- **Kein Archiv:** Einträge vergangener Ereignisse löscht Daylet am Folgetag (3.3).

---

## 1. Technologie

Daylet folgt **Tasqlet**: gemeinsamer Kern in Rust, Desktop mit Tauri, Android mit Kotlin und
Compose, verbunden über UniFFI. Maillet-Android kommt ohne Rust aus, weil dort fast alles beim
Mail-Server liegt. Bei Daylet steckt die eigentliche Idee in der Logik: Schatten berechnen,
Wiederholungen auflösen, Typen erkennen, Daten zusammenführen. Diese Logik soll nur einmal
geschrieben und getestet werden.

| Teil | Technik | Vorlage |
|---|---|---|
| Kern | Rust (stable), Cargo-Workspace im Hauptordner | `Tasqlet/crates` |
| Desktop | Tauri 2, Frontend Svelte 5 + TypeScript, Tray über `ksni`, Popover | `Tasqlet/desktop`, `Maillet/desktop` |
| Android | Kotlin, Jetpack Compose, ab Android 13, Kern über UniFFI (`cargo-ndk`) | `Tasqlet/android` |
| Aussehen | `@bespex/themes` aus dem Kit (Rollen `--sx-*`); neue App-Farbe Sonnen-Gold | `kit/themes` |
| Kalender und Kontakte | iCalendar/vCard einlesen und Wiederholungen auflösen: `calcard`; CalDAV/CardDAV: `libdav` oder ein schmaler eigener Client über `reqwest` | – |
| Lokaler Speicher | SQLite (`rusqlite`) als Zwischenspeicher und Warteschlange für Änderungen | – |
| Geheimnisse | Desktop: Schlüsselbund (`keyring`); Android: Keystore | Tasqlet, Maillet |
| Daten aus `bespex/Data` | Typ-Katalog `daylet-types/v1/`, mitgelieferte Kopie, Abruf von `main` | `storage-providers`, `mail-providers` |

**Aufbau des Repositorys** (wie bei Tasqlet; Ordner am 2026-12-16 so angelegt):

```
Daylet/
├── crates/
│   ├── daylet-core/   Domäne: Ereignis, Vorkommen, Typ, Vorbereitung, Schatten, Sonne, Vorschläge
│   ├── daylet-store/  Daylets eigene Daten auf dem Gerät (SQLite), Warteschlange, Daylet-Block in `VTODO`
│   └── daylet-view/   Was beide Apps zeigen: Tag, Woche, Chip, Typen als JSON
├── desktop/           Tauri-App (src-tauri/, src/)
├── android/           Android-App (app/, ffi/ mit UniFFI)
└── docs/              Konzept, Entscheidungen, Clickdummy als Zielbild
```

## 2. Gemeinsame Bausteine

### Im Kern (Rust, für beide Apps)

| Baustein | Aufgabe |
|---|---|
| **Modell** | `Event` (aus Kalender oder Adressbuch), `Occurrence` (ein Vorkommen eines wiederkehrenden Termins), `EventType`, `Preparation` (Name, erledigt, für heute vorgenommen), `Chip` |
| **Schatten** | Je Vorkommen die offenen Vorbereitungen; was davon unter *Heute* und was unter *Voraus* steht |
| **Sonne** | Freie Zeit je Tag aus Terminen und Tagesrahmen (z. B. 7–22 Uhr), der Satz zum Tag („Freier Nachmittag ab 16 Uhr“), die Wochenliste mit den freien Stücken je Tag (`sheet`) |
| **Typen** | Erkennung (Stichworte im Titel, Kalender, Kontakt-Geburtstag), Vorbereitungen je Typ, Katalog übernehmen, „Als Typ merken“ |
| **Chip** | Welcher Termin einen Chip trägt, was er fragt (mit Begründung) und was er anbietet; die Antwort wird gemerkt |
| **Ereignisquellen** | Eine Schnittstelle `EventSource`; dahinter CalDAV/CardDAV (Desktop) oder die Kalender und Kontakte des Handys, abgeglichen von DAVx⁵ (Android, siehe 3.2) |
| **Speicher und Abgleich** | SQLite als Zwischenspeicher, Warteschlange für Änderungen (offline), Abgleich mit der Daylet-Sammlung (siehe 3.3), Zusammenführen bei gleichzeitigen Änderungen |
| **Suche** | Über Vorbereitungen, Ereignisse und Typen, mit kleinen Tippfehlern; Serien nur einmal (`search`) |
| **Katalog** | Typ-Katalog aus `bespex/Data` laden, prüfen, zwischenspeichern, mitgelieferte Kopie |

Der Kern kennt keine Oberfläche. Er wird mit Tests geprüft, die bei Tasqlet bewährt sind: Folgen
beliebiger Aktionen halten alle Regeln ein, zwei Geräte gleichen ab und landen beim selben Stand.

**`bespex-dav` weiß nichts von Daylet** (entschieden 2026-12-16; seit 2026-12-24 im Kit, vorher `daylet-dav` hier). Das
Crate kann Erkennung aus der Adresse, Anmeldung, Anbieterliste `dav-providers`, PROPFIND/REPORT, Lesen und Schreiben von
Einträgen mit ETag, Abgleich über `sync-collection` oder ctag und das Lesen der Kontakte. Was ein Daylet-Eintrag ist (der
Daylet-Block in `DESCRIPTION`, die festen UIDs), steht in `daylet-core`. Maillet nutzt dasselbe Crate für seine Kontakte.

**Abgrenzung zu Tasqlet:** Daylet nutzt Aufgabenlisten nur als Ablage für seine eigenen Daten. Es
liest keine fremden Aufgabenlisten und ist keine Aufgaben-App. Tasqlet bleibt bei seinem Abgleich
über S3: Checklisten, Notizen und Fokus passen nicht verlustfrei in `VTODO`, wie der Spike bei
mailbox.org zeigt. Ein Import oder Export von CalDAV-Aufgaben in Tasqlet wäre ein eigenes Thema.

### Je Plattform

| Desktop | Android |
|---|---|
| Tray-Symbol mit Punkt für offene Schatten, Popover (eine Spalte, Umschaltung Tag/Woche) | Eine Spalte, Wochenleiste zum Aufziehen, Zwei-Finger-Zoom, Wischen |
| Ereignisse über CalDAV/CardDAV | Ereignisse aus den Kalendern und Kontakten des Handys (DAVx⁵); eigene CalDAV-Verbindung nur zur Daylet-Liste |
| Verbindungen, Einstellungen, Typen als Unteransichten im Popover (app-beschreibung.md §8) | dieselben drei Seiten als Unteransichten |
| `src/backend.ts` mit Mock für die Browser-Vorschau | Hintergrund-Abgleich über den JobScheduler |

### Über die App hinaus

- **Kit:** App-Farbe Daylet, Logo-Wortzeichen, Bausteine wie bei Tasqlet und Maillet.
- **`bespex/Data`:** neue Datensätze `daylet-types/v1/` (Typ-Katalog) und `dav-providers/v1/`
  (Anbieterliste, nach dem Vorbild von `mail-providers`), je mit Schema und Prüfskript.

## 3. Kalender als Grundlage

### 3.1 Desktop: nur CalDAV und CardDAV

Linux hat keinen gemeinsamen Kalenderspeicher für alle Desktops (GNOME: Evolution Data Server,
KDE: Akonadi). Der Desktop spricht daher selbst CalDAV und CardDAV. Er liest Termine und
Geburtstage, und er legt Daylets eigene Daten in einer eigenen Sammlung auf demselben Server ab
(3.3).

### 3.2 Android: Kalender des Handys, CalDAV für den Abgleich

Android stellt alle Kalender, die auf dem Handy abgeglichen werden, über `CalendarContract`
bereit (Google, DAVx⁵, Exchange, lokale Kalender), die Geburtstage über `ContactsContract`.
Daraus ergeben sich zwei Stufen:

**Entschieden: Termine und Kontakte kommen auf dem Handy von DAVx⁵.** DAVx⁵ gleicht CalDAV und
CardDAV mit dem System ab; jede Kalender-App des Handys sieht dieselben Daten, und Daylet liest
sie von dort. Eine eigene CalDAV-Anbindung für Termine hätte genau das Problem, das du nennst: Der
Kalender des Handys bliebe ohne DAVx⁵ leer, man bräuchte es also trotzdem und hätte alles doppelt
(zwei Abrufe, zwei Stände, die kurz auseinanderlaufen). Daylet würde damit DAVx⁵ nachbauen.

**Daylets eigene Liste** (Vorbereitungen, Typen, Einstellungen) schreibt Daylet dagegen **selbst
über CalDAV**, auch auf dem Handy. DAVx⁵ kann Aufgabenlisten zwar ebenfalls abgleichen, legt sie
aber in einer Aufgaben-App ab (jtx Board, Tasks.org oder OpenTasks). Daylet hinge dann von einer
dritten App und ihrer Schnittstelle ab und würde erst beim nächsten Lauf von DAVx⁵ abgeglichen.
Der eigene Weg ist klein, weil der Kern ihn für den Desktop ohnehin enthält. Gleicht DAVx⁵ die
Liste „Daylet“ zusätzlich in eine Aufgaben-App ab, schadet das nicht.

| Stufe | Termine und Geburtstage | Daylets eigene Daten | Einrichtung |
|---|---|---|---|
| **Allein** | Kalender und Kontakte des Handys (DAVx⁵ oder andere) | nur auf dem Handy (SQLite) | keine, nur Berechtigung erteilen |
| **Mit Desktop** | wie oben | Liste „Daylet“ auf dem CalDAV-Server | Zugang zum selben Konto: Kopplung per QR-Code vom Desktop (wie bei Tasqlet) oder Eingabe |

Der Code vom Desktop enthält Adresse, Benutzernamen und **Passwort**. Er entsteht erst auf Nachfrage und nach einer
Warnung, steht zwei Minuten und wird weder gespeichert noch protokolliert. Am Handy liegt das Passwort verschlüsselt,
der Schlüssel im Keystore. Abgeglichen wird beim Öffnen, kurz nach einer Änderung und im Hintergrund, sobald Android
es zulässt (frühestens alle 15 Minuten).

Kalender, die nur das Handy kennt (`android:<Nr>`), behalten ihre Auswahl auf dem Handy; der Desktop erfährt nichts von
ihnen. Nennt die gemeinsame Auswahl keinen Kalender, den das Gerät hat, zählen alle, statt dass der Tag leer wird
(`daylet_view::choice`).

Der Abgleich kann schneller sein als DAVx⁵: Dann kennt das andere Gerät den neuen Tag eines verschobenen Termins noch
nicht. Es zieht eine Vorbereitung deshalb nur um, wenn es den Termin selbst schon an diesem Tag gesehen hat.

Die Zugangsdaten von DAVx⁵ kann Daylet nicht mitbenutzen: Android gibt Passwörter fremder Konten
nicht heraus. Darum die Kopplung vom Desktop aus.

**Dieselben Termine auf beiden Geräten erkennen.** Eine Vorbereitung muss am Desktop und am Handy
zum selben Termin gehören:
- Termin: über seine UID. CalDAV liefert sie direkt; am Handy legt DAVx⁵ sie im System ab
  (`Events.UID_2445`). Bei Wiederholungen zusätzlich das Datum des Vorkommens.
- Geburtstag: über die UID des Kontakts (vCard `UID`) und das Jahr.
- Kalender (für die gemeinsame Einstellung „welche Kalender zählen“): über die Adresse der
  Sammlung auf dem Server. DAVx⁵ legt sie am Kalender des Handys ab.

**Geprüft am Handy (2026-12-16, DAVx⁵ mit mailbox.org):**
- Kalender von DAVx⁵ haben den Kontotyp `bitfire.at.davdroid`; die Adresse der Sammlung steht in
  `Calendars.CAL_SYNC1` (nicht in `NAME`) und ist dieselbe wie am Desktop.
- Jeder Termin trägt `UID_2445`.
- Kontakte von DAVx⁵ haben den Kontotyp `at.bitfire.davdroid.address_book`; die vCard-`UID` steht
  in `RawContacts.SYNC1` (`SOURCE_ID` ist der Dateiname, `SYNC2` das ETag). Geburtstage liegen als
  Kontakt-Ereignis Typ 3 (`yyyy-MM-dd`) vor, so viele wie im Geburtstagskalender des Servers.
- Den Geburtstagskalender des Servers synchronisiert DAVx⁵ nur, wenn der Nutzer ihn auswählt. Am
  Handy liest Daylet Geburtstage aus den Kontakten und blendet einen solchen Kalender aus, damit
  nichts doppelt erscheint.
- Am Handy liegen auch Kalender anderer Konten (z. B. Google). Daylet zeigt sie an, wenn der
  Nutzer sie wählt; abgleichen lassen sich Vorbereitungen dazu nur, wenn derselbe Kalender auch
  über CalDAV erreichbar ist.

### 3.3 Daylets eigene Daten im Kalender

Daylet speichert nur, was es selbst hinzufügt. Termine schreibt es nur, wenn der Nutzer sie
anlegt, ändert oder löscht (am Handy, [benutzerfuehrung.md](benutzerfuehrung.md)), Kontakte nie.

| Was | Gilt für | Ablage |
|---|---|---|
| Vorbereitung (Name, erledigt, für heute vorgenommen, Vorlauf, falls abweichend vom Typ) | beide Geräte | je eine `VTODO` in der Liste „Daylet“: `SUMMARY`, `STATUS:COMPLETED`, „für heute“ als `DTSTART` (Beginn, keine Frist); Termin-UID, Vorkommen und Art im Daylet-Block von `DESCRIPTION` |
| Eigene Typen (mit Vorlauf je Vorbereitung) | beide Geräte | je Typ eine `VTODO` in der Liste „Daylet · Typen“, Inhalt im Daylet-Block (`"kind":"type"`) |
| Gemeinsame Einstellungen (welche Kalender zählen, Tagesrahmen für die Sonne, allgemeine Erinnerungen) | beide Geräte | eine `VTODO` „Einstellungen“ in „Daylet · Typen“ (`"kind":"settings"`) |
| Antwort, ob ein Typ passt | beide Geräte | je Termin eine kleine `VTODO` in „Daylet · Typen“ (`"kind":"dismissed"`, `fits` sagt, ob er passt; fehlt es, passt er nicht), räumt sich nach dem Ereignis weg |
| Frei und weg | beide Geräte | je beantwortetem Eintrag eine kleine `VTODO` in „Daylet · Typen“ (`"kind":"absence"`, `until` ist der letzte Tag), räumt sich nach diesem Tag weg. Pausierende Kalender stehen in den Einstellungen (`paused`) |
| Erinnern an oder aus, schon Gemeldetes | nur dieses Gerät | lokaler Speicher (`meta`) |
| Aussehen, Popover-Position, Autostart, Typ-Katalog aktuell halten | nur dieses Gerät | lokale Datei wie bei Tasqlet (`settings.json`) |

**Daylet-Block statt eigener Eigenschaften** (entschieden nach dem Spike, 2026-12-16): mailbox.org
(Open-Xchange) verwirft beim Speichern alle `X-*`-Eigenschaften sowie `RELATED-TO`, `URL`,
`COMMENT`, `LOCATION` und `CONTACT`. Erhalten bleiben `SUMMARY`, `DESCRIPTION`, `DTSTART`, `DUE`,
`STATUS`, `COMPLETED`, `PERCENT-COMPLETE`, `PRIORITY` und `CATEGORIES`. Daylet legt seine Angaben
deshalb in `DESCRIPTION` ab: nach einer Markierungszeile `---daylet---` folgt eine JSON-Zeile
(`{"v":1,"kind":…,"event":…,"occ":…}`). Text vor der Markierung gehört anderen Apps und bleibt
stehen. Die UID eines Eintrags bildet Daylet fest aus Termin-UID, Vorkommen und Vorbereitung, so
findet es ihn ohne Suche und legt ihn auf zwei Geräten nicht doppelt an.

**Sparsam schreiben:** Vorbereitungen, die ein Typ vorgibt, werden nicht für jedes Vorkommen
angelegt. Der Kern berechnet sie und schreibt erst dann einen Eintrag, wenn der Nutzer etwas
ändert: abhaken, für heute vornehmen, umbenennen, entfernen, an Tasqlet übergeben. Eine
wöchentliche Müllabfuhr erzeugt so nur einen Eintrag pro erledigtem Haken, nicht 52 im Voraus.
**Vergangenes löscht Daylet sofort** (entschieden 2026-12-16): Ist ein Ereignis vorbei, löscht
Daylet am Folgetag alle seine Einträge, erledigte wie offene. Aufgeräumt wird erst, wenn die Kalender
gelesen sind: Was verschoben wurde, ist dann schon mitgezogen (`daylet_view::preps`). Daylet führt kein Archiv; wer
zurückblickt, sieht nur noch die Termine, wie im Kalender üblich.

**Nur `VTODO`, für möglichst viele Anbieter.** Weil Daylets Daten in anderen Apps sichtbar sein
dürfen, braucht Daylet nichts Ausgefallenes: Aufgabenlisten mit `VTODO` kann fast jeder
CalDAV-Server (mailbox.org, Nextcloud, Baïkal, Radicale, Fastmail, Posteo, SOGo …). Eigene
Eigenschaften an der Sammlung oder `VJOURNAL` wären unsichtbarer, aber längst nicht überall
vorhanden. Typen und Einstellungen liegen in einer **zweiten Liste „Daylet · Typen“**, damit die
Liste „Daylet“ in anderen Apps nur echte Vorbereitungen zeigt. Wer die zweite Liste dort stört,
blendet sie aus.

**Liste anlegen:** Daylet sucht die beiden Listen nach ihrem Namen und legt fehlende selbst an
(`MKCALENDAR` mit `VTODO`). Erlaubt der Server das nicht, legt der Nutzer sie im Web-Kalender seines
Anbieters unter denselben Namen an; Daylet sagt das in *Verbindungen* und findet sie dann. Manche Server vergeben
den Pfad der neuen Liste selbst (mailbox.org); Daylet liest ihn danach per `PROPFIND` zurück und
merkt sich den Pfad, nicht den Namen.

**Gleichzeitige Änderungen:** Jede Vorbereitung ist ein eigener Eintrag, Konflikte sind daher
selten. Geschrieben wird mit `If-Match` (ETag). Schlägt das fehl, liest Daylet neu und führt
zusammen. Abgeglichen wird mit `sync-collection` (RFC 6578), damit nur Änderungen übertragen werden.
Daylet merkt sich je Eintrag den Stand, den der Server zuletzt hatte, und führt davon ausgehend
zusammen (`daylet-store`, `merge.rs`):

| Fall | Ergebnis |
|---|---|
| Nur eine Seite hat ein Feld geändert (Haken, Name, „für heute“, einzelne Einstellung) | Diese Änderung gilt, auch ein zurückgenommener Haken |
| Beide haben dasselbe Feld verschieden geändert | Das Gerät, das später abgleicht, gilt |
| Eine Seite hat gelöscht | Gelöscht, auch wenn die andere geändert hat. Nur die Einstellungen kommen wieder |
| Erster Abgleich mit diesen Listen | Nichts wird gelöscht: Haken gewinnt, gleichnamige Typen werden vereint, verschiedene mit derselben Nummer bleiben beide. Bei den Einstellungen gilt der Server, also das zuerst verbundene Gerät |

**Nebeneffekt (gewollt):** Vorbereitungen stehen auch in anderen Aufgaben-Apps, die mit demselben
Konto verbunden sind, etwa in der Aufgabenansicht von mailbox.org.

**Robust gegen andere Apps:** Weil andere Apps die Einträge sehen, können sie sie auch ändern.
Daylet nimmt deshalb an, was es dort findet: Ein in einer anderen App abgehakter Eintrag gilt als
erledigt, ein umbenannter wird übernommen, ein gelöschter wird nicht neu angelegt. Unbekannte
Eigenschaften lässt Daylet beim Zurückschreiben stehen.

### 3.4 Grenzen

| Fall | Folge |
|---|---|
| **Google, iCloud, Microsoft** | kein Ziel (entschieden 2026-12-16). Am Handy erscheinen ihre Termine trotzdem, wenn sie im System liegen; der Abgleich der Daylet-Daten geht dann nur über einen CalDAV-Server. |
| **Server ohne `VTODO`** (selten, reine Kalender) | Abgleich nicht möglich; Daylet arbeitet je Gerät allein und sagt das bei der Einrichtung. |
| **Nur Handy, kein Server** | Stufe „Allein“, kein Abgleich. |
| **Termin am Handy ohne UID** (manche lokalen Kalender, nicht DAVx⁵) | Verbindung über Titel und Beginn als Ersatz. Wird er verschoben, findet Daylet ihn über seine Zeile im Kalender des Handys wieder. |

### 3.5 mailbox.org

mailbox.org beruht auf Open-Xchange und bietet Kalender, Aufgaben und Adressbuch über
CalDAV/CardDAV an; DAVx⁵ unterstützt den Dienst ausdrücklich. **Spike am 2026-12-16** (mit
Anwendungspasswort für CalDAV/CardDAV, Testliste danach gelöscht):

- Erkennung aus der Adresse klappt: `/.well-known/caldav`, Principal, Home-Sets für Kalender und
  Adressbücher.
- Kalender enthalten nur `VEVENT`, Aufgabenlisten nur `VTODO`: getrennte Sammlungen.
- `MKCALENDAR` für eine `VTODO`-Liste klappt, der Server vergibt aber einen eigenen Pfad.
- Eigene Eigenschaften gehen verloren, `DESCRIPTION` (auch mit Umlauten und JSON) bleibt: siehe
  Daylet-Block in 3.3.
- `If-Match` mit veraltetem ETag und `If-None-Match: *` auf vorhandene Einträge werden mit 412
  abgelehnt; `sync-collection` meldet Änderungen und Löschungen.
- Es gibt einen nur lesbaren **Geburtstagskalender** aus den Kontakten (jährliche Ganztagstermine
  mit Verweis auf den Kontakt). Dort liefert `sync-collection` 403; Abgleich über ctag und ganze
  Abfrage. Daylet darf Geburtstage nicht doppelt zeigen, wenn es zusätzlich `BDAY` aus CardDAV liest.
- Kalt braucht der Server für die Termine eines Kalenders über eine Minute (2026-12-22: 108 s und 73 s), auch bei wenigen
  Einträgen. Daylet zeigt deshalb beim Start den Stand vom letzten Lesen und fragt nur geänderte Kalender ab.
- Ratenbegrenzung laut Server: 500 Anfragen pro Minute, 2500 pro Stunde je Konto.

Die Werte stehen als Eintrag `mailbox-org` in `bespex/Data/dav-providers/v1/`.

**Radicale** (3.9, 2026-12-18) läuft in den Tests von `bespex-dav` (Kit, `dav/tests/`) und `daylet-view` (`tests/dav.rs`, `tests/sync.rs`; je Test ein
eigener Server über `pipx run`): Erkennung über `/.well-known/caldav`, `MKCALENDAR` mit `VTODO` behält
den Pfad, `If-Match`/`If-None-Match: *` werden mit 412 abgelehnt, `sync-collection` meldet Änderungen
und Löschungen, ein unbekanntes Token wird abgelehnt (dann ganze Liste).

## 4. Reihenfolge

Wie in der Vision entschieden, zuerst Bedienung, dann Technik. Für die Technik:

1. **Spike Machbarkeit** (kurz, Wegwerf-Code): gegen mailbox.org (erledigt 2026-12-16) und einen
   lokalen Radicale die Punkte aus 3.5 prüfen. Am Handy mit DAVx⁵ die drei Punkte aus 3.2 (UID des Termins, UID des
   Kontakts, Adresse der Sammlung am Kalender; erledigt 2026-12-16). Ergebnis als Entscheidung festhalten.
2. **Kern ohne Netz:** Modell, Schatten, Sonne, Typen, Vorschläge in `daylet-core`, mit Tests
   und Beispieldaten aus dem Clickdummy. *Stand 2026-12-17:* Vorlauf, Vorkommen, Tagesansicht,
   Sonne, Typen und Vorschläge fertig, Suche ebenso.
3. **Desktop mit Mock:** Oberfläche nach dem Clickdummy in der Browser-Vorschau, Daten aus dem Kern.
   *Stand 2026-12-17:* erster Rahmen (Tray, Popover, Logo, Tag mit *Heute* und *Voraus*, Beispieldaten
   im Speicher, Vorschläge, Typen, Menü), siehe `desktop/CLAUDE.md`. Vorgezogen: die **Android-Oberfläche**
   über dieselben Beispieldaten (`crates/daylet-view`, `android/ffi`), um beide Oberflächen zu vergleichen
   und fein abzustimmen, bevor die Technik sie festlegt; siehe `android/CLAUDE.md`.
4. **CalDAV/CardDAV lesen:** Einrichtung, Kalender wählen, Termine und Geburtstage.
   *Stand 2026-12-18:* Lesen steht (`crates/daylet-view/src/dav.rs`): Kalender mit `VEVENT` über
   `calendar-query` im Zeitraum, Wiederholungen mit `calcard` in der Ortszeit, Geburtstage aus allen
   Adressbüchern; dasselbe Format wie am Handy (`source.rs`), daher dieselbe Auswahl und dieselben
   Doppel-Regeln. Ein Geburtstagskalender des Servers wird nicht eigens erkannt: seine Einträge fallen
   weg, wenn derselbe Name am selben Tag aus den Kontakten kommt. Das Konto richtet man am Desktop unter *Verbindungen* ein
   (`desktop/src-tauri/src/account.rs`): Anbieter (gewählt oder aus der Adresse erkannt), E-Mail-Adresse, Passwort
   (Schlüsselbund); nur bei einem anderen Anbieter Server und Benutzername.
   Die Anbieterliste `dav-providers/v1` aus `bespex/Data` ist angebunden (`bespex-dav` im Kit, samt
   mitgelieferter Kopie; beim Start einmal von `main` geholt und im Datenordner behalten): Die Domain der Adresse
   wählt den Anbieter, er gibt Server, Benutzernamen und den Hinweis zum Anwendungspasswort vor; einen eigenen
   CardDAV-Server merkt sich das Konto (`contacts`). Ohne Eintrag versucht Daylet die Domain selbst und `dav.` davor.
5. **Daylet-Sammlung schreiben und abgleichen**, offline mit Warteschlange. *Stand 2026-12-18:*
   lokaler Speicher `crates/daylet-store` (SQLite, je Eintrag das JSON des Daylet-Blocks) mit
   Warteschlange; Desktop und Handy behalten ihre Daten. Beim ersten Start legt Daylet die
   Beispiel-Vorbereitungen und -Typen dort ab, ohne sie zum Abgleich vorzumerken. Jeder Eintrag
   wird als `VTODO` geschrieben und gelesen (`Record::to_ics`, `from_ics`, mit `calcard`); die
   `UID` ist `daylet-<Art>-<Id>`, Namen ohne Daylet-Block gehören anderen Apps. Plan: `ROADMAP.md`.
   *Stand 2026-12-20:* Der Abgleich steht (`daylet-store/src/sync.rs` entscheidet ohne Netz,
   `daylet-view/src/sync.rs` spricht mit dem Server), geprüft mit zwei Geräten gegen Radicale
   (`daylet-view/tests/sync.rs`). Der Desktop nutzt ihn (`desktop/src-tauri/src/sync.rs`), das Handy seit 2026-12-25 auch
   (`Sync.kt`, `SyncPage.kt`). Beide teilen `Data::sync_account`, `daylet_view::problem` und den Code zum Koppeln
   (`daylet_view::pairing`).
6. **Android:** Kalender des Handys (Stufe „Allein“), danach Abgleich über CalDAV und Kopplung.
   *Stand 2026-12-18:* Stufe „Allein“ läuft (siehe `android/CLAUDE.md`), im Emulator geprüft, mit
   DAVx⁵ am Handy noch nicht. Ein verschobenes Vorkommen einer Serie gilt als eigenes Vorkommen an
   seinem neuen Tag; mehrtägige Termine stehen nur an ihrem ersten Tag.
7. **Benachrichtigungen** nach [benachrichtigungen.md](benachrichtigungen.md). *Stand 2026-12-18:* Erinnerungen
   an Termine am Handy (`daylet_core::notify`, `daylet_view::notify`, `Reminders.kt`).
8. **Typ-Katalog** in `bespex/Data`, Übergabe an Tasqlet, später das Widget.

## 5. Offene Fragen

Zurzeit keine. Was der Spike (Schritt 1) ergibt, kommt hierher oder als Entscheidung in den Text.
