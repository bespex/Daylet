# Daylet Android

Daylet auf dem Handy: Kotlin mit Jetpack Compose (`app/`), die Ansicht aus Rust über UniFFI (`ffi/`).
Konzept: `../app-beschreibung.md` (§7 Android), Plan: `../umsetzung.md`. Aufbau wie bei Tasqlet
(`../../Tasqlet/android`).

Stand (2026-12-17): erste Oberfläche über die Beispieldaten, vorgezogen, um Desktop und Handy zu
vergleichen. Kopf mit Logo (Lupe / Zurück-Winkel), Seitentitel und Menü; Sonnenband mit Wochenleiste,
Balken und Satz; Griff unter dem Band (Tippen, Ziehen, auch „KW“) und zwei Finger öffnen das
Wochen-Sonnenbild; seitlich wischen wechselt den Tag; Vorschlagskarte, *Heute*, *Voraus* mit ↑/↓, „+“
und „Als Typ merken“; Meldung mit Rückgängig; Menü mit Verbindungen und Einstellungen (Platzhalter) und
Typen & Katalog. Daylets eigene Daten liegen über `../crates/daylet-store` in `filesDir/data/daylet.db`
(`Daylet.open`); geht das nicht, läuft die App auf den Beispieldaten im Speicher und zeigt den Fehler.
Es fehlen: Kalender des Handys, Detailblatt einer Vorbereitung, Suche, i18n.

## Regeln

- Keine Fachlogik in Kotlin. Die Ansicht kommt als JSON aus `../crates/daylet-view`, dasselbe, das der
  Desktop bekommt; `Model.kt` liest es in Klassen, die `../desktop/src/lib/types.ts` entsprechen. Ändert
  sich die Form, beide Seiten anpassen (Test `the_json_keeps_its_shape` in `daylet-view`).
- Den Wortlaut bildet `Words.kt`, der Zwilling von `../desktop/src/lib/words.ts`.
- Farben nur über die Palette in `Theme.kt` (die Rollen des Kits); Akzent ist Daylets Sonnengold.
- Code, Kommentare, Commits: Englisch. Konzept und Gespräch: Deutsch. Commits ohne KI-Hinweise.

## Bauen und prüfen

Braucht Android SDK mit NDK 28 (`local.properties` mit `sdk.dir`, nicht im Repository), Java 21,
`cargo-ndk` und die Rust-Ziele `aarch64-linux-android`, `x86_64-linux-android`. Gradle baut `ffi/` mit
und erzeugt die Kotlin-Anbindung.

```sh
(cd ffi && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test)
./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```
