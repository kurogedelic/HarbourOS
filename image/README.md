# Image build (experimental)

Run bash build.sh on a host with Docker and ARM64 execution support. The privileged disposable container fetches pinned Raspberry Pi packages and M5Stack sources, builds the v5 BSP, imports the pinned HarbourShell release, creates a Debian root filesystem and assembles a FAT/ext4 SD image. Output: out/HarbourOS-cardputer-zero.img.xz and SHA-256.

This pipeline has not been executed or boot-tested. Boot firmware package hooks, kernel dependencies, panel handoff, device permissions, Wi-Fi, audio, power management and actual shell startup require validation. The local harbour account has a locked password and no SSH service; recovery/provisioning and automatic root expansion are not implemented. The stock display driver is used, not Gh0st or NimbleZero patches. Only v5 board support is attempted. Do not distribute or flash over an existing installation before validation. Use a spare card.

The kernel, BSP source and shell are pinned; Debian userspace and Docker base are not fully reproducible yet. Review third-party source and redistribution obligations before publishing binaries.

See the [acknowledgements](../README.md#acknowledgements) and [third-party notices](../THIRD_PARTY_NOTICES.md) for the upstream projects and specific implementation references.

## GitHub Actions

Run **Build HarbourOS** manually from the Actions tab. The workflow runs source checks, builds on an ARM64 runner and uploads the compressed image and build log. Pull requests run only the source checks. Artifacts are experimental and are not a verified release.
