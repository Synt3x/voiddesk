//! Payloads carried in a [`SignedBlob`]. Each payload is postcard-encoded
//! into [`SignedBlob::payload`], and the signature covers
//! [`crate::sign::blob_bytes`] with the matching [`BlobKind`].
//!
//! Every payload has a sequence number. A verifier stores the highest one it
//! has accepted and rejects anything lower or equal, so an old (validly
//! signed) blob cannot be replayed to undo a revocation or a relay move.
//!
//! The release manifest (`BlobKind::ReleaseManifest`) is not defined here
//! yet; its format is decided together with `voiddesk-admin sign-release`.

use serde::{Deserialize, Serialize};

use crate::ids::Fingerprint;
use crate::relay::SignedBlob;
use crate::sign::{BlobKind, blob_bytes};
use crate::{PublicKey, UnixTime};

/// Revoked client keys. Signed by the operator CA, pushed to hosts as
/// [`crate::relay::RelayToHost::RevocationList`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revocations {
    pub seq: u64,
    /// Hosts treat the list as expired after this time (7 days after
    /// signing) and then only accept clients through approval or password.
    pub valid_until: UnixTime,
    pub revoked: Vec<PublicKey>,
}

/// Where the relay is and which identity it has. Signed by the root key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelayConfig {
    pub seq: u64,
    /// `host:port` entries, tried in order.
    pub addresses: Vec<String>,
    /// SHA-256 of the relay identity key that TLS must present.
    pub relay_identity: Fingerprint,
}

/// A payload type and the [`BlobKind`] its signature uses.
pub trait BlobPayload: Serialize + for<'de> Deserialize<'de> {
    const KIND: BlobKind;
}

impl BlobPayload for Revocations {
    const KIND: BlobKind = BlobKind::Revocations;
}

impl BlobPayload for RelayConfig {
    const KIND: BlobKind = BlobKind::RelayConfig;
}

impl SignedBlob {
    /// The exact bytes the signature must be checked against, when this blob
    /// is expected to hold a `T`.
    pub fn signed_bytes<T: BlobPayload>(&self) -> Vec<u8> {
        blob_bytes(T::KIND, &self.payload)
    }

    /// Decodes the payload. **Only call this after verifying the signature**
    /// over [`Self::signed_bytes`] with the right key.
    pub fn decode_verified<T: BlobPayload>(&self) -> Result<T, postcard::Error> {
        postcard::from_bytes(&self.payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Signature;

    #[test]
    fn revocations_roundtrip_and_use_their_prefix() {
        let r = Revocations {
            seq: 3,
            valid_until: 1_800_000_000,
            revoked: vec![PublicKey([4; 32])],
        };
        let blob = SignedBlob {
            payload: postcard::to_allocvec(&r).expect("encode"),
            signature: Signature([0; 64]),
        };
        assert!(
            blob.signed_bytes::<Revocations>()
                .starts_with(BlobKind::Revocations.prefix())
        );
        assert_ne!(
            blob.signed_bytes::<Revocations>(),
            blob.signed_bytes::<RelayConfig>()
        );
        assert_eq!(blob.decode_verified::<Revocations>().expect("decode"), r);
    }

    #[test]
    fn relay_config_roundtrip() {
        let c = RelayConfig {
            seq: 1,
            addresses: vec!["203.0.113.7:51981".into()],
            relay_identity: Fingerprint([0xAA; 32]),
        };
        let blob = SignedBlob {
            payload: postcard::to_allocvec(&c).expect("encode"),
            signature: Signature([0; 64]),
        };
        assert_eq!(blob.decode_verified::<RelayConfig>().expect("decode"), c);
    }
}
