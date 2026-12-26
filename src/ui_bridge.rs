// src/ui_bridge.rs
// Single bridge ("linker") file between the UI (src/ui.rs) and the backend engine.
//
// Why this exists:
//   - The UI only imports from HERE (buttons, inputs, outputs).
//   - The backend (config.rs, state.rs, future engine files) never depends on UI code.
//   - Later, when you add a real GUI/web frontend, you only wire it up in this one file.

use crate::config::ModelConfig;
use crate::state::SimState;

// Placeholder: later wired to the "Load Default Setup" / setup panel
#[allow(dead_code)]
pub fn load_config() -> ModelConfig {
    ModelConfig::default_setup()
}

// Placeholder: later wired to the "Run Simulation" button
#[allow(dead_code)]
pub fn run_preview(config: &ModelConfig) -> SimState {
    let mut state = SimState::from_config(config);
    state.step_year(config);
    state
}
