#!/usr/bin/env python3
"""Build a 320x170 RGB565 boot card and a short mono WAV without image dependencies."""

import math
import struct
import sys
import wave
from pathlib import Path

out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
width, height = 320, 170
black, amber, dim = 0x0000, 0xFEA0, 0x7A00
pixels = [black] * (width * height)


def rect(x, y, w, h, color):
    for row in range(max(y, 0), min(y + h, height)):
        for col in range(max(x, 0), min(x + w, width)):
            pixels[row * width + col] = color


glyphs = {
    "A": (14, 17, 17, 31, 17, 17, 17), "B": (30, 17, 17, 30, 17, 17, 30),
    "C": (15, 16, 16, 16, 16, 16, 15), "D": (30, 17, 17, 17, 17, 17, 30),
    "E": (31, 16, 16, 30, 16, 16, 31), "H": (17, 17, 17, 31, 17, 17, 17),
    "O": (14, 17, 17, 17, 17, 17, 14), "P": (30, 17, 17, 30, 16, 16, 16),
    "R": (30, 17, 17, 30, 20, 18, 17), "S": (15, 16, 16, 14, 1, 1, 30),
    "T": (31, 4, 4, 4, 4, 4, 4), "U": (17, 17, 17, 17, 17, 17, 14),
    "Z": (31, 1, 2, 4, 8, 16, 31), " ": (0,) * 7,
}


def label(text, y, scale, color):
    cell = 6 * scale
    x = (width - len(text) * cell + scale) // 2
    for ch in text:
        for row, bits in enumerate(glyphs[ch]):
            for col in range(5):
                if bits & (1 << (4 - col)):
                    rect(x + col * scale, y + row * scale, scale, scale, color)
        x += cell


rect(15, 15, 290, 2, amber)
rect(15, 153, 290, 2, amber)
label("HARBOUR OS", 58, 4, amber)
label("CARDPUTER ZERO", 115, 2, dim)
(out / "harbour-boot.rgb565").write_bytes(struct.pack("<" + "H" * len(pixels), *pixels))

rate = 44100
samples = []
for i in range(int(rate * 0.34)):
    t = i / rate
    frequency = 660 if t < 0.15 else 880
    edge = min(1.0, t / 0.02, (0.34 - t) / 0.06)
    samples.append(int(32767 * 0.12 * max(edge, 0.0) * math.sin(2 * math.pi * frequency * t)))
with wave.open(str(out / "harbour-boot.wav"), "wb") as wav:
    wav.setnchannels(1)
    wav.setsampwidth(2)
    wav.setframerate(rate)
    wav.writeframes(struct.pack("<" + "h" * len(samples), *samples))
