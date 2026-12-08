#!/usr/bin/env bash
# Image assembly approach informed by Gh0st OS (REZOR, MIT).
# https://github.com/therezor/CardPuterZeroOS/blob/d8f06ccfc1223f70be5a7fae4afc84fcd21551c3/os/image/build-image.sh
# See THIRD_PARTY_NOTICES.md and LICENSES/Gh0st-OS-MIT.txt.
set -euo pipefail
[[ $(uname -m) == aarch64 ]]
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/repo" "$work/root" "$work/boot"
bash /src/image/boards/cardputer-zero/build-bsp.sh "$work" "$work/repo"
bash /src/image/build-rootfs.sh "$work/rootfs.tar" "$work/repo"
tar --numeric-owner -xf "$work/rootfs.tar" -C "$work/root"
boot="$work/root/boot/firmware"
# Raspberry Pi package hooks normally populate this directory.
for file in bootcode.bin start.elf fixup.dat kernel8.img bcm2710-rpi-cm0.dtb; do
    [[ -s "$boot/$file" ]] || { echo "Missing boot artifact: $file" >&2; exit 1; }
done
[[ -s "$boot/initramfs8" ]] || { echo 'Missing initramfs8' >&2; exit 1; }
cp -a "$boot/." "$work/boot/"
find "$boot" -mindepth 1 -delete
cp /src/image/boards/cardputer-zero/config.txt "$work/boot/config.txt"
printf 'console=serial0,115200 root=PARTUUID=68617262-02 rootfstype=ext4 rootwait rw\n' > "$work/boot/cmdline.txt"
mkfs.vfat -F32 -n BOOT -C "$work/boot.fat" 262144
mcopy -s -i "$work/boot.fat" "$work/boot/"* ::/
truncate -s 3G "$work/root.ext4"
mke2fs -q -F -t ext4 -L rootfs -d "$work/root" "$work/root.ext4"
img="$work/HarbourOS-cardputer-zero.img"
truncate -s $(( (4+256+3072)*1024*1024 )) "$img"
sfdisk "$img" <<EOF
label: dos
label-id: 0x68617262
start=8192,size=524288,type=c,bootable
start=532480,size=6291456,type=83
EOF
dd if="$work/boot.fat" of="$img" bs=512 seek=8192 conv=notrunc,sparse status=none
dd if="$work/root.ext4" of="$img" bs=512 seek=532480 conv=notrunc,sparse status=none
sfdisk --verify "$img"
fsck.vfat -n "$work/boot.fat"
e2fsck -fn "$work/root.ext4"
xz -T0 -6 "$img"
install -m644 "$img.xz" /out/HarbourOS-cardputer-zero.img.xz
(cd /out && sha256sum HarbourOS-cardputer-zero.img.xz > HarbourOS-cardputer-zero.img.xz.sha256)
