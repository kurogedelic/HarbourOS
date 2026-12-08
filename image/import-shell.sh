#!/usr/bin/env bash
set -euo pipefail
base=$(cd "$(dirname "$0")/.." && pwd)
lock="$base/lock.json"
dest=${1:?Usage: import-shell.sh cache-directory}
mkdir -p "$dest"
url=$(jq -er '.harbour_shell.url' "$lock")
sha=$(jq -er '.harbour_shell.sha256' "$lock")
[[ "$sha" =~ ^[0-9a-f]{64}$ ]]
file="$dest/harbour-shell-$sha.deb"
if ! printf '%s  %s\n' "$sha" "$file" | sha256sum -c --status; then
    tmp=$(mktemp "$dest/.shell.XXXXXX")
    trap 'rm -f "$tmp"' EXIT
    curl --fail --location --retry 3 --output "$tmp" "$url"
    printf '%s  %s\n' "$sha" "$tmp" | sha256sum -c >&2
    mv "$tmp" "$file"
fi
[[ $(dpkg-deb -f "$file" Package) == harbour-shell ]]
[[ $(dpkg-deb -f "$file" Architecture) == arm64 ]]
printf '%s\n' "$file"
