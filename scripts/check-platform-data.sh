#!/usr/bin/env bash
# each database file under crates/*/data (platforms-database.json for the scanner, engines-database.json for engine detection) is a copy of droidtop-platforms' platforms-database.json at the commit crates/scan/data/UPSTREAM names, so every program
# reading it says the same about a folder (droidtop SPEC 7e2b). This fails when the copy is not that commit's
# file, so a hand edit, or a copy refreshed without moving the pin, cannot pass. To refresh: copy the file
# from the new commit and write its hash in UPSTREAM. (From droidtop-agent's scripts/check-platform-data.sh.)
set -euo pipefail
cd "$(dirname "$0")/.."
# crate dir : database file in droidtop-platforms
for pair in "scan:platforms-database.json" "detect:engines-database.json"; do
    crate="${pair%%:*}"
    file="${pair#*:}"
    sha="$(tr -d '[:space:]' < "crates/$crate/data/UPSTREAM")"
    [[ "$sha" =~ ^[0-9a-f]{40}$ ]] || { echo "crates/$crate/data/UPSTREAM must hold a full commit hash" >&2; exit 1; }
    upstream="$(mktemp)"
    curl -fsS --retry 3 -o "$upstream" "https://raw.githubusercontent.com/mytop-project/droidtop-platforms/$sha/$file"
    if cmp -s "$upstream" "crates/$crate/data/$file"; then
        echo "$file is droidtop-platforms' at $sha"
    else
        echo "crates/$crate/data/$file is not droidtop-platforms' $file at $sha" >&2
        exit 1
    fi
done
