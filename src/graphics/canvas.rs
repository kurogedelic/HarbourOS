use sdl2::pixels::Color;
use sdl2::rect::{Point, Rect};
use sdl2::render::Canvas;
use sdl2::video::Window;

#[derive(Debug, Clone, Copy)]
pub enum ColorRole {
    Background,
    Foreground,
    Primary,
    Secondary,
    Accent,
    Muted,
    Highlight,
    Shadow,
}

pub struct GC {
    pub canvas: Canvas<Window>,
    pub theme: crate::Theme,
    /// Stack of clip rectangles. Each element is an Option<Rect> where None means no clip.
    clip_stack: Vec<Option<Rect>>,
    /// Stack of origin offsets (x, y).
    origin_stack: Vec<(i32, i32)>,
}

impl GC {
    pub fn new(canvas: Canvas<Window>, theme: crate::Theme) -> Self {
        // Start with an empty clip stack (no clip) and origin stack (no offset).
        GC {
            canvas,
            theme,
            clip_stack: vec![None],
            origin_stack: vec![(0, 0)],
        }
    }

    fn get_color(&self, role: ColorRole) -> Color {
        match role {
            ColorRole::Background => sdl2::pixels::Color::RGB(
                u8::from_str_radix(&self.theme.background[1..3], 16).unwrap(),
                u8::from_str_radix(&self.theme.background[3..5], 16).unwrap(),
                u8::from_str_radix(&self.theme.background[5..7], 16).unwrap(),
            ),
            ColorRole::Foreground => sdl2::pixels::Color::RGB(
                u8::from_str_radix(&self.theme.foreground[1..3], 16).unwrap(),
                u8::from_str_radix(&self.theme.foreground[3..5], 16).unwrap(),
                u8::from_str_radix(&self.theme.foreground[5..7], 16).unwrap(),
            ),
            ColorRole::Primary => sdl2::pixels::Color::RGB(
                u8::from_str_radix(&self.theme.primary[1..3], 16).unwrap(),
                u8::from_str_radix(&self.theme.primary[3..5], 16).unwrap(),
                u8::from_str_radix(&self.theme.primary[5..7], 16).unwrap(),
            ),
            ColorRole::Secondary => sdl2::pixels::Color::RGB(
                u8::from_str_radix(&self.theme.secondary[1..3], 16).unwrap(),
                u8::from_str_radix(&self.theme.secondary[3..5], 16).unwrap(),
                u8::from_str_radix(&self.theme.secondary[5..7], 16).unwrap(),
            ),
            ColorRole::Accent => sdl2::pixels::Color::RGB(
                u8::from_str_radix(&self.theme.accent[1..3], 16).unwrap(),
                u8::from_str_radix(&self.theme.accent[3..5], 16).unwrap(),
                u8::from_str_radix(&self.theme.accent[5..7], 16).unwrap(),
            ),
            ColorRole::Muted => sdl2::pixels::Color::RGB(
                u8::from_str_radix(&self.theme.muted[1..3], 16).unwrap(),
                u8::from_str_radix(&self.theme.muted[3..5], 16).unwrap(),
                u8::from_str_radix(&self.theme.muted[5..7], 16).unwrap(),
            ),
            ColorRole::Highlight => sdl2::pixels::Color::RGB(
                u8::from_str_radix(&self.theme.highlight[1..3], 16).unwrap(),
                u8::from_str_radix(&self.theme.highlight[3..5], 16).unwrap(),
                u8::from_str_radix(&self.theme.highlight[5..7], 16).unwrap(),
            ),
            ColorRole::Shadow => sdl2::pixels::Color::RGB(
                u8::from_str_radix(&self.theme.shadow[1..3], 16).unwrap(),
                u8::from_str_radix(&self.theme.shadow[3..5], 16).unwrap(),
                u8::from_str_radix(&self.theme.shadow[5..7], 16).unwrap(),
            ),
        }
    }

    /// Apply the current origin offset to a point.
    fn apply_origin(&self, point: Point) -> Point {
        let (ox, oy) = *self.origin_stack.last().unwrap();
        Point::new(point.x + ox, point.y + oy)
    }

    /// Apply the current origin offset to a rectangle.
    fn apply_origin_rect(&self, rect: Rect) -> Rect {
        let (ox, oy) = *self.origin_stack.last().unwrap();
        Rect::new(rect.x + ox, rect.y + oy, rect.width(), rect.height())
    }

    pub fn clear(&mut self, role: ColorRole) {
        let color = self.get_color(role);
        self.canvas.set_draw_color(color);
        // The canvas' clip rect is set by the clip stack, so clearing will respect the clip.
        self.canvas.clear();
    }

    pub fn fill_rect(&mut self, rect: Rect, role: ColorRole) {
        let color = self.get_color(role);
        let rect = self.apply_origin_rect(rect);
        self.canvas.set_draw_color(color);
        self.canvas.fill_rect(rect).unwrap();
    }

    pub fn draw_rect(&mut self, rect: Rect, role: ColorRole) {
        let color = self.get_color(role);
        let rect = self.apply_origin_rect(rect);
        self.canvas.set_draw_color(color);
        self.canvas.draw_rect(rect).unwrap();
    }

    pub fn draw_line(&mut self, x1: i16, y1: i16, x2: i16, y2: i16, role: ColorRole) {
        let color = self.get_color(role);
        let p1 = self.apply_origin(Point::new(x1 as i32, y1 as i32));
        let p2 = self.apply_origin(Point::new(x2 as i32, y2 as i32));
        self.canvas.set_draw_color(color);
        self.canvas.draw_line(p1, p2).unwrap();
    }

    pub fn invert_rect(&mut self, rect: Rect) {
        // For now, we'll just draw a rectangle with the foreground color as a placeholder.
        // A true invert would require reading the pixels and inverting them.
        // We'll leave this as a stub and improve later.
        self.draw_rect(rect, ColorRole::Foreground);
    }

    pub fn push_clip(&mut self, rect: Rect) {
        // Push the new clip rect onto the stack.
        // The new effective clip is the intersection of the rect and the current clip.
        let current_clip = self.canvas.clip_rect();
        let new_clip = current_clip.and_then(|c| c.intersection(rect)).or(Some(rect));
        self.clip_stack.push(new_clip);
        self.canvas.set_clip_rect(new_clip);
    }

    pub fn pop_clip(&mut self) {
        // Pop the clip stack, but never pop the initial element.
        if self.clip_stack.len() > 1 {
            self.clip_stack.pop();
            let current_clip = self.clip_stack.last().copied().unwrap();
            self.canvas.set_clip_rect(current_clip);
        }
        // If we are at the initial element, we do nothing (to avoid popping the initial None).
    }

    pub fn push_origin(&mut self, x: i32, y: i32) {
        // Push the new origin offset onto the stack.
        let (last_x, last_y) = *self.origin_stack.last().unwrap();
        self.origin_stack.push((last_x + x, last_y + y));
    }

    pub fn pop_origin(&mut self) {
        // Pop the origin stack, but never pop the initial element.
        if self.origin_stack.len() > 1 {
            self.origin_stack.pop();
        }
    }
}