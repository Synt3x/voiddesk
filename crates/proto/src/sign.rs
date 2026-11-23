//! The exact bytes each signature covers.
//!
//! Every signed thing gets its own prefix (domain separation), so a signature
//! made for one purpose can never be replayed as another, e.g. a revocation
//! list signature presented as a release manifest. Signers (admin, client)
//! and verifiers (relay, host) must both use these functions.

use serde::Serialize;

use crate::ids::ClientId;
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
    device_name: &'a str,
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
pub fn host_key_approval_bytes(host: crate::ids::HostId, host_key: &PublicKey) -> Vec<u8> {
    prefixed(HOST_KEY_APPROVAL, &(host, host_key))
}

/// Bytes a client or host signs to answer [`crate::relay::ServerHello`].
pub fn challenge_bytes(challenge: &[u8; 32]) -> Vec<u8> {
    prefixed(RELAY_CHALLENGE, challenge)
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
            client_key: [7; 32],
            device_name: "ROBIN-DESKTOP".into(),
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
    fn blob_kinds_never_share_bytes() {
        let p = b"same payload";
        let all = [BlobKind::Revocations, BlobKind::RelayConfig, BlobKind::ReleaseManifest];
        for x in all {
            for y in all {
                if x != y {
                    assert_ne!(blob_bytes(x, p), blob_bytes(y, p));
                }
            }
        }
    }
}
