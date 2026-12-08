#!/bin/sh
set -eu
for i in $(seq 1 30); do
    [ -e /dev/fb_lcd ] && break
    sleep 1
done
[ -e /dev/fb_lcd ]
# Vendor helper without --keep-open: release panel before starting shell.
exec /usr/sbin/fb_load
