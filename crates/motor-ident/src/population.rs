//! Deterministic population generation, independent of the estimator.

/// `SplitMix64`: reproducible integer random stream.
#[derive(Clone, Copy, Debug)]
pub struct Random(u64);

impl Random {
    /// Initialize from an explicit seed.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// Draw a full-width random word.
    pub fn next_word(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform factor on a 32-bit lattice in [low, high).
    pub fn factor(&mut self, low: f64, high: f64) -> f64 {
        let bytes = self.next_word().to_be_bytes();
        let word = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        low + (high - low) * (f64::from(word) / 4_294_967_296.0)
    }
}

/// Generate fixed-size populations with a caller-defined parameter schema.
#[must_use]
pub fn population<T, const N: usize>(
    seed: u64,
    mut generate: impl FnMut(&mut Random) -> T,
) -> [T; N] {
    let mut random = Random::new(seed);
    std::array::from_fn(|_| generate(&mut random))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reproducible_and_bounded() {
        let a = population::<_, 32>(7, |r| r.factor(0.7, 1.3));
        let b = population::<_, 32>(7, |r| r.factor(0.7, 1.3));
        assert_eq!(a.map(f64::to_bits), b.map(f64::to_bits));
        assert!(a.iter().all(|v| (0.7..1.3).contains(v)));
        assert!(a.windows(2).any(|w| w[0].to_bits() != w[1].to_bits()));
    }

    #[test]
    fn splitmix_reference_word() {
        assert_eq!(Random::new(0).next_word(), 0xE220_A839_7B1D_CDAF);
    }
}
