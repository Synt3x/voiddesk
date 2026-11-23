//! Shared wire types for VoidDesk.
//!
//! - [`relay`]: messages between client/host and the relay (sent over TLS).
//! - [`session`]: messages between client and host. These travel inside the
//!   end-to-end Noise session, so the relay only ever sees ciphertext.
//! - [`frame`]: length-prefixed framing with hard size limits.
//! - [`ids`]: host/client IDs and key fingerprints as shown in the UI.
//!
//! Serialization is `postcard`. Every connection starts with a version check
//! ([`PROTO_VERSION`]); peers with a different version are refused.

pub mod frame;
pub mod ids;
pub mod relay;
pub mod session;

/// Protocol version. Bump on any incompatible change to the wire types.
pub const PROTO_VERSION: u16 = 1;

/// Default relay port (TCP and UDP).
pub const DEFAULT_PORT: u16 = 51981;

/// An incoming request is declined automatically after this many seconds.
pub const APPROVAL_TIMEOUT_SECS: u32 = 30;

/// Seconds the "Undo" option is offered after removing a key or a computer.
pub const UNDO_WINDOW_SECS: u32 = 10;

/// Ed25519/X25519 public key bytes.
pub type PublicKey = [u8; 32];

/// Ed25519 signature bytes (64). Kept as a `Vec` for serde; verifiers must
/// check the length.
pub type Signature = Vec<u8>;

/// Seconds since the Unix epoch (UTC).
pub type UnixTime = u64;
