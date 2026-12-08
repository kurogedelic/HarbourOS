# Cardputer Zero

Initial ARM64 target. Keep board-specific files here, separate from the common Debian root filesystem and HarbourShell.

Required integration (not yet implemented):

- Raspberry Pi boot firmware and boot partition configuration
- Compatible Linux kernel, modules and device tree overlays
- M5Stack display, keyboard, battery and audio support
- Wireless firmware and networking setup
- Device permissions for the unprivileged shell session

Use official board support as the baseline. Evaluate Gh0st OS and NimbleZero display changes separately. Verify cold boot, display stability, input, audio and Wi-Fi before publishing an image.
