# Daylet Android

Daylet auf dem Handy: Kotlin mit Jetpack Compose (`app/`), die Ansicht aus Rust über UniFFI (`ffi/`).
Konzept: `../app-beschreibung.md` (§7 Android), Plan: `../umsetzung.md`. Aufbau wie bei Tasqlet
(`../../Tasqlet/android`).

Stand (2026-12-18): Termine und Geburtstage kommen aus Kalendern und Kontakten des Handys (Stufe
„Allein“). `PhoneSource.kt` liest sie nur roh (`CalendarContract.Instances` 14 Tage zurück bis 120 voraus, weiter, sobald man dorthin blättert,
Kalender, Geburtstage aus `ContactsContract`) und gibt sie als JSON an den Kern (`Daylet.setPhone`); wählen,
Geburtstage je Jahr und Doppel ausblenden macht `../crates/daylet-view/src/phone.rs`. Gelesen wird beim
Start und jedes Mal, wenn die App wieder nach vorn kommt. Berechtigung: einmal beim ersten Start gefragt,
danach die Karte „Zugriff erlauben“ (führt in die Systemeinstellungen, wenn Android nicht mehr fragt).
Unter *Verbindungen* die Kalender, die zählen.

Oberfläche: Kopf wie bei Tasqlet, in T, W und M derselbe (Logo 40 dp; auf der Grundlinie des Namens, in dessen Schrift Noto Sans und Größe, das Datum „**Freitag** 18. Dez“, wenn es nicht passt „**Fr** 18. Dez“); Sonnenband mit Wochenleiste,
Balken (vergangene Zeit blasser, Markierung für jetzt) und einer Zeile darunter (Satz links, offene
Vorbereitungen kurz rechts, wenn es welche gibt); Tipp auf das Datum öffnet den Monat; Griff unter dem Band (Tippen, Ziehen, auch „KW“) und zwei Finger öffnen
die Wochenliste (Kopf „**KW 51** 14.–20. Dez“, schmal nur die Spanne); seitlich wischen wechselt den Tag, auf dem ganzen Band und in
der Wochenliste die Woche (gleitet zur Seite); die Termine mit ihren Vorbereitungen und ihrem Chip (`ChipSheet.kt`, Regeln in `../app-beschreibung.md` §3; welcher Termin einen trägt und was dahinter steht, sagt `daylet_core::chip`; Kontakte liest `readPeople` beim Öffnen, wer passt, sagt `daylet_core::contact`), *Voraus* mit ↑/↓
und „Als Typ merken“; Plus für einen neuen Termin; Meldung mit Rückgängig. Leiste unten
(`BottomBar.kt`, wie Tasqlet und Maillet): Plus in der Mitte, rechts *Typen* und *Einstellungen* (Übersicht mit den Seiten
Verbindungen, Benachrichtigungen, Darstellung), links *Tag* (immer heute) und *Frei* (`Free.kt`, „Wann passt es?“: Liste freier Zeiten nach Tageszeit, Dauer und Zeitraum, rechnet
`daylet_core::openings`; ein Tipp öffnet das Blatt für einen neuen Termin. Gelesen wird vorher bis zum letzten gezeigten Tag, `DayletApp.readAsFarAs`; *Andere fragen* in `Rounds.kt`: Zeiten anbieten, als Text teilen, Antworten, *Nehmen*, gerechnet in `daylet_core::round`, gespeichert über `daylet_view::rounds` nur auf dem Gerät). Namen aus den Kontakten beim Tippen: `WithNames` in `EventSheet.kt`, ausgesucht in `daylet_core::people`. Daylets eigene Daten liegen über `../crates/daylet-store` in `filesDir/data/daylet.db`
(`Daylet.open`); geht das nicht, läuft die App auf den Beispieldaten im Speicher und zeigt den Fehler.

Breite Fenster (Handy quer, Tablet ab 600 dp, Regeln in `../../../kit/docs/bedienkonzept/BREITE-FENSTER.md`): statt der
Leiste unten eine Leiste links (`SideRail` in `BottomBar.kt`, Einstellungen ganz unten), Unterseiten (Suche, Seiten der
Einstellungen) mit schmaler Leiste aus Zurück-Logo und Titel; der Kopf ohne Logo. Der Tag zeigt ab 680 dp Sonnenband
(links) und Terminliste (rechts) nebeneinander, die Wochenliste bleibt einspaltig in voller Breite. Seiten mit Formular-
breite, Blätter höchstens 560 dp breit. `run/bespex/daylet/kit/` ist eine Kopie aus `../../../kit/android/`: nicht hier
ändern, sondern im Kit, dann `../../../kit/android/sync.sh app/src/main/java run.bespex.daylet.kit` (`--check` prüft).

Erinnerungen (`../benachrichtigungen.md`): Was wann gemeldet wird, rechnet der Kern (`daylet_core::notify`);
`Reminders.kt` stellt nur den Wecker für die nächste Meldung, zeigt sie und lässt sich vom Kalender
(`CalendarWatch`), Neustart, Uhr und Zeitzone wecken, auch bei beendeter App. Der Kern besteht einmal je
Prozess (`DayletApp`). Antippen öffnet den Tag und hebt den Termin hervor. Einstellungen → Benachrichtigungen.
Zum Prüfen: Termin mit `adb shell content insert` anlegen, `adb shell am kill run.bespex.daylet`, warten;
Tiefschlaf mit `adb shell dumpsys deviceidle force-idle`.

Termine (`../benutzerfuehrung.md`, Regeln in `../termine-bearbeiten.md`): Antippen öffnet `EventSheet.kt`, ein Blatt mit
Schritten (`Step`: ansehen, verschieben, bearbeiten, neu, Tag wählen, Fragen); Woche, Monat und der Sonnenbalken zum
Schieben stehen in `Days.kt`. Was aus einer neuen Zeit folgt, freier Platz und Überschneidungen rechnet der Kern
(`daylet_core::edit` über `changeDraft`, `room`, `newEvent`); `EventStore.kt` schreibt in den Kalender des Handys. Gelöscht wird
dort erst, wenn der Hinweis mit *Rückgängig* weg ist oder man die App verlässt (`Model.settle`). Testserien brauchen
`_sync_id` (über die Sync-Adapter-URI), sonst lassen sie sich nur als Ganzes ändern.

Blatt einer Vorbereitung und die Frage nach verschobenen Terminen: `PrepSheet.kt`.

Abgleich mit dem Desktop (`Sync.kt`, `SyncPage.kt`, `../umsetzung.md` §3.2): Zugang per Code (`QrScanner.kt`, CameraX und
ZXing) oder eingetippt, Passwort im `SecretStore.kt` (Keystore), nie im Protokoll. Abgeglichen wird beim Öffnen, zwei Sekunden
nach einer Änderung (`ChangeListener`) und durch `SyncJob` (JobScheduler). Zum Prüfen im Emulator: Radicale auf dem Rechner,
`adb reverse tcp:PORT tcp:PORT`, Adresse `http://127.0.0.1:PORT/`; `adb shell cmd jobscheduler run -f run.bespex.daylet 3`
löst den wartenden Abgleich aus.

Suche (`SearchPage` in `Pages.kt`): rechnet `daylet_core::search`; beim Öffnen liest `Model.readForSearch` die Termine von
`core.searchRange()` (zwei Jahre zurück, eines voraus) und gibt sie mit `setWide` an den Kern.

Es fehlt: i18n.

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

## Release

- `versionName` und `versionCode` in `app/build.gradle.kts` hochzählen, `../release-notes/android-<versionName>.md` schreiben,
  dann den Tag `android-v<versionName>` pushen: `../.github/workflows/android-release.yml` prüft, baut die signierte APK und
  veröffentlicht sie (nie als „latest“, das ist der Desktop). Von Hand gestartet baut der Ablauf nur.
- Der Schlüssel liegt lokal in `~/.config/daylet-dev/` (`release.jks`, `release.env`), bei GitHub als Secrets
  `DAYLET_KEYSTORE_B64`, `DAYLET_KEYSTORE_PASSWORD`, `DAYLET_KEY_ALIAS`, `DAYLET_KEY_PASSWORD`. Nie ausgeben, nie ins
  Repository. Ohne ihn gibt es keine Updates mehr. Lokal: `set -a; . ~/.config/daylet-dev/release.env; set +a; ./gradlew assembleRelease`.
- Debug-Versionen tragen den Commit im Namen (`0.1.0-a1b2c3d`, mit `+` bei nicht committeten Änderungen), zu sehen unter
  *Einstellungen* und in den App-Infos; Releases nicht.
- Release und Debug haben verschiedene Signaturen: Beim Wechsel erst deinstallieren (löscht, was nicht abgeglichen ist).

## Bauen und prüfen

Braucht Android SDK mit NDK 28 (`local.properties` mit `sdk.dir`, nicht im Repository), Java 21,
`cargo-ndk` und die Rust-Ziele `aarch64-linux-android`, `x86_64-linux-android`. Gradle baut `ffi/` mit
und erzeugt die Kotlin-Anbindung.

```sh
(cd ffi && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test)
./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```
