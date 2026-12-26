// src/debug.rs
// Standalone, zero-dependency diagnostics tracker (copy-paste into any Rust project!).
// Captures Warnings, Errors, Crashes (panics), and unexpected floats (NaN / Inf).
// Only depends on Rust's standard library (`std`).

use std::panic;
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Warning,
    Error,
    Crash,
}

impl Level {
    // RGB background colors (0..=255), kept UI-library agnostic so this file is portable.
    pub fn color_rgb(self) -> (u8, u8, u8) {
        match self {
            Level::Warning => (204, 122, 16), // Amber / Orange
            Level::Error => (195, 38, 38),    // Red
            Level::Crash => (120, 12, 24),    // Dark Crimson
        }
    }

    pub fn border_rgb(self) -> (u8, u8, u8) {
        match self {
            Level::Warning => (255, 195, 95),
            Level::Error => (255, 120, 120),
            Level::Crash => (230, 80, 100),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Level::Warning => "Warning",
            Level::Error => "Error",
            Level::Crash => "Crash",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DebugEvent {
    pub level: Level,
    pub source: String,
    pub message: String,
}

// Global thread-safe queue (initialized once on first use; no external crates needed).
fn queue() -> &'static Mutex<Vec<DebugEvent>> {
    static EVENTS: OnceLock<Mutex<Vec<DebugEvent>>> = OnceLock::new();
    EVENTS.get_or_init(|| Mutex::new(Vec::new()))
}

fn push(level: Level, source: &str, message: String) {
    let event = DebugEvent {
        level,
        source: source.to_string(),
        message,
    };
    eprintln!("[{:?}] {}: {}", event.level, event.source, event.message);
    if let Ok(mut list) = queue().lock() {
        list.push(event);
    }
}

#[allow(dead_code)]
pub fn warn(source: &str, message: impl Into<String>) {
    push(Level::Warning, source, message.into());
}

#[allow(dead_code)]
pub fn error(source: &str, message: impl Into<String>) {
    push(Level::Error, source, message.into());
}

#[allow(dead_code)]
pub fn crash(source: &str, message: impl Into<String>) {
    push(Level::Crash, source, message.into());
}

// Helper to validate any simulation float (catches NaN / Inf / unexpected values).
#[allow(dead_code)]
pub fn check_float(source: &str, var_name: &str, value: f64) -> bool {
    if value.is_nan() {
        error(source, format!("Variable '{var_name}' is NaN (undefined)"));
        return false;
    }
    if value.is_infinite() {
        error(source, format!("Variable '{var_name}' is infinite ({value})"));
        return false;
    }
    true
}

// Take a snapshot of pending events for the UI to display.
pub fn take_all() -> Vec<DebugEvent> {
    if let Ok(mut list) = queue().lock() {
        std::mem::take(&mut *list)
    } else {
        Vec::new()
    }
}

// Catch Rust panics (crashes) and forward them into the red notification queue too.
pub fn install_panic_hook() {
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let location = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "unknown location".to_string());
        crash(&location, info.to_string());
        default_hook(info);
    }));
}
