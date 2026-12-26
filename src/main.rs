// src/main.rs
// Declare our two sibling files as modules (replaces #include headers).
mod config;
mod state;

use config::ModelConfig;
use state::SimState;

fn main() {
    // 1. Frozen setup (NO `mut` -> compiler guarantees nothing can change it later!)
    let config = ModelConfig::default_setup();

    println!(
        "Initialized engine: {} outer x {} inner, {} yr horizon, {} variables\n",
        config.outer_paths,
        config.inner_paths,
        config.horizon_years,
        config.variables.len()
    );

    // 2. Outer state starts at t = 0 from `config`
    let mut outer = SimState::from_config(&config);
    outer.print(&config);

    // Step 1 year forward (Year 0 -> Year 1)
    outer.step_year(&config);
    println!("\n--- After outer 1-year step ---");
    outer.print(&config);

    // 3. Spawn an inner path by cloning the Year-1 snapshot.
    //    `outer` stays untouched so the next inner path can clone the exact same Year-1 world!
    let mut inner = outer.clone();
    for _ in 0..3 {
        // `_` means "I don't need the loop counter variable" (just like Python)
        inner.step_year(&config);
    }
    println!("\n--- Inner path 3 years ahead (Year 1 -> Year 4) ---");
    inner.print(&config);

    println!("\n--- Outer snapshot is still untouched ---");
    outer.print(&config);
}
