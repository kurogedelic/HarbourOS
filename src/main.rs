use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::init;
use serde::Deserialize;
use serde::de::Deserializer;
use serde_yaml::from_str;
use std::env;
use std::fs;
use std::path::Path;
use std::process;
use std::thread;
use std::time::Instant;
use midir::MidiInputConnection;
use std::sync::{Mutex, mpsc};
pub mod graphics;
pub mod fonts;
pub mod input;

fn deserialize_u32_optional<'de, D>(deserializer: D) -> Result<Option<u32>, D::Error>
where
    D: Deserializer<'de>,
{
    let value: Option<u32> = Option::deserialize(deserializer)?;
    Ok(value)
}

fn deserialize_bool_optional<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: Deserializer<'de>,
{
    let value: Option<bool> = Option::deserialize(deserializer)?;
    Ok(value)
}

#[derive(Debug, Deserialize)]
pub struct ThemeWrapper {
    pub colors: Theme,
}

#[derive(Debug, Deserialize)]
pub struct Theme {
    pub background: String,
    pub foreground: String,
    pub primary: String,
    pub secondary: String,
    pub accent: String,
    pub muted: String,
    pub highlight: String,
    pub shadow: String,
}

#[derive(Debug, Deserialize)]
pub struct DeviceProfile {
    pub name: String,
    #[serde(default)]
    pub rotation: Option<u32>,
    #[serde(default, deserialize_with = "deserialize_u32_optional")]
    pub scale: Option<u32>,
    #[serde(default, deserialize_with = "deserialize_bool_optional")]
    pub fullscreen: Option<bool>,
    #[serde(default)]
    pub backend: Option<String>,
    pub display: Display,
    pub virtual_display: VirtualDisplay,
    pub input: Input,
}

impl DeviceProfile {
    pub fn rotation(&self) -> u32 {
        self.rotation.unwrap_or(0)
    }

    pub fn scale(&self) -> u32 {
        self.scale.unwrap_or(1)
    }

    pub fn fullscreen(&self) -> bool {
        self.fullscreen.unwrap_or(false)
    }

    pub fn backend(&self) -> &str {
        self.backend.as_deref().unwrap_or("window")
    }
}

#[derive(Debug, Deserialize)]
pub struct Display {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Deserialize)]
pub struct VirtualDisplay {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Deserialize)]
pub struct Input {
    pub keyboard: bool,
    pub encoders: u8,
    #[serde(default, deserialize_with = "deserialize_bool_optional")]
    pub pointer: Option<bool>,
    #[serde(default)]
    pub gpio: Option<bool>,
}

impl Input {
    pub fn pointer(&self) -> bool {
        self.pointer.unwrap_or(false)
    }

    pub fn gpio(&self) -> bool {
        self.gpio.unwrap_or(false)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct AppManifest {
    pub id: String,
    pub name: String,
    pub runtime: String,
    pub entry: String,
    pub permissions: Vec<String>,
}

lazy_static::lazy_static! {
    static ref MIDI_STATE: Mutex<MidiState> = Mutex::new(MidiState::new());
}

struct MidiState {
    _conn: Option<MidiInputConnection<()>>,
    receiver: Option<mpsc::Receiver<Vec<u8>>>,
    messages: Vec<String>,
}

impl MidiState {
    fn new() -> Self {
        MidiState {
            _conn: None,
            receiver: None,
            messages: Vec::new(),
        }
    }
}

#[derive(Debug)]
enum Screen {
    Launcher,
    App(AppManifest),
}

fn parse_hex_color(hex: &str) -> Result<Color, &'static str> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return Err("Hex color must be 6 digits");
    }
    let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| "Invalid red")?;
    let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| "Invalid green")?;
    let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| "Invalid blue")?;
    Ok(Color::RGB(r, g, b))
}

fn load_theme<P: AsRef<Path>>(path: P) -> Result<Theme, Box<dyn std::error::Error>> {
    let data = fs::read_to_string(path)?;
    let wrapper: ThemeWrapper = from_str(&data)?;
    Ok(wrapper.colors)
}

fn load_device_profile<P: AsRef<Path>>(path: P) -> Result<DeviceProfile, Box<dyn std::error::Error>> {
    let data = fs::read_to_string(path)?;
    let profile: DeviceProfile = from_str(&data)?;
    Ok(profile)
}

fn load_app_manifests<P: AsRef<std::path::Path>>(apps_dir: P) -> Result<Vec<AppManifest>, Box<dyn std::error::Error>> {
    let mut manifests = Vec::new();
    for entry in fs::read_dir(apps_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let manifest_path = path.join("app.yaml");
            if manifest_path.is_file() {
                match fs::read_to_string(&manifest_path) {
                    Ok(data) => {
                        match serde_yaml::from_str::<AppManifest>(&data) {
                            Ok(manifest) => {
                                manifests.push(manifest);
                            }
                            Err(e) => {
                                eprintln!("Warning: Failed to load app manifest {}: {}", manifest_path.display(), e);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Warning: Failed to read app manifest {}: {}", manifest_path.display(), e);
                    }
                }
            }
        }
    }
    Ok(manifests)
}

fn print_version() {
    if let Some(version) = option_env!("CARGO_PKG_VERSION") {
        println!("Harbour {}", version);
    } else {
        println!("Harbour unknown-version");
    }
}

fn cmd_doctor() -> Result<(), String> {
    let mut ok = true;

    // Check theme file
    let theme_path = "assets/themes/default.yaml";
    if !Path::new(theme_path).exists() {
        eprintln!("error: Theme file not found: {}", theme_path);
        ok = false;
    } else {
        match load_theme(theme_path) {
            Ok(theme) => {
                let required = [
                    ("background", &theme.background),
                    ("foreground", &theme.foreground),
                    ("primary", &theme.primary),
                    ("secondary", &theme.secondary),
                    ("accent", &theme.accent),
                ];
                for (name, value) in required.iter() {
                    if let Err(e) = parse_hex_color(value) {
                        eprintln!("warning: Invalid color for {}: {} ({})", name, value, e);
                        ok = false;
                    }
                }
            }
            Err(e) => {
                eprintln!("error: Failed to load theme: {}", e);
                ok = false;
            }
        }
    }

    // Check SDL2 initialization
    match init() {
        Ok(_sdl) => {
            // _sdl will be dropped and call SDL_Quit
        }
        Err(e) => {
            eprintln!("error: SDL2 initialization failed: {}", e);
            ok = false;
        }
    }

    // Show paths
    let cwd = env::current_dir().unwrap_or_else(|_| Path::new("").to_path_buf());
    println!("info: Working directory: {}", cwd.display());
    println!("info: Theme path: {}", theme_path);

    if ok {
        println!("info: All checks passed");
        Ok(())
    } else {
        Err("Doctor found issues".into())
    }
}

fn cmd_theme_inspect(path: &str) -> Result<(), String> {
    match load_theme(path) {
        Ok(theme) => {
            println!("Theme: {}", path);
            if let Ok(c) = parse_hex_color(&theme.background) {
                println!("  background: {} ({:?})", theme.background, c);
            } else {
                println!("  background: {} (INVALID)", theme.background);
            }
            if let Ok(c) = parse_hex_color(&theme.foreground) {
                println!("  foreground: {} ({:?})", theme.foreground, c);
            } else {
                println!("  foreground: {} (INVALID)", theme.foreground);
            }
            if let Ok(c) = parse_hex_color(&theme.primary) {
                println!("  primary: {} ({:?})", theme.primary, c);
            } else {
                println!("  primary: {} (INVALID)", theme.primary);
            }
            if let Ok(c) = parse_hex_color(&theme.accent) {
                println!("  accent: {} ({:?})", theme.accent, c);
            } else {
                println!("  accent: {} (INVALID)", theme.accent);
            }
            if let Ok(c) = parse_hex_color(&theme.muted) {
                println!("  muted: {} ({:?})", theme.muted, c);
            } else {
                println!("  muted: {} (INVALID)", theme.muted);
            }
            if let Ok(c) = parse_hex_color(&theme.highlight) {
                println!("  highlight: {} ({:?})", theme.highlight, c);
            } else {
                println!("  highlight: {} (INVALID)", theme.highlight);
            }
            if let Ok(c) = parse_hex_color(&theme.shadow) {
                println!("  shadow: {} ({:?})", theme.shadow, c);
            } else {
                println!("  shadow: {} (INVALID)", theme.shadow);
            }
            Ok(())
        }
        Err(e) => Err(format!("Failed to load theme: {}", e)),
    }
}

fn run_launcher(gc: &mut graphics::canvas::GC, font: &fonts::UnicodeFont, launcher_items: &[AppManifest], selected_index: &mut usize, device_profile: &DeviceProfile) -> Option<AppManifest> {
    // Clear with background
    gc.clear(graphics::canvas::ColorRole::Background);

    // Draw title bar
    gc.fill_rect(
        Rect::new(0, 0, device_profile.display.width, 20),
        graphics::canvas::ColorRole::Primary,
    );
    font.draw_text(
        gc,
        10,
        5,
        "Harbour Launcher",
        graphics::canvas::ColorRole::Foreground,
    );

    // Draw launcher items
    let mut y = 40;
    for (i, manifest) in launcher_items.iter().enumerate() {
        let color = if i == *selected_index {
            graphics::canvas::ColorRole::Highlight
        } else {
            graphics::canvas::ColorRole::Foreground
        };
        font.draw_text(
            gc,
            20,
            y,
            &manifest.name,
            color,
        );
        y += 20; // Each item is 20 pixels tall (adjust for M+ font size)
    }

    // Draw status bar
    gc.fill_rect(
        Rect::new(
            0,
            device_profile.display.height as i32 - 20,
            device_profile.display.width,
            20,
        ),
        graphics::canvas::ColorRole::Secondary,
    );
    let status = format!("Selected: {}", launcher_items[*selected_index].name);
    font.draw_text(
        gc,
        10,
        device_profile.display.height as i32 - 15,
        &status,
        graphics::canvas::ColorRole::Foreground,
    );

    None
}

fn run_app(gc: &mut graphics::canvas::GC, font: &fonts::UnicodeFont, manifest: &AppManifest, device_profile: &DeviceProfile) -> bool {
    // Returns true if the app wants to exit (to go back to launcher)
    // Clear with background
    gc.clear(graphics::canvas::ColorRole::Background);

    // Draw title bar
    gc.fill_rect(
        Rect::new(0, 0, device_profile.display.width, 20),
        graphics::canvas::ColorRole::Primary,
    );
    font.draw_text(
        gc,
        10,
        5,
        &format!("App: {}", manifest.name),
        graphics::canvas::ColorRole::Foreground,
    );

    // Draw some placeholder content based on the app id
    let mut y = 40;
    match manifest.id.as_str() {
        "org.harbour.write" => {
            font.draw_text(gc, 20, y, "Write app - placeholder", graphics::canvas::ColorRole::Foreground);
            y += 20;
            font.draw_text(gc, 20, y, "Press Escape to return to launcher", graphics::canvas::ColorRole::Foreground);
        }
        "org.harbour.files" => {
            font.draw_text(gc, 20, y, "Files app - placeholder", graphics::canvas::ColorRole::Foreground);
            y += 20;
            font.draw_text(gc, 20, y, "Press Escape to return to launcher", graphics::canvas::ColorRole::Foreground);
        }
        "org.harbour.midi" => {
            font.draw_text(gc, 20, y, "MIDI app - placeholder (MIDI foundation to be implemented)", graphics::canvas::ColorRole::Foreground);
            y += 20;
            font.draw_text(gc, 20, y, "Press Escape to return to launcher", graphics::canvas::ColorRole::Foreground);
        }
        "org.harbour.settings" => {
            font.draw_text(gc, 20, y, "Settings app - placeholder", graphics::canvas::ColorRole::Foreground);
            y += 20;
            font.draw_text(gc, 20, y, "Press Escape to return to launcher", graphics::canvas::ColorRole::Foreground);
        }
        _ => {
            font.draw_text(gc, 20, y, "Unknown app", graphics::canvas::ColorRole::Foreground);
            y += 20;
            font.draw_text(gc, 20, y, "Press Escape to return to launcher", graphics::canvas::ColorRole::Foreground);
        }
    }

    // Draw status bar at the bottom
    gc.fill_rect(
        Rect::new(
            0,
            device_profile.display.height as i32 - 20,
            device_profile.display.width,
            20,
        ),
        graphics::canvas::ColorRole::Secondary,
    );
    let status = format!("App: {}", manifest.name);
    font.draw_text(
        gc,
        10,
        device_profile.display.height as i32 - 15,
        &status,
        graphics::canvas::ColorRole::Foreground,
    );

    false // Continue running the app
}

fn load_builtin_apps() -> Vec<AppManifest> {
    vec![
        AppManifest {
            id: "org.harbour.write".to_string(),
            name: "Write".to_string(),
            runtime: "native".to_string(),
            entry: "builtin:write".to_string(),
            permissions: vec!["files:user_documents".to_string()],
        },
        AppManifest {
            id: "org.harbour.files".to_string(),
            name: "Files".to_string(),
            runtime: "native".to_string(),
            entry: "builtin:files".to_string(),
            permissions: vec!["files:user_documents".to_string()],
        },
        AppManifest {
            id: "org.harbour.midi".to_string(),
            name: "MIDI".to_string(),
            runtime: "native".to_string(),
            entry: "builtin:midi".to_string(),
            permissions: vec!["midi:out".to_string()],
        },
        AppManifest {
            id: "org.harbour.settings".to_string(),
            name: "Settings".to_string(),
            runtime: "native".to_string(),
            entry: "builtin:settings".to_string(),
            permissions: vec![],
        },
    ]
}

fn draw_error_screen(gc: &mut graphics::canvas::GC, font: &fonts::UnicodeFont, message: &str, device_profile: &DeviceProfile) {
    gc.clear(graphics::canvas::ColorRole::Background);

    // Title bar
    gc.fill_rect(
        Rect::new(0, 0, device_profile.display.width, 20),
        graphics::canvas::ColorRole::Primary,
    );
    font.draw_text(
        gc,
        10,
        5,
        "Harbour Error",
        graphics::canvas::ColorRole::Foreground,
    );

    // Message
    font.draw_text(
        gc,
        20,
        40,
        message,
        graphics::canvas::ColorRole::Foreground,
    );

    // Instruction
    font.draw_text(
        gc,
        20,
        60,
        "Press Esc to quit.",
        graphics::canvas::ColorRole::Foreground,
    );

    // Status bar
    gc.fill_rect(
        Rect::new(
            0,
            device_profile.display.height as i32 - 20,
            device_profile.display.width,
            20,
        ),
        graphics::canvas::ColorRole::Secondary,
    );
}

fn run_gui(device_profile_name: &str) -> Result<(), String> {
    // Disable anti-aliasing for crisp bitmap fonts
    sdl2::hint::set("SDL_RENDER_SCALE_QUALITY", "0");
    sdl2::hint::set("SDL_HINT_RENDER_SCALE_QUALITY", "0");

    let sdl_context = init().map_err(|e| e.to_string())?;
    let video_subsystem = sdl_context.video().map_err(|e| e.to_string())?;

    // Load device profile
    let device_path = format!("devices/{}.yaml", device_profile_name);
    let device_profile = match load_device_profile(&device_path) {
        Ok(profile) => profile,
        Err(e) => {
            let mut gc = graphics::canvas::GC::new(
                video_subsystem
                    .window("Harbour", 640, 240)
                    .position_centered()
                    .build()
                    .map_err(|e| e.to_string())?
                    .into_canvas()
                    .build()
                    .map_err(|e| e.to_string())?,
                Theme {
                    background: "#000000".to_string(),
                    foreground: "#ffffff".to_string(),
                    primary: "#000000".to_string(),
                    secondary: "#000000".to_string(),
                    accent: "#000000".to_string(),
                    muted: "#000000".to_string(),
                    highlight: "#ffffff".to_string(),
                    shadow: "#000000".to_string(),
                },
            );
            let font = &fonts::mplus_f10r::MPLUS_10X13_FONT;
            let mut event_pump = sdl_context.event_pump().map_err(|e| e.to_string())?;
            let message = format!("Failed to load device profile: {}", e);
            'err: loop {
                for event in event_pump.poll_iter() {
                    if let Some(input::InternalEvent::Cancel) = input::InternalEvent::from_sdl(event) {
                        break 'err;
                    }
                }
                draw_error_screen(&mut gc, font, &message, &DeviceProfile {
                    name: String::new(),
                    rotation: None,
                    scale: None,
                    fullscreen: None,
                    backend: None,
                    display: Display { width: 640, height: 240 },
                    virtual_display: VirtualDisplay { width: 640, height: 240 },
                    input: Input { keyboard: false, encoders: 0, pointer: None, gpio: None },
                });
                gc.canvas.present();
                thread::sleep(std::time::Duration::from_millis(16));
            }
            return Err(message);
        }
    };

    let window = video_subsystem
        .window(
            "Harbour",
            device_profile.display.width as u32,
            device_profile.display.height as u32,
        )
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let canvas = window.into_canvas().build().map_err(|e| e.to_string())?;

    // Load theme for background
    let theme = match load_theme("assets/themes/default.yaml") {
        Ok(t) => t,
        Err(e) => {
            let mut gc = graphics::canvas::GC::new(canvas, Theme {
                background: "#000000".to_string(),
                foreground: "#ffffff".to_string(),
                primary: "#000000".to_string(),
                secondary: "#000000".to_string(),
                accent: "#000000".to_string(),
                muted: "#000000".to_string(),
                highlight: "#ffffff".to_string(),
                shadow: "#000000".to_string(),
            });
            let font = &fonts::mplus_f10r::MPLUS_10X13_FONT;
            let mut event_pump = sdl_context.event_pump().map_err(|e| e.to_string())?;
            let message = format!("Failed to load theme: {}", e);
            'err: loop {
                for event in event_pump.poll_iter() {
                    if let Some(input::InternalEvent::Cancel) = input::InternalEvent::from_sdl(event) {
                        break 'err;
                    }
                }
                draw_error_screen(&mut gc, font, &message, &device_profile);
                gc.canvas.present();
                thread::sleep(std::time::Duration::from_millis(16));
            }
            return Err(message);
        }
    };

    // Create graphics context
    let mut gc = graphics::canvas::GC::new(canvas, theme);

    // Get the default font (M+ ASCII font)
    let font = &fonts::mplus_f10r::MPLUS_10X13_FONT;

    let mut event_pump = sdl_context.event_pump().map_err(|e| e.to_string())?;

    // Load app manifests
    let launcher_items = match load_app_manifests("apps") {
        Ok(items) => items,
        Err(e) => {
            eprintln!("Failed to load app manifests: {}", e);
            // Fallback to builtin items
            load_builtin_apps()
        }
    };

    let mut selected_index: usize = 0;
    let mut screen = Screen::Launcher;
    let _start = Instant::now(); // For debugging purposes
    // let demo_duration = std::time::Duration::from_secs(3); // Demo mode disabled
    let mut frame_count = 0;

    'running: loop {
        // Demo mode auto-quit disabled - remove or comment this section
        // if start.elapsed() > demo_duration {
        //     eprintln!("Auto-quitting after {} seconds", demo_duration.as_secs());
        //     break 'running;
        // }

        for event in event_pump.poll_iter() {
            // Convert SDL event to internal event
            if let Some(ie) = input::InternalEvent::from_sdl(event) {
                match &mut screen {
                    Screen::Launcher => {
                        match ie {
                            input::InternalEvent::Quit => break 'running,
                            input::InternalEvent::NavigateUp => {
                                selected_index = selected_index.saturating_sub(1);
                            }
                            input::InternalEvent::NavigateDown => {
                                selected_index = (selected_index + 1).min(launcher_items.len() - 1);
                            }
                            input::InternalEvent::Confirm => {
                                // Launch the selected app
                                screen = Screen::App(launcher_items[selected_index].clone());
                            }
                            input::InternalEvent::Cancel => {
                                // For now, do nothing (could be used to go back)
                            }
                            _ => {
                                // Ignore other internal events for now
                            }
                        }
                    }
                    Screen::App(_) => {
                        match ie {
                            input::InternalEvent::Quit => break 'running,
                            input::InternalEvent::Cancel => {
                                // Escape key (or Cancel) goes back to launcher
                                // If we are in the MIDI app, we need to clean up the MIDI state
                                if let Screen::App(manifest) = screen {
                                    if manifest.id == "org.harbour.midi" {
                                        // Clean up MIDI state
                                        let mut state = MIDI_STATE.lock().unwrap();
                                        state._conn = None;
                                        state.receiver = None;
                                        state.messages.clear();
                                    }
                                }
                                screen = Screen::Launcher;
                            }
                            _ => {
                                // Ignore other events in apps for now
                            }
                        }
                    }
                }
            }
        }

        match &screen {
            Screen::Launcher => {
                run_launcher(&mut gc, font, &launcher_items, &mut selected_index, &device_profile);
            }
            Screen::App(manifest) => {
                let should_exit = run_app(&mut gc, font, manifest, &device_profile);
                if should_exit {
                    screen = Screen::Launcher;
                }
            }
        }

        // Present the frame
        gc.canvas.present();
        thread::sleep(std::time::Duration::from_millis(16));
        frame_count += 1;
        if frame_count % 60 == 0 {
            eprintln!("Frame {} - still running", frame_count);
        }
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: harbour <command>");
        eprintln!("Commands:");
        eprintln!("  --version          Show version");
        eprintln!("  doctor             Run diagnostics");
        eprintln!("  theme inspect <path>  Inspect theme file");
        eprintln!("  run [--device <name>]  Start Harbour GUI");
        process::exit(1);
    }
    let cmd = &args[1];
    let result = match cmd.as_str() {
        "--version" => {
            print_version();
            Ok(())
        }
        "doctor" => cmd_doctor(),
        "theme" => {
            if args.len() < 4 || args[2] != "inspect" {
                eprintln!("Usage: harbour theme inspect <path>");
                process::exit(1);
            }
            cmd_theme_inspect(&args[3])
        }
        "run" => {
            let device_name = if args.len() >= 4 && args[2] == "--device" {
                &args[3]
            } else {
                "default"
            };
            run_gui(device_name)
        }
        _ => {
            eprintln!("Unknown command: {}", cmd);
            process::exit(1);
        }
    };
    if let Err(e) = result {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}