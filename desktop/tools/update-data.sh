#!/bin/sh
# Copies the data files Daylet ships (the offline copy) from the Data repository
# (github.com/bespex/Data, `main` branch) into crates/daylet-view/data/. Run before a release.
#
#   desktop/tools/update-data.sh                    from GitHub
#   desktop/tools/update-data.sh ~/projects/bespex/Data   from a local clone
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
base="https://raw.githubusercontent.com/bespex/Data/main"
local="${1:-}"
get() { # <path in Data> <target file>
  if [ -n "$local" ]; then cp "$local/$1" "$root/crates/daylet-view/data/$2"; else curl -fsSL "$base/$1" -o "$root/crates/daylet-view/data/$2"; fi
  echo "crates/daylet-view/data/$2"
}
get dav-providers/v1/providers.json dav-providers-v1.json
