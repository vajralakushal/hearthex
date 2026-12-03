//! A tiny deterministic generator for tests (a linear congruential generator), so failures replay.
//! It is not the engine's generator and shares no code with it.
//!
//! Declared with `#[path = "common/lcg.rs"] mod lcg;`. Each test file declares only the helper
//! files it fully uses, because an unused helper is a dead-code warning in that test binary.

pub struct Lcg(pub u64);

impl Lcg {
    /// A number in `0..n`.
    pub fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}
