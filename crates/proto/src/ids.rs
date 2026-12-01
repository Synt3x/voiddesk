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

/// Error when a device name is empty, too long or contains characters that
/// could make it look like another name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidDeviceName {
    #[error("a device name cannot be empty")]
    Empty,
    #[error("a device name has at most {max} characters", max = DeviceName::MAX_CHARS)]
    TooLong,
    #[error("a device name cannot contain control, invisible or text-direction characters")]
    ForbiddenChar,
}

/// Name of a PC or client as shown in lists and requests, e.g. `MAMMA-LAPTOP`.
///
/// Names come from peers and are shown to people who make trust decisions,
/// so they are validated on decode: 1 to [`Self::MAX_CHARS`] characters, no
/// leading or trailing whitespace, and none of the control, zero-width or
/// bidi characters that could disguise one name as another.
/// On the wire it is a plain postcard string.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct DeviceName(String);

impl DeviceName {
    pub const MAX_CHARS: usize = 64;

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn forbidden(c: char) -> bool {
        c.is_control()
            || matches!(
                c,
                '\u{200B}'..='\u{200F}'     // zero-width, LRM, RLM
                | '\u{202A}'..='\u{202E}'   // bidi embedding/override
                | '\u{2060}'..='\u{2064}'   // word joiner, invisible operators
                | '\u{2066}'..='\u{2069}'   // bidi isolates
                | '\u{061C}'                // Arabic letter mark
                | '\u{FEFF}'                // BOM / zero-width no-break space
            )
    }
}

impl TryFrom<String> for DeviceName {
    type Error = InvalidDeviceName;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        if s.trim().is_empty() {
            return Err(InvalidDeviceName::Empty);
        }
        if s.chars().count() > Self::MAX_CHARS {
            return Err(InvalidDeviceName::TooLong);
        }
        if s.trim() != s || s.chars().any(Self::forbidden) {
            return Err(InvalidDeviceName::ForbiddenChar);
        }
        Ok(Self(s))
    }
}

impl FromStr for DeviceName {
    type Err = InvalidDeviceName;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s.to_owned())
    }
}

impl From<DeviceName> for String {
    fn from(n: DeviceName) -> Self {
        n.0
    }
}

impl fmt::Display for DeviceName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_name_accepts_normal_names() {
        for ok in ["MAMMA-LAPTOP", "Pappas dator", "Köksdatorn", "PC 2"] {
            assert!(ok.parse::<DeviceName>().is_ok(), "{ok}");
        }
    }

    #[test]
    fn device_name_rejects_spoofing_and_junk() {
        assert_eq!("".parse::<DeviceName>(), Err(InvalidDeviceName::Empty));
        assert_eq!("   ".parse::<DeviceName>(), Err(InvalidDeviceName::Empty));
        assert_eq!(
            " PC".parse::<DeviceName>(),
            Err(InvalidDeviceName::ForbiddenChar)
        );
        assert_eq!(
            "A".repeat(65).parse::<DeviceName>(),
            Err(InvalidDeviceName::TooLong)
        );
        // Right-to-left override: "MAMMA-\u{202E}POTPAL" renders as MAMMA-LAPTOP.
        assert_eq!(
            "MAMMA-\u{202E}POTPAL".parse::<DeviceName>(),
            Err(InvalidDeviceName::ForbiddenChar)
        );
        assert_eq!(
            "PC\u{200B}".parse::<DeviceName>(),
            Err(InvalidDeviceName::ForbiddenChar)
        );
        assert_eq!(
            "PC\n2".parse::<DeviceName>(),
            Err(InvalidDeviceName::ForbiddenChar)
        );
    }

    #[test]
    fn device_name_is_validated_when_decoded() {
        let bad = postcard::to_allocvec("evil\u{202E}name").expect("encode");
        assert!(postcard::from_bytes::<DeviceName>(&bad).is_err());
        let good = postcard::to_allocvec("MAMMA-LAPTOP").expect("encode");
        let name: DeviceName = postcard::from_bytes(&good).expect("decode");
        assert_eq!(name.as_str(), "MAMMA-LAPTOP");
    }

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
