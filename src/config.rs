// src/config.rs
// Holds the frozen setup created once BEFORE the simulation starts.
// In C++ terms: everything passed as `const ModelConfig&` during the run.

// `pub struct` is like a C# / C++ class with public data fields (no inheritance).
#[derive(Debug, Clone)]
pub struct VarSpec {
    pub name: String,      // owned heap string (like C++ std::string / C# string)
    pub initial: f64,      // starting value at t = 0
    pub annual_drift: f64, // simple deterministic change per year (we'll add randomness next)
}

#[derive(Debug, Clone)]
pub struct ModelConfig {
    pub outer_paths: usize,     // usize = unsigned integer for counts/indices (like size_t)
    pub inner_paths: usize,
    pub horizon_years: usize,
    pub variables: Vec<VarSpec>, // Vec<T> = C++ std::vector<T> / C# List<T> / Python list
}

// `impl ModelConfig` attaches methods to the struct (C++ / C# puts methods inside the class body;
// Rust separates data (`struct`) from behavior (`impl`)).
impl ModelConfig {
    // Associated function (no `self`) — like a `static` factory method in C# / C++.
    // Notice: no `return` keyword and no `;` on the last line — Rust returns the last expression.
    pub fn default_setup() -> Self {
        Self {
            outer_paths: 1_000,
            inner_paths: 1_000,
            horizon_years: 30,
            variables: vec![
                VarSpec {
                    name: String::from("interest_rate"),
                    initial: 0.03,
                    annual_drift: 0.001,
                },
                VarSpec {
                    name: String::from("stock_price"),
                    initial: 100.0,
                    annual_drift: 5.0,
                },
                VarSpec {
                    name: String::from("policies_left"),
                    initial: 1000.0,
                    annual_drift: -10.0,
                },
            ],
        }
    }

    // `&self` = read-only borrow of this config (like `const` method in C++).
    // `.iter().map(...).collect()` is like Python `[v.initial for v in self.variables]`
    // or C# `variables.Select(v => v.Initial).ToList()`.
    pub fn initial_values(&self) -> Vec<f64> {
        self.variables.iter().map(|v| v.initial).collect()
    }
}
