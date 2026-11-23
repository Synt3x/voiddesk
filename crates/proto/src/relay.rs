//! Messages between client/host and the relay. See docs/protocol.md.
//!
//! The relay never sees session content: anything sensitive (screen, input,
//! one-time passwords, system info) goes through [`crate::session`] inside Noise.

use serde::{Deserialize, Serialize};

use crate::ids::{ClientId, HostId};
use crate::{PublicKey, Signature, UnixTime};

/// First message on every connection, from the relay.
///
/// **Frozen layout.** `proto_version` and `latest_host_version` must stay the
/// first two fields, in this order, forever. New fields may only be appended
/// at the end. postcard ignores trailing bytes, so a host from any version can
/// always read these two, see that it is outdated, update from GitHub and
/// reconnect. Guarded by the `server_hello_prefix_is_frozen` test.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerHello {
    pub proto_version: u16,
    /// Newest host version on GitHub Releases, if the relay knows it.
    pub latest_host_version: Option<String>,
    /// The peer signs [`crate::sign::challenge_bytes`] of this (no replay).
    pub challenge: [u8; 32],
}

/// When the user last used mouse or keyboard, already rounded by the host so
/// exact times never leave the PC. Shown as "Active 2 min ago" etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LastActive {
    Now,
    /// Rounded down to 1, 2, 5, 10, 15, 30 min; then whole hours; then whole days.
    MinutesAgo(u32),
    /// The user turned off "Show when I was last active".
    Hidden,
}

impl LastActive {
    const MINUTE_STEPS: [u32; 6] = [1, 2, 5, 10, 15, 30];

    /// Rounds the host's idle time. Used by the host before sending.
    pub fn from_idle_secs(secs: u64) -> Self {
        let mins = u32::try_from(secs / 60).unwrap_or(u32::MAX);
        if mins == 0 {
            return Self::Now;
        }
        let rounded = if mins < 60 {
            Self::MINUTE_STEPS.iter().copied().filter(|s| *s <= mins).max().unwrap_or(1)
        } else if mins < 24 * 60 {
            (mins / 60) * 60
        } else {
            (mins / (24 * 60)) * 24 * 60
        };
        Self::MinutesAgo(rounded)
    }

    /// Text for the computer list, e.g. "Active 2 min ago". `None` if hidden.
    pub fn describe(self) -> Option<String> {
        match self {
            Self::Now => Some("Active now".into()),
            Self::Hidden => None,
            Self::MinutesAgo(m) if m < 60 => Some(format!("Active {m} min ago")),
            Self::MinutesAgo(m) if m < 24 * 60 => Some(format!("Active {} h ago", m / 60)),
            Self::MinutesAgo(m) if m < 2 * 24 * 60 => Some("Active yesterday".into()),
            Self::MinutesAgo(m) => Some(format!("Active {} days ago", m / (24 * 60))),
        }
    }
}

/// A payload signed by the root key or operator CA. What the signature covers
/// is [`crate::sign::blob_bytes`] with the blob's [`crate::sign::BlobKind`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedBlob {
    pub payload: Vec<u8>,
    pub signature: Signature,
}

/// What an operator client may do on the relay. Covered by the cert signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    /// Robin: may accept/block clients and hosts and publish revocations.
    Admin,
    /// May list hosts, connect and ask to be added. Nothing else.
    Helper,
}

/// Operator client certificate, signed by the operator CA over
/// [`ClientCert::signed_bytes`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientCert {
    pub client_id: ClientId,
    pub client_key: PublicKey,
    pub device_name: String,
    pub role: Role,
    pub not_after: UnixTime,
    pub signature: Signature,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionKind {
    Control,
    ViewOnly,
    Terminal,
    /// Pairing a newly installed host: SPAKE2 with the 6-digit code Robin
    /// types in, then [`crate::session::SessionMsg::PairResult`].
    Pairing,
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
    /// A Helper client sent an admin-only message.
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
    /// Sent every minute.
    Presence { last_active: LastActive },
    Ping,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelayToHost {
    /// `approved` is false until Robin accepts the host in the Relay log.
    Welcome { host_id: HostId, approved: bool },
    /// The connection is refused. Always carries the newest host version (if
    /// known) so an outdated host can update itself instead of getting stuck.
    Refused { code: ErrorCode, latest_host_version: Option<String> },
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
    /// Admin: accept a new client (cert signed locally by the operator CA).
    AcceptClient { cert: ClientCert },
    /// Admin: accept a pending host after a successful pairing session (the
    /// typed code proved the host key). The signature covers
    /// [`crate::sign::host_key_approval_bytes`].
    AcceptHost { host: HostId, host_key_signature: Signature },
    /// Admin: remove a pending host. The client sends it only after its
    /// 10-second Undo window has passed.
    RejectHost { host: HostId },
    /// Admin only.
    Block(BlockTarget),
    /// Admin only.
    Unblock(BlockTarget),
    /// Admin only.
    PublishRevocations(SignedBlob),
    /// Admin only (helpers do not see the Relay log).
    FetchLog { after: u64 },
    Ping,
}

impl ClientToRelay {
    /// True for messages the relay must reject with [`ErrorCode::Forbidden`]
    /// unless the sender's certificate has [`Role::Admin`].
    pub fn requires_admin(&self) -> bool {
        matches!(
            self,
            Self::AcceptClient { .. }
                | Self::AcceptHost { .. }
                | Self::RejectHost { .. }
                | Self::Block(_)
                | Self::Unblock(_)
                | Self::PublishRevocations(_)
                | Self::FetchLog { .. }
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostEntry {
    pub host: HostId,
    pub host_key: PublicKey,
    pub device_name: String,
    pub online: bool,
    pub last_seen: UnixTime,
    pub last_active: LastActive,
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
    LoginOk { client: ClientId, role: Role },
    HostList(Vec<HostEntry>),
    PresenceChanged { host: HostId, online: bool, last_seen: UnixTime, last_active: LastActive },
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

    fn cert(role: Role) -> ClientCert {
        ClientCert {
            client_id: ClientId::new(731_004_556).expect("id"),
            client_key: [7; 32],
            device_name: "ROBIN-DESKTOP".into(),
            role,
            not_after: 1_800_000_000,
            signature: Signature([1; 64]),
        }
    }

    /// If this test fails, you broke old hosts' ability to update. Only
    /// append fields to ServerHello; never change or reorder the first two.
    #[test]
    fn server_hello_prefix_is_frozen() {
        let hello = ServerHello {
            proto_version: 1,
            latest_host_version: Some("0.1.0".into()),
            challenge: [0xAB; 32],
        };
        let bytes = postcard::to_allocvec(&hello).expect("encode");
        // varint(1), Some, len 5, "0.1.0"
        assert_eq!(&bytes[..8], &[0x01, 0x01, 0x05, b'0', b'.', b'1', b'.', b'0']);

        // An old host that only knows the first two fields can still read
        // them from a newer, longer ServerHello.
        #[derive(Deserialize)]
        struct OldHello {
            proto_version: u16,
            latest_host_version: Option<String>,
        }
        let mut newer = bytes.clone();
        newer.extend_from_slice(&[0x07, 0x07, 0x07]); // fields added in the future
        let old: OldHello = postcard::from_bytes(&newer).expect("old host decodes prefix");
        assert_eq!(old.proto_version, 1);
        assert_eq!(old.latest_host_version.as_deref(), Some("0.1.0"));
    }

    #[test]
    fn helpers_cannot_send_admin_messages() {
        assert!(ClientToRelay::Block(BlockTarget::Ip("198.51.100.23".into())).requires_admin());
        assert!(ClientToRelay::AcceptClient { cert: cert(Role::Helper) }.requires_admin());
        assert!(ClientToRelay::FetchLog { after: 0 }.requires_admin());
        assert!(ClientToRelay::RejectHost { host: HostId::new(482_193_077).expect("id") }.requires_admin());
        assert!(!ClientToRelay::ListHosts.requires_admin());
        assert!(!ClientToRelay::Connect { host: HostId::new(482_193_077).expect("id"), kind: SessionKind::Control }.requires_admin());
        assert!(!ClientToRelay::AddRequest { host: HostId::new(482_193_077).expect("id") }.requires_admin());
    }

    #[test]
    fn last_active_rounds_on_the_host() {
        let f = LastActive::from_idle_secs;
        assert_eq!(f(30), LastActive::Now);
        assert_eq!(f(60), LastActive::MinutesAgo(1));
        assert_eq!(f(4 * 60), LastActive::MinutesAgo(2));
        assert_eq!(f(7 * 60), LastActive::MinutesAgo(5));
        assert_eq!(f(59 * 60), LastActive::MinutesAgo(30));
        assert_eq!(f(150 * 60), LastActive::MinutesAgo(120));
        assert_eq!(f(50 * 3600), LastActive::MinutesAgo(2 * 24 * 60));
    }

    #[test]
    fn last_active_text_matches_mockup() {
        assert_eq!(LastActive::Now.describe().as_deref(), Some("Active now"));
        assert_eq!(LastActive::MinutesAgo(2).describe().as_deref(), Some("Active 2 min ago"));
        assert_eq!(LastActive::MinutesAgo(180).describe().as_deref(), Some("Active 3 h ago"));
        assert_eq!(LastActive::MinutesAgo(1440).describe().as_deref(), Some("Active yesterday"));
        assert_eq!(LastActive::MinutesAgo(3 * 1440).describe().as_deref(), Some("Active 3 days ago"));
        assert_eq!(LastActive::Hidden.describe(), None);
    }

    #[test]
    fn messages_roundtrip() {
        roundtrip(HostToRelay::Hello {
            proto_version: crate::PROTO_VERSION,
            host_id: HostId::new(482_193_077),
            host_key: [3; 32],
            challenge_signature: Signature([9; 64]),
            host_version: "0.1.0".into(),
            device_name: "MAMMA-LAPTOP".into(),
        });
        roundtrip(RelayToHost::Refused { code: ErrorCode::BadVersion, latest_host_version: Some("0.3.0".into()) });
        roundtrip(RelayToHost::SessionOffer { session: SessionId([5; 16]), client: cert(Role::Admin), kind: SessionKind::Control });
        roundtrip(ClientToRelay::Login {
            proto_version: crate::PROTO_VERSION,
            cert: cert(Role::Admin),
            challenge_signature: Signature([2; 64]),
            totp: "123456".into(),
        });
        roundtrip(RelayToClient::Log(vec![LogEvent {
            id: 1,
            at: 1_700_000_000,
            kind: LogKind::FailedLogins { ip: "198.51.100.23".into(), count: 5 },
        }]));
    }
}
