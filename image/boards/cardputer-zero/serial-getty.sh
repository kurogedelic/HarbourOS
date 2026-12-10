#!/bin/sh
set -eu

tty=${1:?serial tty}
case " $(cat /proc/cmdline) " in
    *' harbour.debug_uart=1 '*)
        exec /sbin/agetty --autologin root --noclear 115200 "$tty" vt102
        ;;
esac
exec /sbin/agetty --noclear --keep-baud 115200,38400,9600 "$tty" vt102
