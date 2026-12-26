// src/main.rs
// Declare our sibling files as modules (replaces #include headers).
mod config;
mod debug;
mod engine;
mod rng;
mod state;
mod ui;
mod ui_bridge;

fn main() {
    // Track crashes (panics) in src/debug.rs before anything else runs.
    debug::install_panic_hook();

    // Launch the cross-platform GUI (macOS / Windows / Linux).
    // All UI <-> backend connections live in src/ui_bridge.rs.
    if let Err(err) = ui::launch() {
        eprintln!("Failed to launch UI: {err}");
    }
}
