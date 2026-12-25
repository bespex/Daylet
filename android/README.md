# Daylet Android

The Android companion of [Daylet](../README.md): reads the calendars and contacts of your phone (for
example synced via [DAVx⁵](https://www.davx5.com/)) and shows your day with what each coming event
still needs and the time left free.

Status: early preview (`0.1.0`, UI currently in German). Daily overview, creating/moving/editing
events, finding and offering free time slots, event reminders, evening check-in, and sync with
Daylet Desktop work.

## Install

Requires **Android 13 or newer**.

- **Automatic updates with [Obtainium](https://obtainium.imranr.dev/):** import
  [`obtainium-spexlets.json`](https://bespex.github.io/obtainium-spexlets.json) (tracks the
  `android-v*` GitHub releases of Daylet, Maillet and Tasqlet).
- **Direct APK:** download `daylet-<version>.apk` from the
  [releases](https://github.com/bespex/Daylet/releases) named *Daylet Android*, open it on your
  phone and allow your browser to install apps when Android asks.
- **F-Droid / IzzyOnDroid:** planned (a dedicated be spex F-Droid repository and IzzyOnDroid listing
  are in preparation).

> **Google Play Protect notice:** Because the APK is signed with our own release key and installed
> outside the Play Store, Google Play Protect may ask for confirmation on first install. You can
> verify the downloaded file with the `.sha256` checksum or `gh attestation verify` from the release.

## First-time setup & pairing with Desktop

1. Grant calendar and contacts permissions so Daylet can read your phone's calendars and birthdays
   (for CalDAV/CardDAV accounts, set up DAVx⁵ on your phone first).
2. To sync preparations and Daylet details with **Daylet Desktop** (version > 0.4.0, with a CalDAV
   account configured): open *Verbindungen → Handy verbinden* on the desktop and
   *Einstellungen → Verbindungen* on the phone, then scan the QR code.

## Build from source

Requires Java 21, Android SDK (API 36), NDK `28.2.13676358`, Rust (stable with targets
`aarch64-linux-android` and `x86_64-linux-android`) and `cargo-ndk`.

```sh
./gradlew testDebugUnitTest lintDebug assembleDebug
```

A release is built and published by `.github/workflows/android-release.yml` when a tag
`android-v<versionName>` is pushed (matching `versionName` in `app/build.gradle.kts` and accompanied
by `release-notes/android-<versionName>.md`). The signing key is stored in repository secrets and
never committed.

## License

MIT, see [`../LICENSE`](../LICENSE).
