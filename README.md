# HarbourOS

A lightweight Debian-based operating system for portable computers. [HarbourShell](https://github.com/kurogedelic/HarbourShell) is imported as a pinned ARM64 Debian package at build time.

First target: Cardputer Zero v5. The [experimental image pipeline](image/README.md) includes kernel, board support and SD image assembly. Build and hardware validation are pending.

## Acknowledgements

HarbourOS is an independent project made possible by the work of the Linux and Cardputer Zero communities.

- [Gh0st OS](https://github.com/therezor/CardPuterZeroOS) (REZOR and contributors): the principal technical reference for the Debian image pipeline, pinned kernel and firmware selection, and board-support packaging.
- [NimbleZero](https://github.com/djkaos81/NimbleZero) (djkaos81 and contributors): technical research into board initialization, display performance and lightweight systems.
- [M5Stack](https://github.com/m5stack/m5stack-linux-dtoverlays): upstream board support and hardware drivers.
- [Debian](https://www.debian.org/), [Linux](https://www.kernel.org/) and [Raspberry Pi](https://www.raspberrypi.com/): the underlying system, kernel and firmware.

Thank you to the maintainers and contributors for sharing their work.

HarbourOS is unofficial and is not affiliated with or endorsed by these projects. See [Third-party notices](THIRD_PARTY_NOTICES.md) for source attribution and licensing information.

## License

Original HarbourOS build and integration code is licensed under GPL-3.0-only. Imported packages, upstream drivers, firmware and previously licensed third-party material retain their own licenses. See [LICENSE](LICENSE) and [third-party notices](THIRD_PARTY_NOTICES.md).
