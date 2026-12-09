#!/usr/bin/env bash
set -euo pipefail
root=${1:?root}
base=/src/image/common
kver=$(jq -er .board.kernel /src/lock.json)
install -D -m644 "$base/harbour-shell.conf" "$root/etc/systemd/user/harbour-shell.service.d/10-harbouros.conf"
install -D -m644 "$base/system.preset" "$root/etc/systemd/system-preset/00-harbouros.preset"
# Local appliance account, locked password; no remote login enabled.
chroot "$root" useradd -m -u 1000 -s /bin/bash harbour
for group in video render input audio; do
    chroot "$root" getent group "$group" >/dev/null || chroot "$root" groupadd --system "$group"
    chroot "$root" usermod -aG "$group" harbour
done
install -d "$root/var/lib/systemd/linger" "$root/home/harbour/.config/systemd/user/default.target.wants"
touch "$root/var/lib/systemd/linger/harbour"
ln -s /usr/lib/systemd/user/harbour-shell.service "$root/home/harbour/.config/systemd/user/default.target.wants/harbour-shell.service"
chroot "$root" chown -R harbour:harbour /home/harbour/.config
chroot "$root" /usr/bin/systemctl --root=/ preset-all
chroot "$root" /usr/bin/systemctl --root=/ disable NetworkManager-wait-online.service
chroot "$root" /usr/bin/systemctl --root=/ enable harbour-panel.service
# Select external IMU modules over matching in-tree drivers.
mkdir -p "$root/etc/depmod.d"
printf 'search extra updates built-in\n' > "$root/etc/depmod.d/harbour.conf"
depmod -b "$root" "$kver"
# Regenerate initramfs after staging the external modules.
chroot "$root" update-initramfs -u -k "$kver"
mkdir -p "$root/boot/firmware/overlays"
cp "$root/usr/lib/harbouros/overlays/"*.dtbo "$root/boot/firmware/overlays/"
printf 'PARTUUID=68617262-01 /boot/firmware vfat defaults,noatime 0 2\nPARTUUID=68617262-02 / ext4 defaults,noatime 0 1\n' > "$root/etc/fstab"
rm -f "$root/etc/apt/sources.list.d/"*mmdebstrap* 
printf 'deb https://deb.debian.org/debian trixie main\ndeb https://deb.debian.org/debian trixie-updates main\ndeb https://security.debian.org/debian-security trixie-security main\n' > "$root/etc/apt/sources.list"
: > "$root/etc/machine-id"
