// src/rng.rs
// Deterministic, zero-dependency random number generator (SplitMix64 + Box-Muller).
// Same seed -> exact same sequence every run, even across parallel threads.

use std::f64::consts::TAU; // 2 * PI

use crate::debug;

#[allow(dead_code)]
pub struct Rng {
    state: u64,
}

#[allow(dead_code)]
impl Rng {
    // Step 1: Create a generator from any seed.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    // Derive an independent, reproducible stream for a specific (outer_id, inner_id) path.
    pub fn for_path(base_seed: u64, outer_id: usize, inner_id: usize) -> Self {
        let mut mixer = Self::new(base_seed);
        let s1 = mixer.next_u64() ^ (outer_id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let s2 = s1 ^ (inner_id as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        Self::new(s2)
    }

    // Step 1: SplitMix64 scrambled integer generator.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    // Step 2: Uniform float in (0.0, 1.0) — strictly > 0 so ln(u1) can never be -Inf.
    pub fn next_f64(&mut self) -> f64 {
        let bits = (self.next_u64() >> 11) as f64;
        let u = (bits + 0.5) * (1.0 / (1u64 << 53) as f64);
        u.clamp(f64::MIN_POSITIVE, 1.0 - f64::EPSILON)
    }

    // Step 3: Standard normal draw Z ~ N(0, 1) using the Box-Muller transform.
    pub fn next_normal(&mut self) -> f64 {
        let u1 = self.next_f64();
        let u2 = self.next_f64();
        let z = (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos();
        debug::check_float("rng::next_normal", "z", z);
        z
    }
}
