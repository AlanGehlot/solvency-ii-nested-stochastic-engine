// src/ui_bridge.rs
// Single bridge ("linker") file between the UI (src/ui.rs) and the backend engine.

use std::fs;

use crate::config::{ModelConfig, VarSpec};
use crate::debug::{self, DebugEvent};
use crate::engine::{self, SimulationResult};
use crate::state::SimState;

pub const CONFIG_FILE: &str = "solvency_config.txt";
pub const RESULTS_CSV: &str = "solvency_losses.csv";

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

// Add a new variable to the config (checks empty name & finite values via debug.rs).
pub fn add_variable(config: &mut ModelConfig, name: &str, initial: f64, annual_drift: f64) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        debug::warn("ui_bridge::add_variable", "Variable name cannot be empty");
        return false;
    }
    if !debug::check_float("ui_bridge::add_variable", "initial", initial)
        || !debug::check_float("ui_bridge::add_variable", "annual_drift", annual_drift)
    {
        return false;
    }
    config.variables.push(VarSpec {
        name: trimmed.to_string(),
        initial,
        annual_drift,
    });
    true
}

// Save current config to a simple human-readable file (zero external crates).
pub fn save_config(config: &ModelConfig, path: &str) -> Result<(), String> {
    let p = &config.params;
    let mut out = String::new();
    out.push_str(&format!("outer_paths={}\n", config.outer_paths));
    out.push_str(&format!("inner_paths={}\n", config.inner_paths));
    out.push_str(&format!("horizon_years={}\n", config.horizon_years));
    out.push_str(&format!("base_seed={}\n", config.base_seed));
    out.push_str(&format!("initial_assets={}\n", p.initial_assets));
    out.push_str(&format!("initial_guarantee={}\n", p.initial_guarantee));
    out.push_str(&format!("guarantee_rate={}\n", p.guarantee_rate));
    out.push_str(&format!("equity_weight={}\n", p.equity_weight));
    out.push_str(&format!("equity_vol={}\n", p.equity_vol));
    out.push_str(&format!("rate_vol={}\n", p.rate_vol));
    out.push_str(&format!("mortality_rate={}\n", p.mortality_rate));
    out.push_str(&format!("base_lapse_rate={}\n", p.base_lapse_rate));
    for v in &config.variables {
        out.push_str(&format!("var={},{},{}\n", v.name, v.initial, v.annual_drift));
    }
    fs::write(path, out).map_err(|e| {
        let msg = format!("Failed to save config to '{path}': {e}");
        debug::error("ui_bridge::save_config", &msg);
        msg
    })
}

// Load config back from the saved key-value file.
pub fn load_saved_config(path: &str) -> Result<ModelConfig, String> {
    let text = fs::read_to_string(path).map_err(|e| {
        let msg = format!("Failed to read config '{path}': {e}");
        debug::error("ui_bridge::load_saved_config", &msg);
        msg
    })?;

    let mut cfg = ModelConfig::default_setup();
    let mut loaded_vars = Vec::new();

    for line in text.lines() {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "outer_paths" => {
                if let Ok(v) = val.parse() {
                    cfg.outer_paths = v;
                }
            }
            "inner_paths" => {
                if let Ok(v) = val.parse() {
                    cfg.inner_paths = v;
                }
            }
            "horizon_years" => {
                if let Ok(v) = val.parse() {
                    cfg.horizon_years = v;
                }
            }
            "base_seed" => {
                if let Ok(v) = val.parse() {
                    cfg.base_seed = v;
                }
            }
            "initial_assets" => {
                if let Ok(v) = val.parse() {
                    cfg.params.initial_assets = v;
                }
            }
            "initial_guarantee" => {
                if let Ok(v) = val.parse() {
                    cfg.params.initial_guarantee = v;
                }
            }
            "guarantee_rate" => {
                if let Ok(v) = val.parse() {
                    cfg.params.guarantee_rate = v;
                }
            }
            "equity_weight" => {
                if let Ok(v) = val.parse() {
                    cfg.params.equity_weight = v;
                }
            }
            "equity_vol" => {
                if let Ok(v) = val.parse() {
                    cfg.params.equity_vol = v;
                }
            }
            "rate_vol" => {
                if let Ok(v) = val.parse() {
                    cfg.params.rate_vol = v;
                }
            }
            "mortality_rate" => {
                if let Ok(v) = val.parse() {
                    cfg.params.mortality_rate = v;
                }
            }
            "base_lapse_rate" => {
                if let Ok(v) = val.parse() {
                    cfg.params.base_lapse_rate = v;
                }
            }
            "var" => {
                let parts: Vec<&str> = val.split(',').collect();
                if parts.len() == 3 {
                    if let (Ok(init), Ok(drift)) = (parts[1].parse(), parts[2].parse()) {
                        loaded_vars.push(VarSpec {
                            name: parts[0].to_string(),
                            initial: init,
                            annual_drift: drift,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    if !loaded_vars.is_empty() {
        cfg.variables = loaded_vars;
    }
    Ok(cfg)
}

// Export sorted 1-year loss distribution as CSV.
pub fn export_losses_csv(result: &SimulationResult, path: &str) -> Result<(), String> {
    let mut csv = String::from("rank,loss\n");
    for (i, loss) in result.losses.iter().enumerate() {
        csv.push_str(&format!("{},{:.6}\n", i + 1, loss));
    }
    fs::write(path, csv).map_err(|e| {
        let msg = format!("Failed to export CSV '{path}': {e}");
        debug::error("ui_bridge::export_losses_csv", &msg);
        msg
    })
}

pub fn drain_notifications() -> Vec<DebugEvent> {
    debug::take_all()
}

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
