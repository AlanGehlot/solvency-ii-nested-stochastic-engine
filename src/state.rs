// src/state.rs
// Minimal mutable state for a single simulation path.
// Notice: NO hardcoded variable names or starting numbers live here!
// The shape comes entirely from `ModelConfig` at initialization.

use crate::config::ModelConfig; // `crate::` means "from the root of this project"

#[derive(Debug, Clone)]
pub struct SimState {
    pub year: usize,
    pub values: Vec<f64>, // fixed length once created; index i matches config.variables[i]
}

impl SimState {
    // Takes `config: &ModelConfig` -> read-only reference (C++: `const ModelConfig&`).
    // Why borrow with `&`? So we don't copy the whole config or steal ownership of it.
    pub fn from_config(config: &ModelConfig) -> Self {
        Self {
            year: 0,
            values: config.initial_values(),
        }
    }

    // `&mut self` = mutable borrow of self (we ARE allowed to edit `self.year` and `self.values`).
    // `config: &ModelConfig` = read-only borrow (compiler forbids editing `config` here).
    pub fn step_year(&mut self, config: &ModelConfig) {
        self.year += 1;

        // `0..self.values.len()` is a range (Python: `range(len(self.values))`).
        for i in 0..self.values.len() {
            self.values[i] += config.variables[i].annual_drift;
        }
    }

    pub fn print(&self, config: &ModelConfig) {
        println!("Year {}:", self.year);
        for (spec, value) in config.variables.iter().zip(self.values.iter()) {
            // `{:.4}` formats a float to 4 decimal places (like Python f"{value:.4f}").
            println!("  {:<15} = {:.4}", spec.name, value);
        }
    }
}
