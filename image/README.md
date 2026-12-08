# HarbourOS image builder

HarbourOS extends the existing Harbour personal information environment into a bootable Linux system. The existing runtime, panel model and action registry remain independent of the distribution.

The first target is Cardputer Zero (ARM64). Debian 13 (trixie) supplies the userspace; Raspberry Pi firmware, kernel and M5Stack board support belong to the device layer. HarbourShell is the standard system UI, analogous in role to SpringBoard, and starts without the stock launcher.

## Layout

- `common/`: distribution-independent configuration and system service templates
- `boards/cardputer-zero/`: device-specific boot and hardware integration
- `build-rootfs.sh`: initial Debian root filesystem bootstrap

## Initial milestone

1. Bootstrap a minimal Debian ARM64 root filesystem.
2. Integrate verified board firmware, kernel, device tree and drivers.
3. Boot on Cardputer Zero and test display, keyboard, audio and networking.
4. Package a pinned HarbourShell release and start it as an unprivileged user.
5. Produce a bootable SD card image and measure startup time and idle memory.

Run the rootfs bootstrap on an ARM64 Debian Linux build host with debootstrap installed:

```sh
sudo bash image/build-rootfs.sh /absolute/path/to/new-rootfs
```

This creates a root filesystem only, not a bootable image. No board binaries or shell binaries are bundled yet. Cross-architecture bootstrap, provisioning and disk image assembly are deferred.

## References

- https://github.com/therezor/CardPuterZeroOS
- https://github.com/djkaos81/NimbleZero
- https://github.com/CardputerZero/pi-gen

These are references, not runtime dependencies. Review individual licenses before incorporating code or binaries. Keep the base image reproducible and board-specific changes isolated. Do not embed personal credentials or shared default passwords.
