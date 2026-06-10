use sdl2::event::Event;
use sdl2::keyboard::Keycode;

/// Internal event types for the Harbour runtime.
#[derive(Debug, Clone, Copy)]
pub enum InternalEvent {
    KeyDown(Keycode),
    KeyUp(Keycode),
    NavigateUp,
    NavigateDown,
    NavigateLeft,
    NavigateRight,
    Confirm,
    Cancel,
    EncoderDelta(i32),     // positive for clockwise, negative for counter-clockwise
    PointerMove(i32, i32), // x, y
    PointerDown(i32, i32), // x, y
    PointerUp(i32, i32),   // x, y
    Quit,
}

impl InternalEvent {
    /// Convert an SDL event to an internal event.
    /// Returns None if the event is not mapped to an internal event.
    pub fn from_sdl(event: Event) -> Option<Self> {
        match event {
            Event::Quit { .. } => Some(InternalEvent::Quit),
            Event::KeyDown { keycode, .. } => match keycode {
                Some(Keycode::Up) => Some(InternalEvent::NavigateUp),
                Some(Keycode::Down) => Some(InternalEvent::NavigateDown),
                Some(Keycode::Left) => Some(InternalEvent::NavigateLeft),
                Some(Keycode::Right) => Some(InternalEvent::NavigateRight),
                Some(Keycode::Return) => Some(InternalEvent::Confirm),
                Some(Keycode::KpEnter) => Some(InternalEvent::Confirm),
                Some(Keycode::Escape) => Some(InternalEvent::Cancel),
                Some(key) => Some(InternalEvent::KeyDown(key)),
                None => None,
            },
            Event::KeyUp { keycode, .. } => keycode.map(InternalEvent::KeyUp),
            Event::MouseMotion { x, y, .. } => Some(InternalEvent::PointerMove(x, y)),
            Event::MouseButtonDown { x, y, .. } => Some(InternalEvent::PointerDown(x, y)),
            Event::MouseButtonUp { x, y, .. } => Some(InternalEvent::PointerUp(x, y)),
            _ => None,
        }
    }
}