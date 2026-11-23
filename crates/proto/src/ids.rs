//! IDs and fingerprints in the format users see: `482 193 077`, `3F9A 21C0`.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Error when parsing a 9-digit ID typed by a user.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("an ID has exactly 9 digits, for example 482 193 077")]
pub struct InvalidId;

macro_rules! nine_digit_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub struct $name(u32);

        impl $name {
            pub const MIN: u32 = 100_000_000;
            pub const MAX: u32 = 999_999_999;

            /// Returns `None` unless `n` has exactly 9 digits.
            pub fn new(n: u32) -> Option<Self> {
                (Self::MIN..=Self::MAX).contains(&n).then_some(Self(n))
            }

            pub fn get(self) -> u32 {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let n = self.0;
                write!(f, "{:03} {:03} {:03}", n / 1_000_000, (n / 1_000) % 1_000, n % 1_000)
            }
        }

        impl FromStr for $name {
            type Err = InvalidId;

            /// Accepts digits with optional spaces or dashes: `482 193 077`, `482-193-077`.
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let digits: String = s.chars().filter(|c| !matches!(c, ' ' | '-')).collect();
                if digits.len() != 9 || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(InvalidId);
                }
                digits.parse::<u32>().ok().and_then(Self::new).ok_or(InvalidId)
            }
        }
    };
}

nine_digit_id!(
    /// ID of a host (a family member's PC).
    HostId
);
nine_digit_id!(
    /// ID of an operator client (Robin's app). A host adds a client by this ID.
    ClientId
);

/// SHA-256 fingerprint of a public key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Fingerprint(pub [u8; 32]);

impl Fingerprint {
    /// Short form shown in lists: first 4 bytes, `3F9A 21C0`.
    ///
    /// **Display only.** 32 bits is far too few to verify identity. Trust
    /// decisions always use the full fingerprint or the 6-character code
    /// comparison (docs/security.md).
    pub fn short(&self) -> String {
        let b = &self.0;
        format!("{:02X}{:02X} {:02X}{:02X}", b[0], b[1], b[2], b[3])
    }
}

impl fmt::Display for Fingerprint {
    /// Full form, groups of 4 hex digits.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, pair) in self.0.chunks(2).enumerate() {
            if i > 0 {
                f.write_str(" ")?;
            }
            write!(f, "{:02X}{:02X}", pair[0], pair[1])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_formats_in_groups_of_three() {
        let id = HostId::new(482_193_077).expect("valid");
        assert_eq!(id.to_string(), "482 193 077");
        let id = ClientId::new(100_000_005).expect("valid");
        assert_eq!(id.to_string(), "100 000 005");
    }

    #[test]
    fn id_parses_user_input() {
        assert_eq!("482 193 077".parse::<HostId>(), Ok(HostId(482_193_077)));
        assert_eq!("482-193-077".parse::<HostId>(), Ok(HostId(482_193_077)));
        assert_eq!("482193077".parse::<HostId>(), Ok(HostId(482_193_077)));
    }

    #[test]
    fn id_rejects_wrong_length_and_letters() {
        assert_eq!("48219307".parse::<HostId>(), Err(InvalidId));
        assert_eq!("4821930770".parse::<HostId>(), Err(InvalidId));
        assert_eq!("48219307a".parse::<HostId>(), Err(InvalidId));
        assert_eq!("012 345 678".parse::<HostId>(), Err(InvalidId));
        assert!(HostId::new(99_999_999).is_none());
    }

    #[test]
    fn fingerprint_short_and_full() {
        let mut b = [0u8; 32];
        b[..4].copy_from_slice(&[0x3F, 0x9A, 0x21, 0xC0]);
        let fp = Fingerprint(b);
        assert_eq!(fp.short(), "3F9A 21C0");
        assert!(fp.to_string().starts_with("3F9A 21C0 0000"));
        assert_eq!(fp.to_string().split(' ').count(), 16);
    }
}
