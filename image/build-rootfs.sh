#!/usr/bin/env bash
set -euo pipefail
base=$(cd "$(dirname "$0")/.." && pwd)
target=${1:?Usage: build-rootfs.sh /absolute/path/rootfs.tar}
[[ "$target" == /* && "$target" == *.tar && ! -e "$target" ]]
[[ $EUID == 0 && $(uname -m) == aarch64 ]]
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
deb=$(bash "$base/image/import-shell.sh" "${HARBOUR_CACHE:-/cache}")
cp "$deb" "$work/harbour-shell.deb"
(cd "$work" && dpkg-scanpackages . /dev/null > Packages)
packages=$(grep -Ev '^[[:space:]]*(#|$)' "$base/image/common/packages.txt" | paste -sd, -)
suite=$(jq -er '.debian.suite' "$base/lock.json")
mirror=$(jq -er '.debian.mirror' "$base/lock.json")
mmdebstrap --mode=root --variant=minbase --architectures=arm64 \
    --aptopt='APT::Install-Recommends "false"' \
    --include="$packages,harbour-shell" \
    --customize-hook="bash $base/image/common/customize.sh \$1" \
    "$suite" "$work/rootfs.tar" \
    "deb $mirror $suite main" "deb [trusted=yes] copy://$work ./"
mv "$work/rootfs.tar" "$target"
echo "Root filesystem built; BSP and SD image assembly are still required."
