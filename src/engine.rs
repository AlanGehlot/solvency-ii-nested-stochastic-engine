// src/engine.rs
// Solvency II Nested Stochastic Engine core.
//
// Outer loop (t = 0 -> 1):  Real-world scenarios (includes equity risk premium & rate drift).
// Inner loop (t = 1 -> T):  Risk-neutral scenarios (grows at risk-free rate) to price BEL(t = 1).
// Output:                   BEL(t=0), Own Funds(t=0), 1-in-200 year SCR (99.5% VaR), Solvency Ratio.

use std::time::Instant;

use crate::config::ModelConfig;
use crate::debug;
use crate::rng::Rng;

#[derive(Debug, Clone)]
pub struct SimulationResult {
    pub outer_paths: usize,
    pub inner_paths: usize,
    pub horizon_years: usize,
    pub assets_t0: f64,
    pub bel_t0: f64,
    pub own_funds_t0: f64,
    pub mean_bel_t1: f64,
    pub mean_own_funds_t1: f64,
    pub scr_99_5: f64,
    pub solvency_ratio: f64,
    pub worst_loss: f64,
    pub worst_outer_id: usize,
    pub elapsed_ms: u128,
}

#[derive(Debug, Clone, Copy)]
struct WorldSnapshot {
    rate: f64,
    stock: f64,
    fund_value: f64,
    guaranteed_balance: f64,
    policies_left: f64,
}

// Compute correlated normal pair (z_rate, z_stock) with correlation `rho`.
fn correlated_normals(rng: &mut Rng, rho: f64) -> (f64, f64) {
    let z1 = rng.next_normal();
    let z2 = rng.next_normal();
    let rho_clamped = rho.clamp(-0.999, 0.999);
    let z_stock = rho_clamped * z1 + (1.0 - rho_clamped * rho_clamped).sqrt() * z2;
    (z1, z_stock)
}

// Evolve one step of the economy & policy portfolio.
// `risk_neutral = false` -> outer Year-1 real-world step.
// `risk_neutral = true`  -> inner risk-neutral step (returns discounted outflow for that year).
fn step_world(
    snap: &mut WorldSnapshot,
    config: &ModelConfig,
    rng: &mut Rng,
    risk_neutral: bool,
) -> f64 {
    let p = &config.params;
    let (z_r, z_s) = correlated_normals(rng, p.rate_equity_corr);

    let r_prev = snap.rate;
    let theta = if risk_neutral {
        p.rate_theta_rn
    } else {
        p.rate_theta_rw
    };

    // Vasicek short-rate step (dt = 1 year)
    let r_next = (r_prev + p.rate_kappa * (theta - r_prev) + p.rate_vol * z_r).clamp(-0.05, 0.25);

    // Equity GBM step: risk-neutral uses r_prev; real-world adds equity risk premium.
    let eq_drift = if risk_neutral {
        r_prev
    } else {
        r_prev + p.equity_risk_premium
    };
    let eq_return_factor = ((eq_drift - 0.5 * p.equity_vol * p.equity_vol) + p.equity_vol * z_s)
        .exp()
        .clamp(0.1, 4.0);
    let s_next = snap.stock * eq_return_factor;

    // Backing fund return: mix of equity and risk-free bond/cash
    let bond_return = 1.0 + r_prev;
    let portfolio_return = p.equity_weight * eq_return_factor + (1.0 - p.equity_weight) * bond_return;
    let fund_before_outflow = snap.fund_value * portfolio_return;

    // Guaranteed balance compounds at guarantee rate (+ simple bonus share of excess return)
    let excess = (portfolio_return - 1.0 - p.guarantee_rate).max(0.0);
    let bonus = 0.5 * excess;
    let guar_before_outflow = snap.guaranteed_balance * (1.0 + p.guarantee_rate + bonus);

    // Dynamic lapse: if market rates exceed guarantee + 1%, more customers surrender
    let rate_gap = (r_next - p.guarantee_rate - 0.01).max(0.0);
    let dynamic_lapse = (rate_gap * 1.5).min(0.25);
    let total_exit = (p.mortality_rate + p.base_lapse_rate + dynamic_lapse).clamp(0.0, 0.5);

    // Payout to exiting policyholders is max(fund share, guaranteed share)
    let payout_per_share = fund_before_outflow.max(guar_before_outflow);
    let outflow = payout_per_share * total_exit;

    snap.rate = r_next;
    snap.stock = s_next;
    snap.fund_value = (fund_before_outflow * (1.0 - total_exit)).max(0.0);
    snap.guaranteed_balance = (guar_before_outflow * (1.0 - total_exit)).max(0.0);
    snap.policies_left *= 1.0 - total_exit;

    outflow
}

// Price Best Estimate Liability (BEL) from `start` over `remaining_years` using risk-neutral paths.
fn price_bel_risk_neutral(
    start: WorldSnapshot,
    config: &ModelConfig,
    outer_id: usize,
    remaining_years: usize,
) -> f64 {
    if config.inner_paths == 0 || remaining_years == 0 {
        return start.guaranteed_balance.max(start.fund_value);
    }

    let mut sum_pv = 0.0;

    for inner_id in 0..config.inner_paths {
        let mut rng = Rng::for_path(config.base_seed, outer_id, inner_id);
        let mut snap = start;
        let mut df = 1.0;
        let mut pv = 0.0;

        for _ in 0..remaining_years {
            let outflow = step_world(&mut snap, config, &mut rng, true);
            df /= (1.0 + snap.rate).max(0.5);
            pv += outflow * df;
        }

        // Maturity payout of remaining policies at horizon
        let maturity_payout = snap.fund_value.max(snap.guaranteed_balance);
        pv += maturity_payout * df;

        sum_pv += pv;
    }

    sum_pv / config.inner_paths as f64
}

pub fn run_nested_simulation(config: &ModelConfig) -> SimulationResult {
    let start_time = Instant::now();

    if config.outer_paths < 200 {
        debug::warn(
            "engine::run",
            format!(
                "outer_paths is {} (< 200); 99.5% VaR (1-in-200) will be noisy",
                config.outer_paths
            ),
        );
    }

    let p = &config.params;
    let t0 = WorldSnapshot {
        rate: config.variables.first().map(|v| v.initial).unwrap_or(0.03),
        stock: config.variables.get(1).map(|v| v.initial).unwrap_or(100.0),
        fund_value: p.initial_assets,
        guaranteed_balance: p.initial_guarantee,
        policies_left: config.variables.get(2).map(|v| v.initial).unwrap_or(1000.0),
    };

    // Baseline BEL and Own Funds at t = 0
    let bel_t0 = price_bel_risk_neutral(t0, config, usize::MAX, config.horizon_years);
    let own_funds_t0 = t0.fund_value - bel_t0;
    debug::check_float("engine::t0", "bel_t0", bel_t0);
    debug::check_float("engine::t0", "own_funds_t0", own_funds_t0);

    let remaining_after_y1 = config.horizon_years.saturating_sub(1);
    let mut losses = Vec::with_capacity(config.outer_paths);
    let mut sum_bel_t1 = 0.0;
    let mut sum_of_t1 = 0.0;
    let mut worst_loss = f64::NEG_INFINITY;
    let mut worst_outer_id = 0;

    // Outer loop: real-world Year-1 scenarios
    for outer_id in 0..config.outer_paths {
        let mut outer_rng = Rng::for_path(config.base_seed ^ 0xA5A5_A5A5_A5A5_A5A5, outer_id, 0);
        let mut y1 = t0;
        let _y1_outflow = step_world(&mut y1, config, &mut outer_rng, false);

        // Inner loop: risk-neutral pricing of remaining liabilities at Year 1
        let bel_t1 = price_bel_risk_neutral(y1, config, outer_id, remaining_after_y1);
        let own_funds_t1 = y1.fund_value - bel_t1;
        let loss = own_funds_t0 - own_funds_t1;

        sum_bel_t1 += bel_t1;
        sum_of_t1 += own_funds_t1;
        losses.push(loss);

        if loss > worst_loss {
            worst_loss = loss;
            worst_outer_id = outer_id;
        }
    }

    let n = config.outer_paths.max(1) as f64;
    let mean_bel_t1 = sum_bel_t1 / n;
    let mean_own_funds_t1 = sum_of_t1 / n;

    // Sort losses ascending and pick 99.5th percentile (1-in-200 year loss)
    losses.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx_995 = ((losses.len().saturating_sub(1)) as f64 * 0.995).round() as usize;
    let scr_99_5 = losses.get(idx_995).copied().unwrap_or(0.0).max(0.0);
    let solvency_ratio = if scr_99_5 > 0.0 {
        own_funds_t0 / scr_99_5
    } else {
        f64::INFINITY
    };

    debug::check_float("engine::result", "scr_99_5", scr_99_5);
    if solvency_ratio.is_finite() && solvency_ratio < 1.0 {
        debug::warn(
            "engine::solvency",
            format!(
                "Solvency Ratio is {:.1}% (< 100%) — under-capitalized for 1-in-200 event",
                solvency_ratio * 100.0
            ),
        );
    }

    SimulationResult {
        outer_paths: config.outer_paths,
        inner_paths: config.inner_paths,
        horizon_years: config.horizon_years,
        assets_t0: t0.fund_value,
        bel_t0,
        own_funds_t0,
        mean_bel_t1,
        mean_own_funds_t1,
        scr_99_5,
        solvency_ratio,
        worst_loss,
        worst_outer_id,
        elapsed_ms: start_time.elapsed().as_millis(),
    }
}
