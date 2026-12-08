# HarbourOS image builder

Debian 13 ARM64 userspace with separately packaged HarbourShell. The shell source is not copied or forked here. The released ARM64 deb is imported from the HarbourShell repository, pinned by URL and SHA-256 in ../lock.json. Updating the shell means updating that lock entry.

Run `bash build.sh` from the repository root (Docker with linux/arm64 support required). Output: out/rootfs.tar. Remove the old output before rebuilding. The privileged container is needed for mmdebstrap; only run trusted sources on a trusted build host.

This is a rootfs build stage, not a bootable image. The shell package is installed with an OS-specific systemd drop-in removing the stock APPLaunch fallback. First-boot account creation, linger, device access, LCD device mapping, kernel/firmware and partition assembly remain unimplemented. Do not flash the tarball.

Debian package versions and the builder base image are not yet pinned; the shell artifact alone is locked. The import checks its digest and package architecture before use.

References (not dependencies):
- https://github.com/therezor/CardPuterZeroOS/tree/main/os
- https://github.com/djkaos81/NimbleZero
- https://github.com/CardputerZero/pi-gen
