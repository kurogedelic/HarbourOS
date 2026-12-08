#!/usr/bin/env bash
# Debian image construction informed by Gh0st OS (REZOR, MIT).
# See THIRD_PARTY_NOTICES.md and LICENSES/Gh0st-OS-MIT.txt.
set -euo pipefail
base=/src
target=${1:?output tar}
repo=${2:?local package repository}
mkdir -p "$repo"
deb=$(bash "$base/image/import-shell.sh" /cache)
cp "$deb" "$repo/harbour-shell.deb"
(cd "$repo" && dpkg-scanpackages . /dev/null > Packages)
packages=$(grep -Ev '^[[:space:]]*(#|$)' "$base/image/common/packages.txt" | paste -sd, -)
vendor=$(jq -r '.board.packages[] | select(.use=="image") | .name' "$base/lock.json" | paste -sd, -)
mmdebstrap --mode=root --variant=minbase --architectures=arm64 \
    --aptopt='APT::Install-Recommends "false"' \
    --include="$packages,harbour-shell,harbour-cardputer-bsp,$vendor" \
    --customize-hook='bash /src/image/common/customize.sh "$1"' \
    trixie "$target" "deb https://deb.debian.org/debian trixie main" \
    "deb https://deb.debian.org/debian trixie-updates main" \
    "deb https://security.debian.org/debian-security trixie-security main" \
    "deb [trusted=yes] copy://$repo ./"
