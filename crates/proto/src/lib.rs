//! Shared wire types for VoidDesk.
//!
//! - [`relay`]: messages between client/host and the relay (sent over TLS).
//! - [`session`]: messages between client and host. These travel inside the
//!   end-to-end Noise session, so the relay only ever sees ciphertext.
//! - [`frame`]: length-prefixed framing with hard size limits.
//! - [`ids`]: host/client IDs and key fingerprints as shown in the UI.
//! - [`sign`]: the exact bytes each signature covers (domain-separated).
//! - [`blobs`]: payloads of signed blobs (revocation list, relay config).
//!
//! Serialization is `postcard`. Every connection starts with
//! [`relay::ServerHello`], whose leading fields are frozen forever so that
//! even very old hosts can read the latest version and update themselves.

use serde::{Deserialize, Serialize};
use serde_big_array::BigArray;

pub mod blobs;
pub mod frame;
pub mod ids;
pub mod relay;
pub mod session;
pub mod sign;

/// Protocol version. Bump on any incompatible change to the wire types.
pub const PROTO_VERSION: u16 = 1;

/// Default relay port (TCP and UDP).
pub const DEFAULT_PORT: u16 = 51981;

/// An incoming request is declined automatically after this many seconds.
pub const APPROVAL_TIMEOUT_SECS: u32 = 30;

/// Seconds the "Undo" option is offered after removing a key or a computer.
pub const UNDO_WINDOW_SECS: u32 = 10;

/// Ed25519 public (verifying) key of a client, host or operator CA: the key
/// that signs challenges and certificates.
///
/// A newtype so that it cannot be mixed up with raw bytes or with an X25519
/// Noise key. Noise static keys are exchanged inside the Noise handshake and
/// never use this type.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PublicKey(pub [u8; 32]);

impl std::fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "PublicKey({:02x}{:02x}{:02x}{:02x}…)",
            self.0[0], self.0[1], self.0[2], self.0[3]
        )
    }
}

/// Ed25519 signature (always exactly 64 bytes on the wire).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signature(#[serde(with = "BigArray")] pub [u8; 64]);

impl std::fmt::Debug for Signature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Signature({:02x}{:02x}{:02x}{:02x}…)",
            self.0[0], self.0[1], self.0[2], self.0[3]
        )
    }
}

/// Seconds since the Unix epoch (UTC).
pub type UnixTime = u64;
