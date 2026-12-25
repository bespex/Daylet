# Daylet Desktop

Daylet im Linux-Tray: Tauri 2 (Rust, `src-tauri/`), Domäne in `../crates/daylet-core/`, Frontend
Svelte 5 + TypeScript (`src/`). Konzept: `../app-beschreibung.md`, Plan: `../umsetzung.md` (Schritt 3).

Stand: erster Rahmen. Tray-Symbol (ksni) mit Punkt für offenen Schatten, Popover (eine Spalte) mit
Logo, Datum im Kopf (Klick öffnet den Monat, `MonthPicker.svelte`), Sonnenband mit der Woche wie am Handy
(`WeekStrip.svelte`, große ‹ ›, Mausrad blättert die Woche), *Heute* und *Voraus*, Wochenliste (Klick auf die KW, `W`),
drei Zoomstufen wie am Handy (`ZoomPills.svelte`, `1` `2` `3`, `+` `-`, Strg+Mausrad, Doppelklick auf einen Tag der Leiste): T Tageszeiten (`PhaseBand.svelte`, Liste `DayList` mit `phase`), W der Tag, M Monat (`MonthBand.svelte`, `MonthPreps.svelte`, Wochenliste);
Tasten ←/→ Tag (in T Tageszeit, in M Monat), Bild ↑/↓ Woche, `T` heute, `M` Monat; der Tag wie am Handy (`DayList.svelte`: Ende und Ort unter
dem Termin, Vorbereitungen darunter), Aktionen beim Überfahren und im Menü der rechten Maustaste (`ContextMenu.svelte`),
Chip am Termin mit Menü (`EventChip.svelte`, `daylet_core::chip`; ↑/↓ wählt den Termin, Leertaste öffnet; Kontakte dafür über `chip_people` beim Aufklappen, Mail über `write_mail`), Vorbereitung ergänzen, ansehen und ändern (`PrepSheet.svelte`) und als Typ merken, Menü mit drei Seiten; Termine im Blatt ansehen, verschieben, bearbeiten, anlegen und löschen (`EventSheet.svelte`,
`PlaceBar.svelte`, `TimeField.svelte`; Bedienung in `../benutzerfuehrung.md#desktop`), geschrieben über CalDAV
(`src-tauri/src/events.rs`, das Objekt ändert `daylet_view::ics`), Ortsvorschlag aus zwei Jahren Terminen und den
Adressen des Adressbuchs (`src-tauri/src/places.rs`, gelesen beim ersten Blatt, sechs Stunden behalten); Planer (`src/Planner.svelte`, eigenes Fenster `planner` aus `src-tauri/src/planner.rs`, dieselbe Seite mit `#planner/JJJJ-MM-TT`; Knopf im Kopf, `P`, `daylet --planner`): drei Monate als Sonnenbalken (`PlannerMonths`), Zeitachse 1/3/7 Tage (`TimeAxis`, Ziehen verschiebt) oder Wochen (`PlannerWeeks`), gewählter Tag, Filter „Wann passt es?“, Kärtchen beim Überfahren (`DayCard`). Blatt, Hinweis mit Rückgängig und die Aktionen am Tag teilen sich beide Fenster (`src/lib/desk.svelte.ts`, `DeskLayer.svelte`); jede Änderung meldet Rust mit `events-changed` an beide; Daten aus dem Kern (`../crates/daylet-view`,
dieselben wie in der Android-App; `src-tauri/src/view.rs` sind nur die Befehle). Termine und Geburtstage kommen von
einem CalDAV/CardDAV-Konto (`../crates/daylet-view/src/dav.rs`, gelesen beim Start und alle 15 Minuten,
danach Ereignis `events-changed`). Was gelesen wurde, liegt in `account-cache.json` im Datenordner
(`../crates/daylet-view/src/saved.rs`, Rechte nur für den Benutzer, kein Passwort, geht mit dem Konto): der nächste Start zeigt es sofort
(Fußzeile „Stand …, wird aktualisiert“) und fragt nur Kalender ab, die sich geändert haben. Eingerichtet wird es unter *Verbindungen* (`src-tauri/src/account.rs`,
`ConnectionsView.svelte`; Anbieter aus `bespex/Data` `dav-providers/v1` über `src-tauri/src/providers.rs`, die
mitgelieferte Kopie und das Laden stecken in `bespex-dav` im Kit): Passwort im Schlüsselbund (Dienst `run.bespex.daylet`), Adresse und Benutzer in
`account.json` neben der Datenbank. Für die anderen Apps trägt Daylet das Konto ohne Passwort in
`~/.config/bespex/accounts.json` ein (`publish`; nicht bei `DAYLET_DATA_DIR` oder `DAYLET_DAV_*`). Zum Entwickeln gehen auch `DAYLET_DAV_ADDRESS`, `DAYLET_DAV_USER`,
`DAYLET_DAV_PASSWORD` (dann fest vorgegeben). Ohne Konto Beispieldaten. Daylets eigene Daten (Vorbereitungen, Typen, Antworten am Chip) liegen in
`../crates/daylet-store`, Datei `~/.local/share/daylet/daylet.db` (anderer Ordner: `DAYLET_DATA_DIR`). Erinnerungen über die Meldungen des Systems (`src-tauri/src/reminders.rs`, aus, bis man sie einschaltet) und
*Einstellungen* (`SettingsView.svelte`: Erinnerungen, Start beim Anmelden über `src-tauri/src/autostart.rs`). Eine Instanz je Datenordner (`src-tauri/src/instance.rs` über `bespex-spexlet` aus dem Kit, Socket
`$XDG_RUNTIME_DIR/bespex/daylet.sock`, Format in `../../../kit/docs/interop.md`; die Sperre der Fassungen bis 0.9 in `$XDG_RUNTIME_DIR/daylet/` nimmt es mit, damit nach einem Update nie zwei auf denselben Daten laufen): ein zweiter Start zeigt das Popover der laufenden, `daylet --toggle` zeigt oder versteckt es
(für eine Taste des Desktops); unter X11 auch eine eigene Taste aus *Einstellungen* (`src-tauri/src/hotkey.rs`, nur auf
diesem Rechner gespeichert). Wie in Tasqlet öffnet Daylet als Popover oder als Seitenleiste (volle Höhe, Rand wählbar; *Einstellungen*, nur auf diesem Rechner) und lässt sich mit dem Pin im Kopf anheften (`src-tauri/src/popover.rs`). Daylets eigene Daten gleicht `src-tauri/src/sync.rs` mit den Listen „Daylet“ und „Daylet · Typen“ im Konto ab (angelegt beim ersten Mal): nach jedem Lesen des Kontos, beim Öffnen des Fensters, kurz nach einer Änderung, nach einem Fehler alle zwei Minuten; der Stand steht unter *Verbindungen*. Dort zeigt *Handy verbinden* (`PairPhone.svelte`, `pairing_code`) den Code mit dem Zugang; er enthält das Passwort und darf nie in ein Protokoll oder eine Datei. Suche (`SearchView.svelte`, Strg+F; `src-tauri/src/search.rs` liest beim Öffnen zwei Jahre zurück und eines voraus, nur im Speicher; gerechnet in `daylet_core::search`). Es fehlen: Theme, i18n.

Icon: `src-tauri/icons/icon.svg` (weißer Ring wie die Rahmen von Tasqlet und Maillet, darin die aufgehende Sonne über einer Linie); die PNGs daraus mit
`convert -background none -density 400 icon.svg -resize NxN -depth 8 PNG32:…`. Das Android-Icon in
`../android/app/src/main/res/` zeichnet dieselben Pfade.

Prüfen ohne die eigene Sitzung anzufassen: `Xvfb` und `dbus-run-session` mit eigenem `HOME`, `XDG_RUNTIME_DIR`,
`DAYLET_DATA_DIR` und `gnome-keyring-daemon --unlock`, dazu ein Radicale (`pipx run --spec radicale radicale`).
Bedienen lässt sich das Popover dort mit `xdotool` (Fenster `--onlyvisible --name '^Daylet$'`), Bilder mit
`import -window`. Der Debug-Build lädt die Oberfläche von `npm run dev`. Ohne Benachrichtigungsdienst auf dem
virtuellen Bildschirm hilft ein kleiner Dienst über Gio (Python), der `Notify` mitschreibt.

`@tauri-apps/api` bleibt auf derselben Nebenversion wie die Tauri-Crates, sonst bricht `tauri build` ab.

**KI-Assistenten** lesen Termine, Vorbereitungen und freie Zeit über `daylet mcp` (stdio, Server aus `bespex-spexlet`,
`src-tauri/src/ai.rs`): Fragen und Zeilen in `../crates/daylet-view/src/assist.rs`, jeder Aufruf geht über den
Socket an das laufende Daylet (es wird sonst gestartet). Noch nicht gelesene Tage lädt es nach und antwortet dann.
Die Geschwister fragen dieselben Werkzeuge direkt am Socket (`tools`, `call`). Dort, und mit `--spex` für ältere Fassungen von Spex, kommt dazu, was der Mensch in Spex bestätigt hat (`../crates/daylet-view/src/order.rs`): Termin eintragen,
verschieben, löschen (immer nur der eine Tag einer Serie), Vorbereitung ergänzen. Geschrieben wird mit denselben Befehlen wie vom Blatt.
Die Brille (`src-tauri/src/spex.rs`, `src/lib/ui/SpexButton.svelte`) öffnet Spex mit dem Tag oder Termin; sie ist nur da, wenn
dort eine KI eingerichtet ist.

## Regeln

- Domänenlogik nur in `daylet-core`, mit Tests. Die Oberfläche bekommt Daten nur über
  `src/lib/backend.ts`; jede Funktion dort hat einen Mock (`src/lib/mock.ts`) für die
  Browser-Vorschau.
- Der Kern sagt, *was* etwas ist (Art des Satzes, Hinweis); den Wortlaut bildet `src/lib/words.ts`.
- Farben und Stil nur über die Rollen `--sx-*` aus `@bespex/themes` (kit); eigene Variablen nur
  `--dl-shadow` (kühles Grau des Schattens), `--dl-busy` (Termine im Sonnenbalken) und das Licht
  der Sonne (`--dl-noon`, `--dl-glow`, `--dl-band`, `--dl-veil`).
- Theme ist „Automatisch“ aus dem Kit: **Sonne** (hell) und **Venus** (dunkel). Die dunklen Werte der
  `--dl-*` stehen in `src/app.css` unter `prefers-color-scheme: dark`. Nach einem Update von
  `@bespex/themes` schreibt `node tools/themes.mjs` die Handy-Farben (`../android/.../Palette.gen.kt`)
  neu und prüft die Regeln des Sonnenbalkens. Dort stehen auch die Farben der Tageszeiten; daraus entstehen
  `src/phases.gen.css` und `Phases.gen.kt`.
- Vorlagen aus `../../Tasqlet/desktop` (Tray, Popover, Logo) übernehmen statt neu erfinden.
- Code, Kommentare, Commits: Englisch. Konzept und Gespräch: Deutsch.
- Commits ohne KI-Hinweise (kein `Co-Authored-By`, kein „Generated with“).

## Bauen und prüfen

```sh
npm run dev          # Browser-Vorschau mit Mock: http://localhost:1440 (#search, #week, #types … öffnen die Ansicht, #planner/2026-12-16 den Planer)
./run.sh --show      # Desktop-App mit Hot Reload, Popover gleich offen (auch ../run.sh im Hauptordner)
npm run check        # svelte-check + prettier --check
npm test             # vitest
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```
