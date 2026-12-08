#!/usr/bin/env bash
set -euo pipefail
root=${1:?root filesystem required}
base=$(cd "$(dirname "$0")" && pwd)
install -D -m644 "$base/harbour-shell.conf" "$root/etc/systemd/user/harbour-shell.service.d/10-harbouros.conf"
install -D -m644 "$base/system.preset" "$root/etc/systemd/system-preset/00-harbouros.preset"
# Do not enable the shell before first-boot user creation and device permissions exist.
systemctl --root="$root" preset-all
systemctl --root="$root" disable NetworkManager-wait-online.service
# Remove the build-only local repository, retain Debian sources.
if [[ -f "$root/etc/apt/sources.list" ]]; then
    sed -i '\|copy://|d' "$root/etc/apt/sources.list"
fi
: > "$root/etc/machine-id"
