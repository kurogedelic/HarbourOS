#!/bin/sh
set -eu
for i in $(seq 1 30); do
    [ -e /dev/fb_lcd ] && break
    sleep 1
done
if [ ! -e /dev/fb_lcd ]; then
    echo 'Cardputer Zero LCD framebuffer did not appear' >&2
    ls -l /sys/bus/spi/devices /sys/class/drm /sys/class/graphics >&2 || true
    exit 1
fi
# The panel framebuffer is RGB565, 320x170 on Cardputer Zero v5. Draw once
# before the user session starts; HarbourShell replaces this frame on launch.
fb=$(basename "$(readlink -f /dev/fb_lcd)")
if [ "$(cat "/sys/class/graphics/$fb/virtual_size" 2>/dev/null)" = '320,170' ] && \
   [ "$(cat "/sys/class/graphics/$fb/bits_per_pixel" 2>/dev/null)" = '16' ] && \
   [ "$(cat "/sys/class/graphics/$fb/stride" 2>/dev/null)" = '640' ]; then
    cat /usr/share/harbouros/harbour-boot.rgb565 > /dev/fb_lcd || true
fi
# The existing System sounds switch also controls the short startup chime.
config=/home/harbour/.config/cardputerzero/config.json
if ! grep -Eq '"harbour_ui_sound"[[:space:]]*:[[:space:]]*0' "$config" 2>/dev/null; then
    timeout 2s aplay -q -D plughw:CARD=ES8389Audio,DEV=0 /usr/share/harbouros/harbour-boot.wav || true
fi
exit 0
