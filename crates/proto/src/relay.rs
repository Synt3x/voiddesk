//! Messages between client/host and the relay. See docs/protocol.md.
//!
//! The relay never sees session content: anything sensitive (screen, input,
//! one-time passwords, system info) goes through [`crate::session`] inside Noise.

use serde::{Deserialize, Serialize};

use crate::ids::{ClientId, HostId};
use crate::{PublicKey, Signature, UnixTime};

/// First message on every connection, from the relay. The peer signs
/// `challenge` with its identity key to prove who it is (no replay).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerHello {
    pub proto_version: u16,
    pub challenge: [u8; 32],
}

/// Coarse "last active" shown in the client. Never says what the user did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActiveBucket {
    Now,
    Under5Min,
    Under1Hour,
    Over1Hour,
    /// The user turned off "Show when I was last active".
    Hidden,
}

/// A payload signed by the root key or operator CA (revocation list, relay config).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedBlob {
    pub payload: Vec<u8>,
    pub signature: Signature,
}

/// Operator client certificate, signed by the operator CA.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientCert {
    pub client_id: ClientId,
    pub client_key: PublicKey,
    pub device_name: String,
    pub not_after: UnixTime,
    pub signature: Signature,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionKind {
    Control,
    ViewOnly,
    Terminal,
}

/// Random per-session identifier chosen by the relay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionId(pub [u8; 16]);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockTarget {
    ClientKey(PublicKey),
    Ip(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorCode {
    BadVersion,
    AuthFailed,
    RateLimited,
    NotFound,
    HostOffline,
    Blocked,
    Forbidden,
    Internal,
}

// ---------------------------------------------------------------- host <-> relay

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HostToRelay {
    /// Reply to [`ServerHello`]. `host_id` is `None` on first registration.
    Hello {
        proto_version: u16,
        host_id: Option<HostId>,
        host_key: PublicKey,
        challenge_signature: Signature,
        host_version: String,
        device_name: String,
    },
    /// Sent every minute (bucket only, see [`ActiveBucket`]).
    Presence { active: ActiveBucket },
    Ping,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelayToHost {
    /// `approved` is false until Robin accepts the host in the Relay log.
    Welcome { host_id: HostId, approved: bool },
    /// A client wants a session. The host decides (password, approval, key list).
    SessionOffer { session: SessionId, client: ClientCert, kind: SessionKind },
    /// "Ask to be added". The host ignores it while a session is active.
    AddRequest { client: ClientCert },
    /// Only a version number; the host fetches the signed manifest from GitHub.
    UpdateAvailable { version: String },
    RevocationList(SignedBlob),
    RelayConfig(SignedBlob),
    Error(ErrorCode),
    Pong,
}

// -------------------------------------------------------------- client <-> relay

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientToRelay {
    Login {
        proto_version: u16,
        cert: ClientCert,
        challenge_signature: Signature,
        totp: String,
    },
    /// A new, not yet signed client asks for access (shows up in the Relay log).
    Enroll { client_key: PublicKey, device_name: String },
    ListHosts,
    Connect { host: HostId, kind: SessionKind },
    AddRequest { host: HostId },
    /// Robin accepted a new client: certificate signed locally by the operator CA.
    AcceptClient { cert: ClientCert },
    /// Robin accepted a pending host after comparing its code.
    AcceptHost { host: HostId, host_key_signature: Signature },
    Block(BlockTarget),
    Unblock(BlockTarget),
    PublishRevocations(SignedBlob),
    FetchLog { after: u64 },
    Ping,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostEntry {
    pub host: HostId,
    pub host_key: PublicKey,
    pub device_name: String,
    pub online: bool,
    pub last_seen: UnixTime,
    pub active: ActiveBucket,
    pub host_version: String,
    pub pending: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogKind {
    ClientWantsAccess { device_name: String, client_key: PublicKey },
    HostPending { host: HostId, device_name: String },
    FailedLogins { ip: String, count: u32 },
    SessionStarted { host: HostId, client: ClientId },
    SessionEnded { host: HostId, client: ClientId, secs: u32 },
    HostOnline { host: HostId },
    HostOffline { host: HostId },
    HostUpdated { host: HostId, version: String },
    Blocked(BlockTarget),
    Unblocked(BlockTarget),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEvent {
    pub id: u64,
    pub at: UnixTime,
    pub kind: LogKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelayToClient {
    LoginOk { client: ClientId },
    HostList(Vec<HostEntry>),
    PresenceChanged { host: HostId, online: bool, last_seen: UnixTime, active: ActiveBucket },
    /// The relay has paired both sides; Noise frames can now flow.
    SessionReady { session: SessionId },
    Log(Vec<LogEvent>),
    Error(ErrorCode),
    Pong,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip<T: Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug>(v: T) {
        let bytes = postcard::to_allocvec(&v).expect("encode");
        let back: T = postcard::from_bytes(&bytes).expect("decode");
        assert_eq!(back, v);
    }

    fn cert() -> ClientCert {
        ClientCert {
            client_id: ClientId::new(731_004_556).expect("id"),
            client_key: [7; 32],
            device_name: "ROBIN-DESKTOP".into(),
            not_after: 1_800_000_000,
            signature: vec![1; 64],
        }
    }

    #[test]
    fn host_messages_roundtrip() {
        roundtrip(HostToRelay::Hello {
            proto_version: crate::PROTO_VERSION,
            host_id: HostId::new(482_193_077),
            host_key: [3; 32],
            challenge_signature: vec![9; 64],
            host_version: "0.1.0".into(),
            device_name: "MAMMA-LAPTOP".into(),
        });
        roundtrip(RelayToHost::SessionOffer {
            session: SessionId([5; 16]),
            client: cert(),
            kind: SessionKind::Control,
        });
        roundtrip(RelayToHost::UpdateAvailable { version: "0.2.0".into() });
    }

    #[test]
    fn client_messages_roundtrip() {
        roundtrip(ClientToRelay::Login {
            proto_version: crate::PROTO_VERSION,
            cert: cert(),
            challenge_signature: vec![2; 64],
            totp: "123456".into(),
        });
        roundtrip(ClientToRelay::Block(BlockTarget::Ip("198.51.100.23".into())));
        roundtrip(RelayToClient::Log(vec![LogEvent {
            id: 1,
            at: 1_700_000_000,
            kind: LogKind::FailedLogins { ip: "198.51.100.23".into(), count: 5 },
        }]));
    }
}
