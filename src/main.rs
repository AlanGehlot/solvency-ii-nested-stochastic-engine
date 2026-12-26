// src/main.rs
// Declare our sibling files as modules (replaces #include headers).
mod config;
mod state;
mod ui;
mod ui_bridge;

fn main() {
    // Launch the cross-platform GUI (macOS / Windows / Linux).
    // All UI <-> backend connections live in src/ui_bridge.rs.
    if let Err(err) = ui::launch() {
        eprintln!("Failed to launch UI: {err}");
    }
}
