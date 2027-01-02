//! Denoising strength shared by the denoisers.

/// Denoising strength from 0 (off) to 100 (strongest).
///
/// Each denoiser documents how its percentage maps to its filter; 0 always
/// leaves the input unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Strength(pub(crate) u8);

/// An error returned when a denoising strength is above 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("strength {value} is outside 0..=100")]
pub struct StrengthError {
    value: u8,
}

impl Strength {
    /// Creates a strength from a percentage in `0..=100`.
    ///
    /// # Errors
    ///
    /// Returns [`StrengthError`] if `percent` is above 100.
    pub fn new(percent: u8) -> Result<Self, StrengthError> {
        if percent > 100 {
            return Err(StrengthError { value: percent });
        }
        Ok(Self(percent))
    }

    /// Returns the percentage in `0..=100`.
    pub fn percent(self) -> u8 {
        self.0
    }
}

impl std::fmt::Display for Strength {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.percent())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strength_rejects_percent_above_100() {
        let error = Strength::new(101).expect_err("101 is outside 0..=100");
        assert_eq!(error.to_string(), "strength 101 is outside 0..=100");
        assert_eq!(Strength::new(0).expect("zero is valid").percent(), 0);
        assert_eq!(Strength::new(100).expect("100 is valid").percent(), 100);
    }
}
