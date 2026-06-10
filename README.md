# Harbour

Harbour is a portable, low-level console runtime targeting small Linux devices. It provides a minimal graphical shell, theme-driven rendering, device-profile-aware layout, and an extensible builtin/external app model. The long-term goal is a self-contained runtime that can run on everything from a Raspberry Pi Zero to a small SPI LCD panel.

## Current status

- Bitmap font rendering (6x8 glyphs; anti-alias off)
- Launcher UI with keyboard navigation
- Theme roles (background / foreground / primary / secondary / accent / muted / highlight / shadow)
- Device profiles (`devices/*.yaml`) with rotation, scale, fullscreen, backend
- Input abstraction layer (keyboard active; encoder / pointer / GPIO prepared)
- App manifest loader (`apps/*/app.yaml`) with builtin fallback
- Fatal init error overlay in GUI
- `cargo build` and `cargo clippy -- -D warnings` clean

## Build

```bash
cargo build
```

## Run

```bash
# default device profile
cargo run -- run --device default

# or after installing the binary
harbour run --device default
```

## Directory structure

```
src/
  main.rs          # CLI, runtime bootstrap, launcher, app frame
  graphics/
    canvas.rs      # ColorRole-driven rendering primitive
    mod.rs
  fonts.rs         # Bitmap font (6x8 real ASCII glyphs)
  input.rs         # SDL-to-internal event abstraction

devices/
  default.yaml     # default device profile
  harbour-model-100.yaml

assets/
  themes/
    default.yaml   # default theme colors

apps/               # drop-in app manifests (app.yaml)
```

## Supported device profile fields

```yaml
display:
  width: 640
  height: 240
rotation: 0         # 0 / 90 / 180 / 270
scale: 1            # integer
fullscreen: false   # true / false
backend: window     # window / kmsdrm

input:
  keyboard: true
  encoders: 0
  pointer: optional # true / false / omitted
  gpio: false       # true / false / omitted
```

## Theme roles

Harbour intentionally avoids raw RGB in app code. Drawing is expressed via theme roles so a device or user can repaint the whole system by swapping a single YAML file.

## Roadmap

- Canvas abstraction hardening (e.g. true `invert_rect`, text helpers)
- Bitmap font expansion (8x12, 8x16, eventual BDF support)
- KMSDRM / fullscreen backend
- Builtin apps:
  - Write
  - Files
  - MIDI
- External runtimes:
  - Pyxel
  - Love2D

## License

TBD
