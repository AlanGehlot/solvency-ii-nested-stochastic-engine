// src/config.rs
// Holds the frozen setup created once BEFORE the simulation starts.
// In C++ terms: everything passed as `const ModelConfig&` during the run.

// `pub struct` is like a C# / C++ class with public data fields (no inheritance).
#[derive(Debug, Clone)]
pub struct VarSpec {
    pub name: String,      // owned heap string (like C++ std::string / C# string)
    pub initial: f64,      // starting value at t = 0
    pub annual_drift: f64, // simple deterministic change per year (used by preview)
}

#[derive(Debug, Clone)]
pub struct ProductParams {
    pub initial_assets: f64,
    pub initial_guarantee: f64,
    pub guarantee_rate: f64,
    pub equity_weight: f64,
    pub equity_risk_premium: f64,
    pub equity_vol: f64,
    pub rate_kappa: f64,
    pub rate_theta_rw: f64,
    pub rate_theta_rn: f64,
    pub rate_vol: f64,
    pub rate_equity_corr: f64,
    pub mortality_rate: f64,
    pub base_lapse_rate: f64,
}

impl ProductParams {
    pub fn default_life_savings() -> Self {
        Self {
            initial_assets: 120_000.0,
            initial_guarantee: 100_000.0,
            guarantee_rate: 0.02,      // 2.0% guaranteed annual return
            equity_weight: 0.40,       // 40% equity, 60% bonds/cash
            equity_risk_premium: 0.04, // 4.0% real-world equity premium
            equity_vol: 0.18,          // 18% annual equity volatility
            rate_kappa: 0.15,          // speed of interest-rate mean reversion
            rate_theta_rw: 0.035,      // real-world long-run short rate
            rate_theta_rn: 0.030,      // risk-neutral long-run short rate
            rate_vol: 0.010,           // 1.0% annual rate volatility
            rate_equity_corr: 0.20,    // mild positive rate-equity correlation
            mortality_rate: 0.005,     // 0.5% annual mortality
            base_lapse_rate: 0.03,     // 3.0% annual base surrender
        }
    }
}

#[derive(Debug, Clone)]
pub struct ModelConfig {
    pub outer_paths: usize, // usize = unsigned integer for counts/indices (like size_t)
    pub inner_paths: usize,
    pub horizon_years: usize,
    pub base_seed: u64,
    pub variables: Vec<VarSpec>, // Vec<T> = C++ std::vector<T> / C# List<T> / Python list
    pub params: ProductParams,
}

// `impl ModelConfig` attaches methods to the struct.
impl ModelConfig {
    pub fn default_setup() -> Self {
        Self {
            outer_paths: 500,
            inner_paths: 200,
            horizon_years: 20,
            base_seed: 42,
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
            params: ProductParams::default_life_savings(),
        }
    }

    pub fn initial_values(&self) -> Vec<f64> {
        self.variables.iter().map(|v| v.initial).collect()
    }
}
