# Harbour Runtime Development Plan

## Goal
Harbour Runtime is a lightweight, keyboard-first portable console runtime for Raspberry Pi OS Lite and similar small devices.
The goal is not to build a Linux desktop.
The goal is to build a focused information-console environment with:
- SDL2 rendering
- bitmap fonts
- palette-based themes
- keyboard-first navigation
- optional pointer support
- app manifests
- future support for Pyxel / Love2D apps

---

## Phase 0: Current State
Already implemented:
- SDL2 window creation
- 640x240 display
- theme YAML loading
- background color rendering
- simple event loop
- project located at `/home/kurogedelic/Harbour`
Do not add complex UI yet.

---

## Phase 1: CLI and Diagnostics
Implement:
- `./harbour --version`
- `./harbour doctor`
- `./harbour theme inspect assets/themes/default.yaml`
- `./harbour run`

Requirements:
- `harbour run` launches the SDL2 shell
- `doctor` checks theme file, required colors, SDL2 availability, asset path
- no external CLI framework
- use simple argv parsing

Success criteria:
- CLI works from terminal
- errors are readable
- GUI launch still works

---

## Phase 2: Core Graphics API
Implement Canvas.
Required methods:
- `clear(colorRole)`
- `fillRect(rect, colorRole)`
- `drawRect(rect, colorRole)`
- `drawLine(x1, y1, x2, y2, colorRole)`
- `invertRect(rect)`
- `pushClip(rect)`
- `popClip()`
- `pushOrigin(x, y)`
- `popOrigin()`

Rules:
- no anti-aliasing
- integer coordinates only
- all colors via theme roles
- no direct RGB in app code

Success criteria:
- demo screen draws boxes, lines, borders, inverted selection

---

## Phase 3: Bitmap Font System
Implement bitmap font loading.
Initial fonts:
- 6x8
- 8x12
- 8x16

Required methods:
- `drawText(x, y, text, colorRole)`
- `measureText(text)`

Rules:
- no TTF
- no anti-aliasing
- ASCII first
- Japanese support later

Success criteria:
- Harbour title and menu text render using bitmap font

---

## Phase 4: Input System
Implement unified input events.
Support:
- keyboard
- cursor keys
- enter
- escape
- future rotary encoder events
- future pointer events

Internal event types:
- KeyDown
- KeyUp
- NavigateUp
- NavigateDown
- NavigateLeft
- NavigateRight
- Confirm
- Cancel
- EncoderDelta
- PointerMove
- PointerDown
- PointerUp

Success criteria:
- launcher selection moves with arrow keys
- enter produces confirm event

---

## Phase 5: Launcher UI
Create first usable shell screen.
Launcher items:
- Write
- Files
- MIDI
- Settings

Features:
- highlight selected item
- status bar
- title bar
- keyboard navigation

Success criteria:
- user can navigate launcher without mouse
- visual style is coherent and pixel-perfect

---

## Phase 6: Device Profiles
Add `devices/*.yaml`.
Example:
```yaml
name: harbour-model-100
display:
  width: 1280
  height: 480
virtual_display:
  width: 640
  height: 240
input:
  keyboard: true
  encoders: 2
  pointer: optional
```

CLI target:
- `./harbour run --device harbour-model-100`

Success criteria:
- default profile loads
- invalid profile gives readable error
- virtual display dimensions are configurable

---

## Phase 7: App Manifest System
Add app discovery from `apps/*/app.yaml`.
Example:
```yaml
id: org.harbour.write
name: Write
runtime: native
entry: builtin:write
permissions:
  - files:user_documents
```

Success criteria:
- launcher items can be generated from app manifests
- invalid manifests are skipped with warning

---

## Phase 8: Built-in Apps
Implement minimal built-ins:
- **Write**
  - simple text buffer
  - keyboard input
  - save/load later
- **Files**
  - list directory
  - no editing yet
- **MIDI**
  - stub screen first
  - real MIDI later
- **Settings**
  - display theme name
  - display device profile

Success criteria:
- each launcher item opens a screen
- escape returns to launcher

---

## Phase 9: Audio and MIDI Foundation
Add lightweight MIDI/audio abstraction.
Initial scope:
- ALSA MIDI detection
- MIDI monitor
- optional MIDI output test
- no DAW features

Audio scope:
- ALSA output stub
- simple system beep optional

Success criteria:
- MIDI devices can be listed
- incoming MIDI messages can be displayed

---

## Phase 10: User Runtime Layer
Prepare future user apps.
Support later:
- Pyxel runtime
- Love2D runtime
- process runtime

Manifest example:
```yaml
id: net.example.demo
name: Demo
runtime: pyxel
entry: main.py
permissions:
  - files:app_data
  - audio:out
```

Do not implement fully until native shell is stable.

---

## Development Rules
Always preserve:
- keyboard-first operation
- no anti-aliasing
- palette/theme-based colors
- simple readable architecture
- no desktop environment assumptions
- no web stack
- no unnecessary dependencies

Avoid:
- Qt
- GTK
- Electron
- Chromium
- browser UI
- complex window manager
- free RGB styling inside apps

---

## Immediate Next Task
Start with Phase 1.
Implement the CLI and diagnostics first.
Do not proceed to bitmap fonts or launcher UI until:
- `./harbour --version`
- `./harbour doctor`
- `./harbour theme inspect assets/themes/default.yaml`
- `./harbour run`
all work correctly.