//! Bayer channels and the CFA patterns that lay them out.

/// One of the four Bayer mosaic channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Channel {
    /// Red sample.
    R,
    /// Green sample on the same row as red.
    G1,
    /// Green sample on the same row as blue.
    G2,
    /// Blue sample.
    B,
}

impl Channel {
    /// All channels in plane order.
    pub const ALL: [Self; 4] = [Self::R, Self::G1, Self::G2, Self::B];

    /// Returns the channel's index in `0..4`.
    pub const fn index(self) -> usize {
        match self {
            Self::R => 0,
            Self::G1 => 1,
            Self::G2 => 2,
            Self::B => 3,
        }
    }
}

/// Color filter array pattern of a Bayer mosaic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CfaPattern {
    /// Red, green, green, blue tile.
    Rggb,
    /// Blue, green, green, red tile.
    Bggr,
    /// Green, red, blue, green tile.
    Grbg,
    /// Green, blue, red, green tile.
    Gbrg,
}

impl CfaPattern {
    /// Returns the channel of mosaic pixel `(x, y)`.
    pub const fn channel_at(self, x: usize, y: usize) -> Channel {
        let tile = match self {
            Self::Rggb => [Channel::R, Channel::G1, Channel::G2, Channel::B],
            Self::Bggr => [Channel::B, Channel::G2, Channel::G1, Channel::R],
            Self::Grbg => [Channel::G1, Channel::R, Channel::B, Channel::G2],
            Self::Gbrg => [Channel::G2, Channel::B, Channel::R, Channel::G1],
        };
        tile[(y % 2) * 2 + (x % 2)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_index_follows_all_order() {
        for (index, channel) in Channel::ALL.into_iter().enumerate() {
            assert_eq!(channel.index(), index, "wrong index for {channel:?}");
        }
    }

    #[test]
    fn channel_at_matches_all_cfa_tiles() {
        let cases = [
            (
                CfaPattern::Rggb,
                [Channel::R, Channel::G1, Channel::G2, Channel::B],
            ),
            (
                CfaPattern::Bggr,
                [Channel::B, Channel::G2, Channel::G1, Channel::R],
            ),
            (
                CfaPattern::Grbg,
                [Channel::G1, Channel::R, Channel::B, Channel::G2],
            ),
            (
                CfaPattern::Gbrg,
                [Channel::G2, Channel::B, Channel::R, Channel::G1],
            ),
        ];

        for (pattern, tile) in cases {
            let got_tile = [
                pattern.channel_at(0, 0),
                pattern.channel_at(1, 0),
                pattern.channel_at(0, 1),
                pattern.channel_at(1, 1),
            ];
            assert_eq!(got_tile, tile, "wrong tile for {pattern:?}");
            assert_eq!(
                pattern.channel_at(3, 5),
                tile[3],
                "wrong channel at odd offset for {pattern:?}"
            );
        }
    }
}
