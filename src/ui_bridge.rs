// src/ui_bridge.rs
// Single bridge ("linker") file between the UI (src/ui.rs) and the backend engine.

use crate::config::ModelConfig;
use crate::debug::{self, DebugEvent};
use crate::engine::{self, SimulationResult};
use crate::state::SimState;

pub fn load_config() -> ModelConfig {
    ModelConfig::default_setup()
}

pub fn run_nested_engine(config: &ModelConfig) -> SimulationResult {
    engine::run_nested_simulation(config)
}

pub fn run_preview(config: &ModelConfig) -> SimState {
    let mut state = SimState::from_config(config);
    state.step_year(config);
    for (spec, &val) in config.variables.iter().zip(state.values.iter()) {
        debug::check_float("run_preview", &spec.name, val);
    }
    state
}

// Pull any queued debug notifications (warnings, errors, crashes) for the UI popup.
pub fn drain_notifications() -> Vec<DebugEvent> {
    debug::take_all()
}

// Quick test helpers so the UI can verify the popup works for every severity level.
pub fn trigger_test_warning() {
    debug::warn("ui_bridge::test", "Sample warning: unexpected variable detected");
}

pub fn trigger_test_error() {
    debug::error("ui_bridge::test", "Sample error: simulation step failed");
}

pub fn trigger_test_nan() {
    let bad_val = f64::NAN;
    debug::check_float("ui_bridge::test", "interest_rate", bad_val);
}

pub fn trigger_test_crash() {
    let _ = std::panic::catch_unwind(|| {
        panic!("Simulated crash: division/index failure");
    });
}
