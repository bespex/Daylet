# Daylet

Less on your mind, more sunshine in your day: Daylet reads your events and birthdays from your
calendar and address book (CalDAV/CardDAV) and shows what each coming event still needs. Open
preparations are the event's shadow; tick them off and it shrinks. The time left free is sunshine.

**Preview Alpha:** an early build for the Linux desktop and Android. Things will change, and some views are
still placeholders.

## Install

### Desktop (Linux)

Ubuntu 24.04+, Linux Mint 22+, Debian 13+ (`x86_64`).

- **APT repository (recommended):** set up the [be spex APT repository](https://bespex.run/apt/)
  once so updates arrive with `sudo apt upgrade`:
  ```sh
  sudo apt install daylet
  ```
- **`.deb` package:** download `daylet_*_amd64.deb` from the
  [latest release](https://github.com/bespex/Daylet/releases/latest) and run
  `sudo apt install ./daylet_*_amd64.deb`.
- **AppImage:** download `Daylet_*_amd64.AppImage` from the same release, make it executable
  (`chmod +x Daylet_*_amd64.AppImage`) and run it (checks for updates itself).

### Android

Requires **Android 13 or newer** (see [`android/README.md`](android/README.md)).

- **Obtainium (automatic updates):** import
  [`obtainium-spexlets.json`](https://bespex.github.io/obtainium-spexlets.json) in
  [Obtainium](https://obtainium.imranr.dev/) (tracks the `android-v*` releases).
- **Direct APK:** download `daylet-<version>.apk` from the
  [releases](https://github.com/bespex/Daylet/releases) named *Daylet Android*, open it on your
  phone and allow installation from your browser.
- **F-Droid / IzzyOnDroid:** planned.

> **Google Play Protect:** On first install outside the Play Store, Play Protect may ask for
> confirmation. You can verify the APK against its `.sha256` file or with
> `gh attestation verify <file> --owner bespex`.

### First-time setup & pairing Desktop ↔ Phone

1. Start **Daylet** from the application menu: it lives in the tray. Set up your CalDAV/CardDAV
   account under *Connections* in its menu; without one Daylet shows sample data.
2. On Android, grant calendar and contacts permissions (use e.g. [DAVx⁵](https://www.davx5.com/)
   for your CalDAV/CardDAV account).
3. To sync preparations and Daylet details between desktop and phone (requires Daylet Desktop
   newer than `0.4.0` with a CalDAV account): open *Verbindungen → Handy verbinden* on the desktop
   and *Einstellungen → Verbindungen* on the phone, then scan the QR code.

### AI assistants (MCP)

`daylet mcp` lets an AI assistant read your events, what they still need and your free time over MCP
(stdio); it cannot change anything. (`daylet mcp --spex` is for Spex, which enters what you confirm there.) Claude Code: `claude mcp add --scope user daylet -- daylet mcp`.

## Build

See [`desktop/CLAUDE.md`](desktop/CLAUDE.md) (desktop) and [`android/CLAUDE.md`](android/CLAUDE.md)
(Android). A tag `v<version>` matching the version in `Cargo.toml`, `desktop/package.json` and
`desktop/src-tauri/tauri.conf.json` builds the release and publishes it to the APT repository. A tag
`android-v<versionName>` publishes the Android app.
