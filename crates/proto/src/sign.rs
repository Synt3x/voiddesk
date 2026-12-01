//! The exact bytes each signature covers.
//!
//! Every signed thing gets its own prefix (domain separation), so a signature
//! made for one purpose can never be replayed as another, e.g. a revocation
//! list signature presented as a release manifest. Signers (admin, client)
//! and verifiers (relay, host) must both use these functions.

use serde::Serialize;

use crate::ids::{ClientId, DeviceName, Fingerprint, HostId};
use crate::relay::{ClientCert, Role};
use crate::{PublicKey, UnixTime};

pub const CLIENT_CERT: &[u8] = b"voiddesk-client-cert-v1";
pub const HOST_KEY_APPROVAL: &[u8] = b"voiddesk-host-key-approval-v1";
pub const RELAY_CHALLENGE: &[u8] = b"voiddesk-relay-challenge-v1";

/// What a [`crate::relay::SignedBlob`] contains. Each kind has its own prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlobKind {
    /// Revoked client keys + sequence number + valid-until. Signed by the operator CA.
    Revocations,
    /// Relay addresses + relay identity. Signed by the root key.
    RelayConfig,
    /// Host release: product, arch, version, sha256, min version. Signed by the root key.
    ReleaseManifest,
}

impl BlobKind {
    pub fn prefix(self) -> &'static [u8] {
        match self {
            Self::Revocations => b"voiddesk-revocations-v1",
            Self::RelayConfig => b"voiddesk-relay-config-v1",
            Self::ReleaseManifest => b"voiddesk-release-manifest-v1",
        }
    }
}

fn prefixed<T: Serialize>(prefix: &[u8], body: &T) -> Vec<u8> {
    // Encoding a plain struct of fixed/owned fields into a Vec cannot fail.
    let mut out = prefix.to_vec();
    out = postcard::to_extend(body, out).unwrap_or_else(|_| unreachable!("postcard to Vec"));
    out
}

#[derive(Serialize)]
struct CertBody<'a> {
    client_id: ClientId,
    client_key: &'a PublicKey,
    device_name: &'a DeviceName,
    role: Role,
    not_after: UnixTime,
}

impl ClientCert {
    /// Bytes the operator CA signs: prefix + every field except the signature.
    pub fn signed_bytes(&self) -> Vec<u8> {
        prefixed(
            CLIENT_CERT,
            &CertBody {
                client_id: self.client_id,
                client_key: &self.client_key,
                device_name: &self.device_name,
                role: self.role,
                not_after: self.not_after,
            },
        )
    }
}

/// Bytes signed when Robin approves a new host after comparing its code.
pub fn host_key_approval_bytes(host: HostId, host_key: &PublicKey) -> Vec<u8> {
    prefixed(HOST_KEY_APPROVAL, &(host, host_key))
}

/// Bytes a client or host signs to answer [`crate::relay::ServerHello`].
///
/// `relay_identity` is the fingerprint of the relay identity key that the TLS
/// connection actually presented (the pinned key). Binding it in means a
/// signature made for one relay cannot be forwarded to another relay by
/// someone sitting in between.
pub fn challenge_bytes(challenge: &[u8; 32], relay_identity: &Fingerprint) -> Vec<u8> {
    prefixed(RELAY_CHALLENGE, &(challenge, relay_identity))
}

/// Bytes signed for a blob of the given kind.
pub fn blob_bytes(kind: BlobKind, payload: &[u8]) -> Vec<u8> {
    let mut out = kind.prefix().to_vec();
    out.extend_from_slice(payload);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Signature;

    fn cert(role: Role) -> ClientCert {
        ClientCert {
            client_id: ClientId::new(731_004_556).expect("id"),
            client_key: PublicKey([7; 32]),
            device_name: "ROBIN-DESKTOP".parse().expect("name"),
            role,
            not_after: 1_800_000_000,
            signature: Signature([0; 64]),
        }
    }

    #[test]
    fn cert_bytes_ignore_signature_but_cover_role() {
        let a = cert(Role::Admin);
        let mut b = a.clone();
        b.signature = Signature([9; 64]);
        assert_eq!(a.signed_bytes(), b.signed_bytes());
        assert_ne!(a.signed_bytes(), cert(Role::Helper).signed_bytes());
        assert!(a.signed_bytes().starts_with(CLIENT_CERT));
    }

    #[test]
    fn challenge_is_bound_to_relay_identity() {
        let c = [5u8; 32];
        let a = challenge_bytes(&c, &Fingerprint([1; 32]));
        let b = challenge_bytes(&c, &Fingerprint([2; 32]));
        assert_ne!(a, b);
        assert!(a.starts_with(RELAY_CHALLENGE));
    }

    #[test]
    fn prefixes_are_prefix_free() {
        // No prefix may be the start of another, or two different kinds
        // could produce the same signed bytes.
        let all: Vec<&[u8]> = vec![
            CLIENT_CERT,
            HOST_KEY_APPROVAL,
            RELAY_CHALLENGE,
            BlobKind::Revocations.prefix(),
            BlobKind::RelayConfig.prefix(),
            BlobKind::ReleaseManifest.prefix(),
        ];
        for (i, x) in all.iter().enumerate() {
            for (j, y) in all.iter().enumerate() {
                if i != j {
                    assert!(
                        !y.starts_with(x),
                        "{} is a prefix of {}",
                        String::from_utf8_lossy(x),
                        String::from_utf8_lossy(y)
                    );
                }
            }
        }
    }

    #[test]
    fn blob_kinds_never_share_bytes() {
        let p = b"same payload";
        let all = [
            BlobKind::Revocations,
            BlobKind::RelayConfig,
            BlobKind::ReleaseManifest,
        ];
        for x in all {
            for y in all {
                if x != y {
                    assert_ne!(blob_bytes(x, p), blob_bytes(y, p));
                }
            }
        }
    }
}
