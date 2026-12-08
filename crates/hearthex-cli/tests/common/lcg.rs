//! A tiny deterministic generator for tests (a linear congruential generator), so failures replay.
//! The same one `hearthex-core` uses in its tests, copied because test helpers cannot be shared
//! between crates.
//!
//! Declared with `#[path = "common/lcg.rs"] mod lcg;`.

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
