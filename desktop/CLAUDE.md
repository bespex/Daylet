# Daylet Desktop

Daylet im Linux-Tray: Tauri 2 (Rust, `src-tauri/`), Domäne in `../crates/daylet-core/`, Frontend
Svelte 5 + TypeScript (`src/`). Konzept: `../app-beschreibung.md`, Plan: `../umsetzung.md` (Schritt 3).

Stand: erster Rahmen. Tray-Symbol (ksni) mit Punkt für offenen Schatten, Popover (eine Spalte) mit
Logo, Tagesauswahl, Sonnenband, *Heute* und *Voraus*, Wochenliste (Klick auf die KW),
Vorschlagskarte, Vorbereitung ergänzen und als Typ merken, Menü mit drei Seiten (Verbindungen und
Einstellungen noch Platzhalter, Typen & Katalog bedienbar); Daten aus dem Kern (`../crates/daylet-view`,
dieselben wie in der Android-App; `src-tauri/src/view.rs` sind nur die Befehle). Termine und Geburtstage kommen von
einem CalDAV/CardDAV-Konto (`../crates/daylet-view/src/dav.rs`, gelesen beim Start und alle 15 Minuten,
danach Ereignis `events-changed`); bis die App das Konto selbst einrichtet (Schlüsselbund), aus
`DAYLET_DAV_ADDRESS`, `DAYLET_DAV_USER`, `DAYLET_DAV_PASSWORD`, ohne sie die Beispieldaten. Daylets eigene Daten (Vorbereitungen, Typen, ignorierte Vorschläge) liegen in
`../crates/daylet-store`, Datei `~/.local/share/daylet/daylet.db` (anderer Ordner: `DAYLET_DATA_DIR`). Es fehlen: Einrichtung des Kontos, Wahl der Kalender, Einzelinstanz und `--toggle`, Theme, Suche,
i18n.

Icon: `src-tauri/icons/icon.svg` (aufgehende Sonne über einer Linie); die PNGs daraus mit
`convert -background none -density 400 icon.svg -resize NxN -depth 8 PNG32:…`. Das Android-Icon in
`../android/app/src/main/res/` zeichnet dieselben Pfade.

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
  neu und prüft die Regeln des Sonnenbalkens.
- Vorlagen aus `../../Tasqlet/desktop` (Tray, Popover, Logo) übernehmen statt neu erfinden.
- Code, Kommentare, Commits: Englisch. Konzept und Gespräch: Deutsch.
- Commits ohne KI-Hinweise (kein `Co-Authored-By`, kein „Generated with“).

## Bauen und prüfen

```sh
npm run dev          # Browser-Vorschau mit Mock: http://localhost:1440 (#search, #week, #types … öffnen die Ansicht)
./run.sh --show      # Desktop-App mit Hot Reload, Popover gleich offen
npm run check        # svelte-check + prettier --check
npm test             # vitest
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```
