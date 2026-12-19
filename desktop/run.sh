#!/usr/bin/env bash
# Start Daylet as it is in the working tree.
#
#   ./run.sh [ARGS...]            with hot reload: frontend changes appear immediately,
#                                 Rust changes rebuild and restart the app
#   ./run.sh --release [ARGS...]  optimized build without packaging, then start it
#
# ARGS go to daylet; --show opens the popover at once. DAYLET_DATA_DIR starts a separate instance.

set -euo pipefail

repo="$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")"

release=false
case "${1:-}" in
  -h | --help)
    sed -n '2,8s/^# \{0,1\}//p' "$0"
    exit 0
    ;;
  --release)
    release=true
    shift
    ;;
esac

cd "$repo"

for tool in npm cargo; do
  command -v "$tool" >/dev/null || { echo "run.sh: $tool not found" >&2; exit 1; }
done

# One Daylet per data folder: a second start would only show the popover of the running one
if [[ -z "${DAYLET_DATA_DIR:-}" ]] && pids="$(pgrep -x daylet)" && [[ -n "$pids" ]]; then
  echo "run.sh: Daylet is already running (PID ${pids//$'\n'/, }); this start would only show its popover." >&2
  echo "        Quit it first, or start a separate instance:" >&2
  echo "        DAYLET_DATA_DIR=\"$(readlink -f "$repo/..")/.scratch/data\" ./run.sh" >&2
  exit 1
fi

# Install or refresh dependencies only when package-lock.json is newer than the last install
if [[ ! -d node_modules || package-lock.json -nt node_modules/.package-lock.json ]]; then
  npm install --no-audit --no-fund
fi

if $release; then
  npm run --silent tauri -- build --no-bundle
  target="$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')"
  exec "${target:-$repo/../target}/release/daylet" "$@"
fi

# The dev server needs its fixed port; a second instance would fail with an unclear error
if (exec 3<>/dev/tcp/127.0.0.1/1440) 2>/dev/null; then
  echo "run.sh: port 1440 is in use - is another ./run.sh still running?" >&2
  exit 1
fi

# First `--` ends the tauri options, second `--` ends the cargo options; the rest goes to daylet
exec npx tauri dev -- -- "$@"
