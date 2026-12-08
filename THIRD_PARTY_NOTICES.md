# Third-party notices

## Gh0st OS

- Upstream: https://github.com/therezor/CardPuterZeroOS
- Reference revision: [d8f06ccfc1223f70be5a7fae4afc84fcd21551c3](https://github.com/therezor/CardPuterZeroOS/tree/d8f06ccfc1223f70be5a7fae4afc84fcd21551c3)
- Copyright (c) 2026 REZOR
- License: MIT; see [the upstream license text](LICENSES/Gh0st-OS-MIT.txt).

The HarbourOS image builder was developed with reference to Gh0st OS. In particular, the Raspberry Pi package versions, download URLs and checksums, and the selected M5Stack source revision in `lock.json` were taken from its [lock file](https://github.com/therezor/CardPuterZeroOS/blob/d8f06ccfc1223f70be5a7fae4afc84fcd21551c3/os/lock.json). The BSP staging and module compilation approach draws on [stage.sh](https://github.com/therezor/CardPuterZeroOS/blob/d8f06ccfc1223f70be5a7fae4afc84fcd21551c3/os/packages/gh0st-panel-modules/stage.sh); the root filesystem, boot partition and disk assembly approach draws on [build-image.sh](https://github.com/therezor/CardPuterZeroOS/blob/d8f06ccfc1223f70be5a7fae4afc84fcd21551c3/os/image/build-image.sh). The boot and service configuration also use Gh0st OS as a technical reference. Its MIT notice is retained here for the relevant material.

HarbourOS does not currently import Gh0st's shell, custom kernel drivers or binary packages. Individual upstream components may carry licenses other than MIT.

## NimbleZero

- Upstream: https://github.com/djkaos81/NimbleZero
- Project license: [GPL version 2](https://github.com/djkaos81/NimbleZero/blob/main/COPYING).

The hardware initialization and display documentation and patches were studied as technical references. The current HarbourOS build uses M5Stack's upstream display driver rather than NimbleZero's custom driver; no NimbleZero code or binary is knowingly included.

## M5Stack board support

- Upstream: https://github.com/m5stack/m5stack-linux-dtoverlays
- Selected revision: [a3fd3e83c0247e16e194e7e40f7fc1f5be933dd4](https://github.com/m5stack/m5stack-linux-dtoverlays/tree/a3fd3e83c0247e16e194e7e40f7fc1f5be933dd4)
- Licensing: [upstream COPYING](https://github.com/m5stack/m5stack-linux-dtoverlays/blob/a3fd3e83c0247e16e194e7e40f7fc1f5be933dd4/COPYING) and individual source and firmware notices.

The image builder fetches this revision and builds board modules against the selected kernel headers. These components retain their original licenses.

## HarbourShell and system packages

HarbourShell is a separately maintained component imported from its upstream release. Its code is MPL-2.0, with separate licenses for bundled artwork, fonts and other third-party components. See https://github.com/kurogedelic/HarbourShell and the notices in its package.

Debian packages, Linux kernel, Raspberry Pi firmware and other firmware retain their respective upstream licenses. See the package copyright files and applicable firmware terms.

## Distribution status

This is a source-stage attribution record, not a complete binary distribution compliance manifest. Before publishing an image, verify the exact component licenses, retain applicable notices, satisfy corresponding-source obligations, and verify firmware redistribution terms. Original HarbourOS build code is GPL-3.0-only; these notices preserve the applicable upstream licenses. This does not relicense separately distributed components or historical third-party material.
