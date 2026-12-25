# Daylet

Less on your mind, more sunshine in your day: Daylet reads your events and birthdays from your
calendar and address book (CalDAV/CardDAV) and shows what each coming event still needs. Open
preparations are the event's shadow; tick them off and it shrinks. The time left free is sunshine.

**Preview Alpha:** an early build for the Linux desktop and Android. Things will change, and some views are
still placeholders.

## Install

Ubuntu 24.04+, Linux Mint 22+, Debian 13+. From the [be spex APT repository](https://bespex.run/apt/)
(set it up once, updates then come with `apt upgrade`):

```sh
sudo apt install daylet
```

Or take the `.deb` or the AppImage from the [releases](https://github.com/bespex/Daylet/releases).
Start **Daylet** from the application menu: it lives in the tray. Set up your CalDAV account under
*Connections* in its menu; without one Daylet shows sample data.

### Android

Android 13+. Take the `.apk` from the [releases](https://github.com/bespex/Daylet/releases) named *Daylet Android*. It reads the
calendars and contacts of the phone (for a CalDAV account for example through DAVx⁵) and syncs what Daylet adds
with the desktop.

### AI assistants (MCP)

`daylet mcp` lets an AI assistant read your events, what they still need and your free time over MCP
(stdio); it cannot change anything. (`daylet mcp --spex` is for Spex, which enters what you confirm there.) Claude Code: `claude mcp add --scope user daylet -- daylet mcp`.

## Build

See [`desktop/CLAUDE.md`](desktop/CLAUDE.md) (desktop) and [`android/CLAUDE.md`](android/CLAUDE.md)
(Android). A tag `v<version>` matching the version in `Cargo.toml`, `desktop/package.json` and
`desktop/src-tauri/tauri.conf.json` builds the release and publishes it to the APT repository. A tag
`android-v<versionName>` publishes the Android app.
