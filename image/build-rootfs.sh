#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 || "$1" != /* || "$1" == / ]]; then
    echo "Usage: sudo bash $0 /absolute/path/to/new-rootfs" >&2
    exit 2
fi
if [[ $EUID -ne 0 || $(uname -m) != aarch64 ]]; then
    echo "An ARM64 Linux build host and root privileges are required." >&2
    exit 1
fi
command -v debootstrap >/dev/null || { echo "Install debootstrap first." >&2; exit 1; }
target=$1
if [[ -e "$target" || -L "$target" ]]; then
    echo "Target must not already exist." >&2
    exit 1
fi
base=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
packages=$(grep -Ev '^[[:space:]]*(#|$)' "$base/common/packages.txt" | paste -sd, -)
debootstrap --arch=arm64 --variant=minbase --include="$packages" \
    trixie "$target" https://deb.debian.org/debian
echo "Root filesystem ready; board integration and image assembly remain required."
