#!/usr/bin/env bash
# BSP staging approach informed by Gh0st OS (REZOR, MIT).
# https://github.com/therezor/CardPuterZeroOS/blob/d8f06ccfc1223f70be5a7fae4afc84fcd21551c3/os/packages/gh0st-panel-modules/stage.sh
# See THIRD_PARTY_NOTICES.md and LICENSES/Gh0st-OS-MIT.txt.
set -euo pipefail
work=${1:?work directory}
repo=${2:?package repository}
lock=/src/lock.json
kver=$(jq -er .board.kernel "$lock")
mkdir -p "$work/downloads" "$repo"
while IFS=$'\t' read -r name url sha use; do
    file="$work/downloads/$name.deb"
    cached="/cache/$sha.deb"
    if ! printf '%s  %s\n' "$sha" "$cached" | sha256sum -c --status; then
        curl -fsSL --retry 3 "$url" -o "$file"
        printf '%s  %s\n' "$sha" "$file" | sha256sum -c
        cp "$file" "$cached"
    fi
    cp "$cached" "$file"
    if [[ "$use" == image ]]; then cp "$file" "$repo/"; fi
done < <(jq -r '.board.packages[] | [.name,.url,.sha256,.use] | @tsv' "$lock")
# Install headers in the disposable builder, never on the target.
apt-get update
apt-get install -y --no-install-recommends "$work"/downloads/linux-headers-*.deb "$work"/downloads/linux-kbuild-*.deb "$work"/downloads/linux-base-*.deb
src="$work/m5"
git init -q "$src"
git -C "$src" fetch -q --depth 1 "$(jq -er .board.m5.url "$lock")" "$(jq -er .board.m5.commit "$lock")"
git -C "$src" checkout -q --detach FETCH_HEAD
[[ $(git -C "$src" rev-parse HEAD) == "$(jq -er .board.m5.commit "$lock")" ]]
m="$src/modules"
stage="$work/bsp"
extra="$stage/usr/lib/modules/$kver/extra"
mkdir -p "$extra" "$stage/DEBIAN" "$stage/usr/lib/harbouros/overlays"
for d in CardputerZero st7789v-1.0 tca8418-1.0 m5ioe1-1.0 bq27220-1.0 es8389-1.0 imu-1.0; do
    make -C "$m/$d" KERNELDIR="/usr/src/linux-headers-$kver" ARCH=arm64 CC=gcc-14 CONFIG_CARDPUTERO_V0_5=y all
    for ko in "$m/$d"/*.ko; do
        [[ -f "$ko" ]]
        [[ $(modinfo -F vermagic "$ko") == "$kver "* ]]
        install -m644 "$ko" "$extra/"
    done
done
for overlay in CardputerZero/cardputerzero-v5-overlay.dtbo bq27220-1.0/bq27220_v5.dtbo imu-1.0/bmi270_bmm150_overlay.dtbo; do
    install -m644 "$m/$overlay" "$stage/usr/lib/harbouros/overlays/"
done
install -D -m644 "$m/st7789v-1.0/cardputerzero,st7789v_lcd.bin" "$stage/usr/lib/firmware/cardputerzero,st7789v_lcd.bin"
install -D -m644 "$m/imu-1.0/bmi270-init-data.fw" "$stage/usr/lib/firmware/bmi270-init-data.fw"
install -D -m644 "$m/st7789v-1.0/99-cardputer-zero-lcd.rules" "$stage/usr/lib/udev/rules.d/99-cardputer-zero-lcd.rules"
install -D -m644 "$m/tca8418-1.0/99-cardputer-zero-keyboard.rules" "$stage/usr/lib/udev/rules.d/99-cardputer-zero-keyboard.rules"
install -D -m644 "$m/CardputerZero/60-cardputerzero-leds.rules" "$stage/usr/lib/udev/rules.d/60-cardputerzero-leds.rules"
install -D -m644 "$m/CardputerZero/cardputerzero-leds.conf" "$stage/usr/lib/tmpfiles.d/cardputerzero-leds.conf"
install -D -m644 "$m/tca8418-1.0/tca8418_keypad_m5stack_keymap.map" "$stage/usr/share/keymaps/tca8418_keypad_m5stack_keymap.map"
install -D -m755 "$m/st7789v-1.0/fb_load" "$stage/usr/sbin/fb_load"
install -D -m644 /src/image/boards/cardputer-zero/panel-init.service "$stage/usr/lib/systemd/system/harbour-panel.service"
install -D -m755 /src/image/boards/cardputer-zero/panel-init.sh "$stage/usr/libexec/harbour-panel-init"
python3 /src/image/boards/cardputer-zero/make-boot-assets.py "$work/boot-assets"
install -D -m644 "$work/boot-assets/harbour-boot.rgb565" "$stage/usr/share/harbouros/harbour-boot.rgb565"
install -D -m644 "$work/boot-assets/harbour-boot.wav" "$stage/usr/share/harbouros/harbour-boot.wav"
install -D -m755 /src/image/boards/cardputer-zero/serial-getty.sh "$stage/usr/libexec/harbour-serial-getty"
install -D -m644 /src/image/boards/cardputer-zero/serial-getty.conf "$stage/usr/lib/systemd/system/serial-getty@ttyS0.service.d/10-harbouros.conf"
install -D -m644 /src/image/boards/cardputer-zero/serial-getty.conf "$stage/usr/lib/systemd/system/serial-getty@ttyGS0.service.d/10-harbouros.conf"
install -D -m644 /src/image/boards/cardputer-zero/usb-serial.conf "$stage/etc/modules-load.d/harbour-usb-serial.conf"
install -D -m644 /src/image/boards/cardputer-zero/display-modules.conf "$stage/etc/modules-load.d/harbour-display.conf"
install -D -m644 /src/image/boards/cardputer-zero/user-session-panel.conf "$stage/usr/lib/systemd/system/user@1000.service.d/10-harbour-panel.conf"
cat > "$stage/DEBIAN/control" <<EOF
Package: harbour-cardputer-bsp
Version: 0.1
Architecture: arm64
Maintainer: HarbourOS
Depends: linux-image-$kver
Description: Cardputer Zero v5 board support
EOF
dpkg-deb --root-owner-group --build "$stage" "$repo/harbour-cardputer-bsp.deb"
