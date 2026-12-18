# Daylet Android

Daylet auf dem Handy: Kotlin mit Jetpack Compose (`app/`), die Ansicht aus Rust über UniFFI (`ffi/`).
Konzept: `../app-beschreibung.md` (§7 Android), Plan: `../umsetzung.md`. Aufbau wie bei Tasqlet
(`../../Tasqlet/android`).

Stand (2026-12-18): Termine und Geburtstage kommen aus Kalendern und Kontakten des Handys (Stufe
„Allein“). `PhoneSource.kt` liest sie nur roh (`CalendarContract.Instances` 14 Tage zurück bis 120 voraus,
Kalender, Geburtstage aus `ContactsContract`) und gibt sie als JSON an den Kern (`Daylet.setPhone`); wählen,
Geburtstage je Jahr und Doppel ausblenden macht `../crates/daylet-view/src/phone.rs`. Gelesen wird beim
Start und jedes Mal, wenn die App wieder nach vorn kommt. Berechtigung: einmal beim ersten Start gefragt,
danach die Karte „Zugriff erlauben“ (führt in die Systemeinstellungen, wenn Android nicht mehr fragt).
Unter *Verbindungen* die Kalender, die zählen.

Oberfläche: Kopf wie bei Tasqlet (Logo 40 dp, Titel 26 sp leicht, darunter das Datum „Fr 18. Dez“) und Menü; Sonnenband mit Wochenleiste,
Balken (vergangene Zeit blasser, Markierung für jetzt) und einer Zeile darunter (Satz links, offene
Vorbereitungen kurz rechts); Griff unter dem Band (Tippen, Ziehen, auch „KW“) und zwei Finger öffnen
die Wochenliste (Kopf „KW 51“ / „14.–20. Dez“); seitlich wischen wechselt den Tag, auf der Leiste und in
der Wochenliste die Woche (gleitet zur Seite); Vorschlagskarte, *Heute*, *Voraus* mit ↑/↓, „+“
und „Als Typ merken“; Meldung mit Rückgängig; Menü mit Verbindungen, Einstellungen (Platzhalter) und
Typen & Katalog. Daylets eigene Daten liegen über `../crates/daylet-store` in `filesDir/data/daylet.db`
(`Daylet.open`); geht das nicht, läuft die App auf den Beispieldaten im Speicher und zeigt den Fehler.
Es fehlen: Abgleich über CalDAV, Detailblatt einer Vorbereitung, Suche, i18n.

Zum Prüfen ohne Handy: einen Emulator mit `ANDROID_AVD_HOME=../.scratch/avd` anlegen und Kalender, Termine
und Kontakte mit `adb shell content insert` einfügen (Kalender über die Sync-Adapter-URI mit
`account_type=LOCAL`).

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
