use crate::graphics::canvas::{ColorRole, GC};
use sdl2::rect::Rect;

/// A simple bitmap font (ASCII only, legacy format)
pub struct Font {
    pub width: u8,
    pub height: u8,
    // Data for each character: [char_index][row] -> byte
    // We'll store as a slice of bytes: [char0_row0, char0_row1, ..., char0_row{height-1}, char1_row0, ...]
    data: &'static [u8],
    // The first character code (inclusive) that we have data for.
    first_char: u8,
    // The number of consecutive characters we have data for.
    char_count: u8,
}

/// A Unicode bitmap font with sparse character support
pub struct UnicodeFont {
    pub width: u8,
    pub height: u8,
    // First character code in the range
    first_char: u32,
    // Number of character codes in the range
    char_count: u32,
    // Index array: maps character code to bitmap data offset (or 0xFFFFFFFF if not found)
    char_index: &'static [u32],
    // Bitmap data: all character bitmaps concatenated
    bitmap_data: &'static [u16],
}

/// A composite font that tries multiple fonts in sequence
pub struct CompositeFont {
    pub width: u8,
    pub height: u8,
    primary: &'static UnicodeFont,
    fallback: Option<&'static Font>,
}

impl CompositeFont {
    /// Create a new composite font with optional ASCII fallback
    pub const fn new(unicode_font: &'static UnicodeFont, ascii_fallback: Option<&'static Font>) -> Self {
        CompositeFont {
            width: unicode_font.width,
            height: unicode_font.height,
            primary: unicode_font,
            fallback: ascii_fallback,
        }
    }

    /// Measure the width of a string in pixels.
    pub fn measure_text(&self, text: &str) -> i32 {
        let mut width = 0;
        for ch in text.chars() {
            if self.primary.glyph_data(ch).is_some() || self.fallback.is_some() {
                width += self.width as i32;
            } else {
                width += self.width as i32;
            }
        }
        width
    }

    /// Draw text at the given position using the graphics context.
    pub fn draw_text(&self, gc: &mut GC, x: i32, y: i32, text: &str, color: ColorRole) {
        let mut cursor_x = x;
        for ch in text.chars() {
            if let Some(data) = self.primary.glyph_data(ch) {
                self.primary.draw_glyph(gc, cursor_x, y, data, color);
                cursor_x += self.width as i32;
            } else if let Some(ascii_font) = self.fallback {
                if ch.is_ascii() {
                    // Try ASCII fallback
                    if let Some(data) = ascii_font.glyph_data(ch) {
                        self.draw_ascii_glyph(gc, cursor_x, y, data, color);
                        cursor_x += self.width as i32;
                    } else {
                        cursor_x += self.width as i32;
                    }
                } else {
                    // Missing character - draw placeholder
                    self.primary.draw_missing(gc, cursor_x, y, color);
                    cursor_x += self.width as i32;
                }
            } else {
                // No fallback - draw placeholder
                self.primary.draw_missing(gc, cursor_x, y, color);
                cursor_x += self.width as i32;
            }
        }
    }

    fn draw_ascii_glyph(&self, gc: &mut GC, x: i32, y: i32, data: &[u8], color: ColorRole) {
        for (row, byte) in data.iter().enumerate() {
            for col in 0..self.width {
                let bit = if (byte >> (7 - col)) & 1 == 1 { 1 } else { 0 };
                if bit == 1 {
                    gc.fill_rect(Rect::new(x + col as i32, y + row as i32, 1, 1), color);
                }
            }
        }
    }
}

/// A hybrid font that combines ASCII and Unicode fonts with different widths
pub struct HybridFont {
    ascii_font: &'static Font,
    unicode_font: &'static UnicodeFont,
}

impl HybridFont {
    /// Create a new hybrid font
    pub const fn new(ascii_font: &'static Font, unicode_font: &'static UnicodeFont) -> Self {
        HybridFont {
            ascii_font,
            unicode_font,
        }
    }

    /// Measure the width of a string in pixels.
    pub fn measure_text(&self, text: &str) -> i32 {
        let mut width = 0;
        for ch in text.chars() {
            if ch.is_ascii() {
                width += self.ascii_font.width as i32;
            } else {
                width += self.unicode_font.width as i32;
            }
        }
        width
    }

    /// Draw text at the given position using the graphics context.
    pub fn draw_text(&self, gc: &mut GC, x: i32, y: i32, text: &str, color: ColorRole) {
        let mut cursor_x = x;
        for ch in text.chars() {
            if ch.is_ascii() {
                if let Some(data) = self.ascii_font.glyph_data(ch) {
                    self.draw_ascii_glyph(gc, cursor_x, y, data, color);
                    cursor_x += self.ascii_font.width as i32;
                } else {
                    // Missing ASCII character - draw placeholder
                    self.draw_missing(gc, cursor_x, y, color, self.ascii_font.width, self.ascii_font.height);
                    cursor_x += self.ascii_font.width as i32;
                }
            } else {
                if let Some(data) = self.unicode_font.glyph_data(ch) {
                    self.unicode_font.draw_glyph(gc, cursor_x, y, data, color);
                    cursor_x += self.unicode_font.width as i32;
                } else {
                    // Missing Unicode character - draw placeholder
                    self.unicode_font.draw_missing(gc, cursor_x, y, color);
                    cursor_x += self.unicode_font.width as i32;
                }
            }
        }
    }

    fn draw_ascii_glyph(&self, gc: &mut GC, x: i32, y: i32, data: &[u8], color: ColorRole) {
        for (row, byte) in data.iter().enumerate() {
            for col in 0..self.ascii_font.width {
                let bit = if (byte >> (7 - col)) & 1 == 1 { 1 } else { 0 };
                if bit == 1 {
                    gc.fill_rect(Rect::new(x + col as i32, y + row as i32, 1, 1), color);
                }
            }
        }
    }

    fn draw_missing(&self, gc: &mut GC, x: i32, y: i32, color: ColorRole, width: u8, height: u8) {
        let w = width as i32;
        let h = height as i32;

        // Draw a box outline
        gc.fill_rect(Rect::new(x, y, w as u32, 1), color);
        gc.fill_rect(Rect::new(x, y + h - 1, w as u32, 1), color);
        gc.fill_rect(Rect::new(x, y, 1, h as u32), color);
        gc.fill_rect(Rect::new(x + w - 1, y, 1, h as u32), color);
    }
}

impl UnicodeFont {
    /// Create a new Unicode font from indexed data.
    pub const fn new(
        width: u8,
        height: u8,
        first_char: u32,
        char_count: u32,
        char_index: &'static [u32],
        bitmap_data: &'static [u16],
    ) -> Self {
        UnicodeFont {
            width,
            height,
            first_char,
            char_count,
            char_index,
            bitmap_data,
        }
    }

    /// Get the bitmap data for a character, or None if the character is not in the font.
    pub fn glyph_data(&self, ch: char) -> Option<&'static [u16]> {
        let code = ch as u32;
        if code < self.first_char || code >= self.first_char + self.char_count {
            return None;
        }

        let index = (code - self.first_char) as usize;
        if index >= self.char_index.len() {
            return None;
        }

        let data_offset = self.char_index[index] as usize;
        if data_offset == 0xFFFFFFFF {
            return None; // Character not in font
        }

        // Calculate the end offset (next character or end of data)
        let mut next_offset = data_offset;
        for i in (index + 1)..self.char_index.len() {
            let next_idx = self.char_index[i] as usize;
            if next_idx != 0xFFFFFFFF {
                next_offset = next_idx;
                break;
            }
        }
        if next_offset == data_offset {
            next_offset = self.bitmap_data.len();
        }

        Some(&self.bitmap_data[data_offset..next_offset])
    }

    /// Measure the width of a string in pixels.
    pub fn measure_text(&self, text: &str) -> i32 {
        let mut width = 0;
        for ch in text.chars() {
            if self.glyph_data(ch).is_some() {
                width += self.width as i32;
            } else {
                // For missing characters, use the font's width
                width += self.width as i32;
            }
        }
        width
    }

    /// Draw text at the given position using the graphics context.
    pub fn draw_text(&self, gc: &mut GC, x: i32, y: i32, text: &str, color: ColorRole) {
        let mut cursor_x = x;
        for ch in text.chars() {
            if let Some(data) = self.glyph_data(ch) {
                self.draw_glyph(gc, cursor_x, y, data, color);
                cursor_x += self.width as i32;
            } else {
                // For missing characters, draw a placeholder box
                self.draw_missing(gc, cursor_x, y, color);
                cursor_x += self.width as i32;
            }
        }
    }

    fn draw_glyph(&self, gc: &mut GC, x: i32, y: i32, data: &[u16], color: ColorRole) {
        // M+ font data is stored as u16 but contains 8-bit bitmap data
        // Each row is one u16 value (but only lower 8 bits are used for 6px wide fonts)
        for (row, word) in data.iter().enumerate() {
            let byte = (*word & 0xFF) as u8; // Extract lower 8 bits

            // For 6px wide fonts, bits 7-2 represent the 6 pixels (MSB first)
            for col in 0..self.width {
                let bit = (byte >> (7 - col)) & 1;
                if bit == 1 {
                    gc.fill_rect(
                        Rect::new(x + col as i32, y + row as i32, 1, 1),
                        color
                    );
                }
            }
        }
    }

    fn draw_missing(&self, gc: &mut GC, x: i32, y: i32, color: ColorRole) {
        // Draw a small question mark or box for missing characters
        let w = self.width as i32;
        let h = self.height as i32;

        // Draw a box outline
        gc.fill_rect(Rect::new(x, y, w as u32, 1), color);
        gc.fill_rect(Rect::new(x, y + h - 1, w as u32, 1), color);
        gc.fill_rect(Rect::new(x, y, 1, h as u32), color);
        gc.fill_rect(Rect::new(x + w - 1, y, 1, h as u32), color);
    }
}

impl Font {
    /// Create a new font from raw data.
    pub const fn new(
        width: u8,
        height: u8,
        data: &'static [u8],
        first_char: u8,
        char_count: u8,
    ) -> Self {
        Font {
            width,
            height,
            data,
            first_char,
            char_count,
        }
    }

    /// Get the bitmap data for a character, or None if the character is not in the font.
    pub fn glyph_data(&self, ch: char) -> Option<&'static [u8]> {
        let code = ch as u8;
        if code < self.first_char || code >= self.first_char + self.char_count {
            return None;
        }
        let index = (code - self.first_char) as usize * self.height as usize;
        Some(&self.data[index..index + self.height as usize])
    }

    /// Measure the width of a string in pixels.
    pub fn measure_text(&self, text: &str) -> i32 {
        let mut width = 0;
        for ch in text.chars() {
            if self.glyph_data(ch).is_some() {
                width += self.width as i32;
            } else {
                // For missing characters, we can either skip or use a default width.
                // We'll use the width of a space or the font's width.
                width += self.width as i32;
            }
        }
        width
    }

    /// Draw text at the given position using the graphics context.
    pub fn draw_text(&self, gc: &mut GC, x: i32, y: i32, text: &str, color: ColorRole) {
        let mut cursor_x = x;
        for ch in text.chars() {
            if let Some(data) = self.glyph_data(ch) {
                self.draw_glyph(gc, cursor_x, y, data, color);
                cursor_x += self.width as i32;
            } else {
                // Optionally draw a placeholder (like a box) for missing characters.
                // For now, just advance the cursor.
                cursor_x += self.width as i32;
            }
        }
    }

    fn draw_glyph(&self, gc: &mut GC, x: i32, y: i32, data: &[u8], color: ColorRole) {
        for (row, byte) in data.iter().enumerate() {
            for col in 0..self.width {
                let bit = if (byte >> (7 - col)) & 1 == 1 { 1 } else { 0 };
                if bit == 1 {
                    gc.fill_rect(Rect::new(x + col as i32, y + row as i32, 1, 1), color);
                }
            }
        }
    }
}

/// A real 6x8 font for ASCII 32-126 (95 characters). Each character is 8 bytes (rows),
/// with 6 left-to-right bits packed MSB-first (bit 7 = left pixel, bit 2 = right pixel).
static FONT_DATA_6X8: &[u8] = &[
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x20, 0x20, 0x20, 0x20, 0x00, 0x20, 0x00,
    0x00, 0x50, 0x50, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x30, 0x50, 0xF8, 0x50, 0xF8, 0x60, 0xA0,
    0x00, 0x20, 0xF8, 0xA0, 0x70, 0x28, 0xF8, 0x00,
    0x00, 0xE0, 0xA0, 0xF0, 0x78, 0x28, 0x38, 0x00,
    0x00, 0x38, 0x20, 0x30, 0x58, 0x50, 0x38, 0x00,
    0x00, 0x20, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x10, 0x20, 0x20, 0x20, 0x20, 0x20, 0x10,
    0x00, 0x40, 0x20, 0x20, 0x20, 0x20, 0x20, 0x40,
    0x00, 0x00, 0xA8, 0x70, 0x70, 0xA8, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x20, 0x20, 0xF8, 0x20, 0x20,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x20,
    0x00, 0x00, 0x00, 0x60, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x20,
    0x00, 0x10, 0x20, 0x20, 0x60, 0x40, 0x40, 0x00,
    0x00, 0x30, 0x48, 0x68, 0x48, 0x48, 0x30, 0x00,
    0x00, 0x60, 0x20, 0x20, 0x20, 0x20, 0x70, 0x00,
    0x00, 0x70, 0x08, 0x08, 0x10, 0x20, 0x78, 0x00,
    0x00, 0x70, 0x08, 0x08, 0x30, 0x08, 0x78, 0x00,
    0x00, 0x10, 0x30, 0x30, 0x50, 0x78, 0x10, 0x00,
    0x00, 0x78, 0x40, 0x70, 0x08, 0x08, 0x70, 0x00,
    0x00, 0x38, 0x60, 0x40, 0x78, 0x48, 0x38, 0x00,
    0x00, 0x78, 0x08, 0x10, 0x10, 0x10, 0x20, 0x00,
    0x00, 0x30, 0x48, 0x48, 0x30, 0x48, 0x78, 0x00,
    0x00, 0x70, 0x48, 0x78, 0x08, 0x18, 0x70, 0x00,
    0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x20, 0x00,
    0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x20, 0x00,
    0x00, 0x00, 0x00, 0x60, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x20,
    0x00, 0x10, 0x20, 0x20, 0x60, 0x40, 0x40, 0x00,
    0x00, 0x30, 0x48, 0x68, 0x48, 0x48, 0x30, 0x00,
    0x00, 0x60, 0x20, 0x20, 0x20, 0x20, 0x70, 0x00,
    0x00, 0x70, 0x08, 0x08, 0x10, 0x20, 0x78, 0x00,
    0x00, 0x70, 0x08, 0x08, 0x30, 0x08, 0x78, 0x00,
    0x00, 0x10, 0x30, 0x30, 0x50, 0x78, 0x10, 0x00,
    0x00, 0x78, 0x40, 0x70, 0x08, 0x08, 0x70, 0x00,
    0x00, 0x38, 0x60, 0x40, 0x78, 0x48, 0x38, 0x00,
    0x00, 0x78, 0x08, 0x10, 0x10, 0x10, 0x20, 0x00,
    0x00, 0x30, 0x48, 0x48, 0x30, 0x48, 0x78, 0x00,
    0x00, 0x70, 0x48, 0x78, 0x08, 0x18, 0x70, 0x00,
    0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x20, 0x00,
    0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x20, 0x00,
    0x00, 0x00, 0x00, 0x60, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x70, 0x60, 0x18, 0x00, 0x00, 0x00,
    0x00, 0x00, 0xF0, 0x00, 0xF0, 0x00, 0x00, 0x00,
    0x00, 0x40, 0x38, 0x18, 0x60, 0x00, 0x00, 0x00,
    0x70, 0x30, 0x20, 0x20, 0x00, 0x20, 0x00, 0x00,
    0x00, 0x30, 0x48, 0x58, 0x58, 0x40, 0x00, 0x00,
    0x00, 0x30, 0x30, 0x30, 0x30, 0x78, 0x48, 0x00,
    0x00, 0x70, 0x48, 0x48, 0x70, 0x48, 0x78, 0x00,
    0x00, 0x38, 0x40, 0x40, 0x40, 0x40, 0x38, 0x00,
    0x00, 0x70, 0x48, 0x48, 0x48, 0x48, 0x70, 0x00,
    0x00, 0x78, 0x40, 0x40, 0x78, 0x40, 0x78, 0x00,
    0x00, 0x78, 0x40, 0x40, 0x78, 0x40, 0x40, 0x00,
    0x00, 0x38, 0x40, 0x40, 0x58, 0x48, 0x38, 0x00,
    0x00, 0x48, 0x48, 0x48, 0x78, 0x48, 0x48, 0x00,
    0x00, 0x70, 0x20, 0x20, 0x20, 0x20, 0x70, 0x00,
    0x00, 0x30, 0x10, 0x10, 0x10, 0x10, 0x70, 0x00,
    0x00, 0x48, 0x50, 0x60, 0x50, 0x50, 0x48, 0x00,
    0x00, 0x40, 0x40, 0x40, 0x40, 0x40, 0x78, 0x00,
    0x00, 0x48, 0x78, 0x78, 0x78, 0x48, 0x48, 0x00,
    0x00, 0x48, 0x68, 0x68, 0x58, 0x58, 0x48, 0x00,
    0x00, 0x30, 0x48, 0x48, 0x48, 0x48, 0x30, 0x00,
    0x00, 0x78, 0x48, 0x78, 0x40, 0x40, 0x40, 0x00,
    0x00, 0x30, 0x48, 0x48, 0x48, 0x48, 0x30, 0x00,
    0x00, 0x78, 0x48, 0x70, 0x58, 0x48, 0x44, 0x00,
    0x00, 0x38, 0x40, 0x70, 0x18, 0x08, 0x78, 0x00,
    0x00, 0xF8, 0x20, 0x20, 0x20, 0x20, 0x20, 0x00,
    0x00, 0x48, 0x48, 0x48, 0x48, 0x48, 0x30, 0x00,
    0x00, 0x48, 0x48, 0x30, 0x30, 0x30, 0x30, 0x00,
    0x00, 0x88, 0x88, 0xA8, 0x50, 0x50, 0x50, 0x00,
    0x00, 0x48, 0x30, 0x30, 0x30, 0x30, 0x48, 0x00,
    0x00, 0x88, 0x50, 0x20, 0x20, 0x20, 0x20, 0x00,
    0x00, 0x78, 0x10, 0x10, 0x20, 0x20, 0x78, 0x00,
    0x30, 0x20, 0x20, 0x20, 0x20, 0x20, 0x30, 0x00,
    0x00, 0x80, 0x40, 0x40, 0x60, 0x20, 0x20, 0x00,
    0x60, 0x20, 0x20, 0x20, 0x20, 0x20, 0x60, 0x00,
    0x00, 0x60, 0x90, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x78, 0x78, 0x48, 0x78, 0x00, 0x40,
    0x40, 0x40, 0x70, 0x48, 0x48, 0x70, 0x00, 0x00,
    0x00, 0x00, 0x30, 0x40, 0x40, 0x30, 0x00, 0x08,
    0x08, 0x08, 0x38, 0x48, 0x48, 0x38, 0x00, 0x00,
    0x00, 0x00, 0x38, 0x78, 0x40, 0x38, 0x00, 0x18,
    0x20, 0x20, 0x78, 0x20, 0x20, 0x20, 0x00, 0x00,
    0x00, 0x00, 0x38, 0x48, 0x48, 0x38, 0x00, 0x40,
    0x40, 0x40, 0x78, 0x48, 0x48, 0x48, 0x00, 0x20,
    0x00, 0x00, 0x60, 0x20, 0x20, 0x70, 0x00, 0x20,
    0x00, 0x00, 0x60, 0x20, 0x20, 0x20, 0x00, 0x40,
    0x40, 0x40, 0x58, 0x70, 0x70, 0x58, 0x00, 0x60,
    0x20, 0x20, 0x20, 0x20, 0x20, 0x38, 0x00, 0x00,
    0x00, 0x00, 0x7C, 0x54, 0x54, 0x54, 0x00, 0x00,
    0x00, 0x00, 0x78, 0x48, 0x48, 0x48, 0x00, 0x00,
    0x00, 0x00, 0x30, 0x48, 0x48, 0x30, 0x00, 0x00,
    0x00, 0x00, 0x70, 0x48, 0x48, 0x70, 0x00, 0x00,
    0x00, 0x00, 0x38, 0x48, 0x48, 0x38, 0x00, 0x00,
    0x00, 0x00, 0x70, 0x40, 0x40, 0x40, 0x00, 0x00,
    0x00, 0x00, 0x78, 0x70, 0x08, 0x78, 0x00, 0x00,
    0x00, 0x20, 0x78, 0x20, 0x20, 0x38, 0x00, 0x00,
    0x00, 0x00, 0x48, 0x48, 0x48, 0x78, 0x00, 0x00,
    0x00, 0x00, 0x48, 0x30, 0x30, 0x30, 0x00, 0x00,
    0x00, 0x00, 0x88, 0xA8, 0x70, 0x50, 0x00, 0x00,
    0x00, 0x00, 0x78, 0x30, 0x30, 0x78, 0x00, 0x00,
    0x00, 0x00, 0x48, 0x30, 0x30, 0x20, 0x00, 0x00,
    0x00, 0x00, 0x78, 0x30, 0x20, 0x78, 0x00, 0x30,
    0x20, 0x20, 0x40, 0x20, 0x20, 0x30, 0x00, 0x20,
    0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x00, 0x60,
    0x20, 0x20, 0x10, 0x20, 0x20, 0x60, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x78, 0x00, 0x00,
];

/// A simple 8x12 font for ASCII 32-126 (95 characters). Each character is a full block (all pixels on).
/// We use 0xFF (11111111) for each row, which sets all 8 bits.
static FONT_DATA_8X12: &[u8] = &[0xFF; 95 * 12];

/// A simple 8x16 font for ASCII 32-126 (95 characters). Each character is a full block (all pixels on).
/// We use 0xFF (11111111) for each row, which sets all 8 bits.
static FONT_DATA_8X16: &[u8] = &[0xFF; 95 * 16];

/// The default 6x8 font.
pub const DEFAULT_6X8_FONT: Font = Font::new(
    6, // width
    8, // height
    FONT_DATA_6X8,
    32, // first_char (space)
    95, // char_count (ASCII 32-126 inclusive)
);

/// The default 8x12 font.
pub const DEFAULT_8X12_FONT: Font = Font::new(
    8, // width
   12, // height
    FONT_DATA_8X12,
    32, // first_char (space)
    95, // char_count (ASCII 32-126 inclusive)
);

/// The default 8x16 font.
pub const DEFAULT_8X16_FONT: Font = Font::new(
    8, // width
   16, // height
    FONT_DATA_8X16,
    32, // first_char (space)
    95, // char_count (ASCII 32-126 inclusive)
);

// Include M+ Unicode fonts
pub mod mplus_10x11 {
    include!("fonts/mplus_10x11.rs");
}

pub mod mplus_12x13 {
    include!("fonts/mplus_12x13.rs");
}

// Include M+ ASCII fonts
pub mod mplus_f10r {
    include!("fonts/mplus_f10r.rs");
}

pub mod mplus_f12r {
    include!("fonts/mplus_f12r.rs");
}