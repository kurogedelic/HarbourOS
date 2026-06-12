#!/usr/bin/env python3
"""
BDF to Rust converter
Converts BDF font files to Rust arrays for HarbourOS
"""

import re
import sys
from pathlib import Path
from typing import Dict, List, Tuple

class BDFParser:
    def __init__(self, filepath: str):
        self.filepath = Path(filepath)
        self.chars: Dict[int, List[str]] = {}
        self.font_name = ""
        self.pixel_size = 0
        self.font_bounding_box = (0, 0, 0, 0)

    def parse(self) -> None:
        """Parse BDF file"""
        current_encoding = None
        current_bitmap = []
        in_bitmap = False

        with open(self.filepath, 'r', encoding='utf-8') as f:
            for line in f:
                line = line.strip()

                # Parse font properties
                if line.startswith('FONT '):
                    self.font_name = line.split()[1].split('-')[1]
                elif line.startswith('PIXEL_SIZE '):
                    self.pixel_size = int(line.split()[1])
                elif line.startswith('FONTBOUNDINGBOX '):
                    parts = line.split()
                    self.font_bounding_box = (
                        int(parts[1]), int(parts[2]),
                        int(parts[3]), int(parts[4])
                    )

                # Parse characters
                elif line.startswith('STARTCHAR'):
                    current_encoding = None
                    current_bitmap = []
                    in_bitmap = False

                elif line.startswith('ENCODING'):
                    parts = line.split()
                    current_encoding = int(parts[1])

                elif line == 'BITMAP':
                    in_bitmap = True

                elif line.startswith('ENDCHAR'):
                    if current_encoding is not None and current_bitmap:
                        self.chars[current_encoding] = current_bitmap
                    current_encoding = None
                    current_bitmap = []
                    in_bitmap = False

                elif in_bitmap and re.match(r'^[0-9A-Fa-f]+$', line):
                    current_bitmap.append(line)

    def get_font_name(self) -> str:
        """Get font name for Rust constant"""
        size_str = f"{self.pixel_size}x{self.font_bounding_box[1]}"
        # Make it SCREAMING_SNAKE_CASE
        return f"MPLUS_{size_str.replace('-', 'minus').replace('x', 'X').upper()}_FONT"


def hex_to_rust_array(bitmap_data: List[str], width_bytes: int) -> str:
    """Convert hex bitmap data to Rust array"""
    lines = []
    for hex_row in bitmap_data:
        # Convert hex string to integer
        val = int(hex_row, 16) if hex_row else 0
        lines.append(f"    0x{val:04x},")
    return '\n'.join(lines)


def create_rust_code(parser: BDFParser) -> str:
    """Generate Rust code for font"""
    font_name = parser.get_font_name()
    # Create unique identifiers for this font (use SCREAMING_SNAKE_CASE)
    array_prefix = font_name.upper().replace('-', '_')

    # Collect all characters sorted by encoding
    sorted_chars = sorted(parser.chars.items())

    if not sorted_chars:
        return f"// No characters found in {parser.filepath}\n"

    # Calculate font dimensions
    first_char = sorted_chars[0][0]
    last_char = sorted_chars[-1][0]
    char_count = last_char - first_char + 1

    # Get bitmap height (should be consistent)
    height = len(next(iter(parser.chars.values())))

    # Calculate width in bytes (assuming 16-bit max width)
    width = parser.font_bounding_box[0]
    width_bytes = (width + 7) // 8

    code = f"""// Auto-generated from {parser.filepath.name}
// {parser.font_name} {parser.pixel_size}px - {len(parser.chars)} characters

use crate::fonts::UnicodeFont;

// Width: {width} pixels, Height: {height} pixels
// Character range: 0x{first_char:X} - 0x{last_char:X} ({char_count} chars)
// Total characters in font: {len(parser.chars)}

"""

    # Generate character index table
    code += f"""// Character encoding to data index mapping
// Returns index into BITMAP_DATA, or 0xFFFFFFFF if not found
static {array_prefix}_CHAR_INDEX: [u32; {char_count}] = [
"""

    # Build character index table
    char_data_start: Dict[int, int] = {}
    current_offset = 0

    for encoding, bitmap in sorted_chars:
        char_data_start[encoding] = current_offset
        current_offset += len(bitmap)

    # Generate index array (with 0xFFFFFFFF for missing chars)
    for encoding in range(first_char, last_char + 1):
        if encoding in char_data_start:
            idx = char_data_start[encoding]
            code += f"    0x{idx:08X},  // 0x{encoding:X} {repr_char(encoding)}\n"
        else:
            code += f"    0xFFFFFFFF, // Missing 0x{encoding:X}\n"

    code += "];\n\n"

    # Generate bitmap data
    code += "// Bitmap data (concatenated for all characters)\n"
    code += f"static {array_prefix}_BITMAP_DATA: &[u16] = &[\n"

    for encoding, bitmap in sorted_chars:
        code += f"    // 0x{encoding:X} {repr_char(encoding)}\n"
        for hex_row in bitmap:
            val = int(hex_row, 16) if hex_row else 0
            code += f"    0x{val:04x},\n"

    code += "];\n\n"

    # Generate Font constant
    code += f"""pub const {font_name}: UnicodeFont = UnicodeFont {{
    width: {width},
    height: {height},
    first_char: {first_char},
    char_count: {char_count},
    char_index: &{array_prefix}_CHAR_INDEX,
    bitmap_data: &{array_prefix}_BITMAP_DATA,
}};
"""

    return code


def repr_char(encoding: int) -> str:
    """Get character representation for comments"""
    try:
        char = chr(encoding)
        if char.isprintable() and encoding < 0x7F:
            return f"'{char}'"
        elif encoding <= 0xFFFF:
            return f"U+{encoding:04X}"
        else:
            return f"U+{encoding:X}"
    except (ValueError, OverflowError):
        return f"U+{encoding:X}"


def main():
    if len(sys.argv) < 3:
        print("Usage: python bdf_to_rust.py <input.bdf> <output.rs>")
        sys.exit(1)

    input_file = sys.argv[1]
    output_file = sys.argv[2]

    parser = BDFParser(input_file)
    parser.parse()

    print(f"Parsed {len(parser.chars)} characters from {input_file}")

    rust_code = create_rust_code(parser)

    with open(output_file, 'w', encoding='utf-8') as f:
        f.write(rust_code)

    print(f"Generated Rust code: {output_file}")


if __name__ == "__main__":
    main()