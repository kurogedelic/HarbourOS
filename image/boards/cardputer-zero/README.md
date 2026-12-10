# Cardputer Zero

Experimental ARM64 target. Keep board-specific files here, separate from the common Debian root filesystem and HarbourShell.

The image includes pinned Raspberry Pi firmware and kernel packages, the M5Stack v5 overlay and modules, and a panel readiness service. On the tested image, the Grove connector was in I2C mode while an external UART bridge was connected. GPIO4 HIGH routed the bridge to the internal I2C1 bus, and M5IOE1 (0x4f) failed to respond. GPIO4 LOW restored the I2C devices; the panel bound and HarbourShell drew its screen. `config.txt` now drives GPIO4 LOW at boot. The panel module is loaded explicitly because the SPI modalias does not load it automatically.

## UART diagnostics

The serial console uses `serial0` at 115200 baud. The image enables `serial-getty@ttyS0.service`. The `harbour` account has a locked password, so normal serial login is unavailable until a password is configured.

For a temporary physical UART root console, append `harbour.debug_uart=1` to the single line in `cmdline.txt` on the BOOT partition. With that flag, the serial getty automatically logs in as root. Remove the flag after diagnosis. On the Cardputer Zero Grove connector, yellow is TX and white is RX: connect yellow to the host RX, white to the host TX, and ground to ground. Do not connect the 5 V wires when both devices have their own power. See the [M5Stack pin table](https://docs.m5stack.com/en/CardputerZero).

The panel readiness service logs the SPI, DRM and framebuffer device directories if `/dev/fb_lcd` does not appear within 30 seconds. It no longer runs the vendor `fb_load` logo helper: its default DRM device is `/dev/dri/card1`, while the LCD may be card0. Once the framebuffer appears, it draws a small HarbourOS boot card and plays a short chime through the ES8389 codec before HarbourShell starts. Settings > Sound > System sounds can disable the chime. HarbourShell is ordered after panel readiness and draws directly through DRM.

The image also loads `dwc2` and `g_serial` and enables a getty on `ttyGS0`. When the Cardputer Zero USB-C port is connected to a host, this provides a second serial path using the same `harbour.debug_uart=1` switch. USB gadget root login and HarbourShell display were confirmed on a diagnostic image.

The image writes `PRETTY_NAME` and `BUILD_ID` into `/etc/os-release` so a newer HarbourShell can show the distribution and build in Settings > System > About. The build ID is the UTC image build timestamp. Until the HarbourShell About change is released and pinned, only the OS name appears in the existing About screen.

Verify cold boot, display stability, input, audio and Wi-Fi before publishing an image.
