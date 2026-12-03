//! The game's random numbers (law L16: the same seed gives the same game on every build).
//!
//! Only the ChaCha8 stream is borrowed from a library. Turning a `u64` seed into the stream's
//! key, picking a number below `n`, and shuffling are written here, in fixed-width integer
//! arithmetic, so no library update and no pointer width can change a replay.

use rand_chacha::ChaCha8Rng;
use rand_core::{Rng, SeedableRng};
use std::array;

/// The next output of SplitMix64 (Steele, Lea and Flood, 2014), a fixed 64-bit mixing function.
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A ChaCha8 stream whose 256-bit key is four SplitMix64 outputs, little-endian.
pub(crate) fn seeded(seed: u64) -> ChaCha8Rng {
    let mut mix = seed;
    let words: [u64; 4] = array::from_fn(|_| splitmix64(&mut mix));
    let mut key = [0u8; 32];
    for (i, word) in words.iter().enumerate() {
        key[i * 8..(i + 1) * 8].copy_from_slice(&word.to_le_bytes());
    }
    ChaCha8Rng::from_seed(key)
}

/// A uniform number in `0..n`. `n` must be at least 1.
///
/// Outputs below `2^32 mod n` are thrown away. The rest split into whole runs of `n`, so every
/// result is equally likely.
pub(crate) fn below(rng: &mut impl Rng, n: u32) -> u32 {
    assert!(n > 0, "below(0) has no answer");
    let too_low = n.wrapping_neg() % n;
    loop {
        let x = rng.next_u32();
        if x >= too_low {
            return x % n;
        }
    }
}

/// A uniform index into a collection of `len` items. `len` must be between 1 and `u32::MAX`.
pub(crate) fn index_below(rng: &mut impl Rng, len: usize) -> usize {
    let len = u32::try_from(len).expect("collections here hold far fewer than 2^32 items");
    below(rng, len) as usize
}

/// Fisher-Yates: a uniformly random order of `items`.
pub(crate) fn shuffle<T>(rng: &mut impl Rng, items: &mut [T]) {
    for end in (1..items.len()).rev() {
        let pick = index_below(rng, end + 1);
        items.swap(end, pick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::convert::Infallible;

    /// Plays back a fixed list of `u32` outputs.
    struct Script<'a>(&'a [u32]);

    impl rand_core::TryRng for Script<'_> {
        type Error = Infallible;
        fn try_next_u32(&mut self) -> Result<u32, Infallible> {
            let (first, rest) = self.0.split_first().expect("the script ran out");
            self.0 = rest;
            Ok(*first)
        }
        fn try_next_u64(&mut self) -> Result<u64, Infallible> {
            unreachable!("the game only draws u32 values")
        }
        fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Infallible> {
            unreachable!("the game only draws u32 values")
        }
    }

    #[test]
    fn splitmix64_matches_the_published_outputs_for_seed_0() {
        let mut state = 0;
        assert_eq!(splitmix64(&mut state), 0xE220_A839_7B1D_CDAF);
        assert_eq!(splitmix64(&mut state), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(splitmix64(&mut state), 0x06C4_5D18_8009_454F);
    }

    #[test]
    fn below_discards_the_biased_low_outputs() {
        // 2^32 mod 3 is 1, so an output of 0 would make 0 one draw more likely than 2.
        assert_eq!(below(&mut Script(&[0, 5]), 3), 2);
        // 2^32 mod 6 is 4: outputs 0 to 3 are discarded, 4 is kept.
        assert_eq!(below(&mut Script(&[0, 3, 4]), 6), 4);
    }

    #[test]
    fn below_keeps_every_output_when_n_divides_2_to_the_32() {
        assert_eq!(below(&mut Script(&[0]), 4), 0);
        assert_eq!(below(&mut Script(&[u32::MAX]), 4), 3);
        assert_eq!(below(&mut Script(&[u32::MAX]), 1), 0);
    }

    #[test]
    fn shuffle_reaches_every_order_of_3() {
        let mut rng = seeded(0);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..200 {
            let mut items = [0, 1, 2];
            shuffle(&mut rng, &mut items);
            seen.insert(items);
        }
        assert_eq!(seen.len(), 6);
    }
}
