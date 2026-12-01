//! Messages between client and host, sent inside the end-to-end Noise session.

use serde::{Deserialize, Serialize};

/// "Optimize for" in the session panel. Default: Auto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Optimize {
    #[default]
    Auto,
    Speed,
    Balanced,
    Quality,
}

/// Frame rate in the session panel. Default: Auto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FrameRate {
    #[default]
    Auto,
    Fps15,
    Fps30,
    Fps60,
}

impl FrameRate {
    /// Target fps; `None` means the host adapts to the connection.
    pub fn target(self) -> Option<u8> {
        match self {
            Self::Auto => None,
            Self::Fps15 => Some(15),
            Self::Fps30 => Some(30),
            Self::Fps60 => Some(60),
        }
    }
}

/// What the user allowed in the request. Seeing the screen is always included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permissions {
    pub control: bool,
    pub files: bool,
    /// Ticked by default only if "Share system audio" is on (decisions.md).
    pub audio: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Approval {
    Waiting { timeout_secs: u32 },
    Granted(Permissions),
    Denied,
    TimedOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Codec {
    H264,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamConfig {
    pub optimize: Optimize,
    pub frame_rate: FrameRate,
    pub max_bitrate_kbps: Option<u32>,
    pub monitor: u8,
    pub audio: bool,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            optimize: Optimize::Auto,
            frame_rate: FrameRate::Auto,
            max_bitrate_kbps: None,
            monitor: 0,
            audio: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub index: u8,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub primary: bool,
}

/// Most fragments one encoded video frame may be split into.
pub const MAX_FRAGS: u16 = 16;

/// Largest encoded video frame after reassembly (`MAX_FRAGS * MAX_FRAME`, 64 MB).
/// Receivers must stop buffering a frame that would grow past this.
pub const MAX_REASSEMBLED_BYTES: usize = MAX_FRAGS as usize * crate::frame::MAX_FRAME;

/// A [`VideoFrame`] with impossible fragment numbers. Close the session.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidVideoFrame {
    #[error("video frame has no fragments")]
    NoFragments,
    #[error("video frame split into {frags} fragments, limit is {MAX_FRAGS}")]
    TooManyFragments { frags: u16 },
    #[error("fragment {frag} out of range for {frags} fragments")]
    FragmentOutOfRange { frag: u16, frags: u16 },
}

/// One encoded video frame, or one fragment of it.
///
/// **Fragments** exist only for encoded frames larger than
/// [`crate::frame::MAX_FRAME`] (rare; e.g. a 4K keyframe at high quality).
/// This is separate from Noise's 64 KB message limit, which is handled below
/// the framing layer by splitting the byte stream (see [`crate::frame`]).
///
/// **Reassembly** is keyed by `(monitor, timestamp_us)`. Receivers must call
/// [`validate`](Self::validate) first, drop an incomplete frame as soon as a
/// newer `timestamp_us` arrives for the same monitor, and never buffer more
/// than [`MAX_REASSEMBLED_BYTES`] per frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoFrame {
    pub codec: Codec,
    pub keyframe: bool,
    pub monitor: u8,
    pub timestamp_us: u64,
    /// Fragment index (0-based). Unsplit frames: `frag = 0, frags = 1`.
    pub frag: u16,
    /// Total number of fragments for this `(monitor, timestamp_us)`, 1..=[`MAX_FRAGS`].
    pub frags: u16,
    pub data: Vec<u8>,
}

impl VideoFrame {
    /// Checks the fragment numbers. Any error means the peer misbehaved.
    pub fn validate(&self) -> Result<(), InvalidVideoFrame> {
        if self.frags == 0 {
            return Err(InvalidVideoFrame::NoFragments);
        }
        if self.frags > MAX_FRAGS {
            return Err(InvalidVideoFrame::TooManyFragments { frags: self.frags });
        }
        if self.frag >= self.frags {
            return Err(InvalidVideoFrame::FragmentOutOfRange {
                frag: self.frag,
                frags: self.frags,
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CursorShape {
    pub width: u16,
    pub height: u16,
    pub hot_x: u16,
    pub hot_y: u16,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cursor {
    pub x: i32,
    pub y: i32,
    pub visible: bool,
    /// Only sent when the shape changes.
    pub shape: Option<CursorShape>,
}

/// Shown in the status pill (Mbit/s | ms | fps | mode); codec only in the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub rtt_ms: u32,
    pub loss_permille: u16,
    pub fps: u8,
    pub bitrate_kbps: u32,
    pub codec: Codec,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioFrame {
    pub timestamp_us: u64,
    pub opus: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Input {
    Key {
        scancode: u16,
        extended: bool,
        down: bool,
    },
    /// Absolute position in the selected monitor's pixels.
    MouseMove {
        x: i32,
        y: i32,
    },
    MouseButton {
        button: MouseButton,
        down: bool,
    },
    Wheel {
        dx: i16,
        dy: i16,
    },
    CtrlAltDel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemInfo {
    pub windows_version: String,
    pub uptime_secs: u64,
    pub disk_free_bytes: u64,
    pub pending_updates: Option<u32>,
    pub terminal_enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisconnectReason {
    Operator,
    User,
    Timeout,
    /// The host admin removed this client's key (ends the session at once).
    KeyRemoved,
    Error,
}

/// How the host added the client after a successful pairing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PairedMode {
    /// The local admin ticked "Let … connect without asking" during setup.
    Direct,
    /// Not ticked: the user still clicks Allow for every session.
    ApproveLogin,
}

/// Every message on the client <-> host channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionMsg {
    /// SPAKE2 messages with the one-time password, only for clients the host has not added.
    Auth(Vec<u8>),
    /// SPAKE2 messages with the 6-digit pairing code from the installer.
    Pair(Vec<u8>),
    /// Sent by the host after the pairing code matched.
    PairResult(PairedMode),
    /// Sent by the host after a wrong code. After 3 failures it shows a new code.
    PairFailed {
        attempts_left: u8,
    },
    Approval(Approval),
    StreamConfig(StreamConfig),
    Monitors(Vec<MonitorInfo>),
    Video(VideoFrame),
    Cursor(Cursor),
    Stats(Stats),
    Audio(AudioFrame),
    Input(Input),
    Clipboard(String),
    SystemInfo(SystemInfo),
    Disconnect(DisconnectReason),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_decisions() {
        let c = StreamConfig::default();
        assert_eq!(c.optimize, Optimize::Auto);
        assert_eq!(c.frame_rate, FrameRate::Auto);
        assert_eq!(FrameRate::Fps15.target(), Some(15));
        assert_eq!(FrameRate::Auto.target(), None);
    }

    fn video(frag: u16, frags: u16) -> VideoFrame {
        VideoFrame {
            codec: Codec::H264,
            keyframe: false,
            monitor: 0,
            timestamp_us: 1,
            frag,
            frags,
            data: vec![],
        }
    }

    #[test]
    fn video_fragments_are_validated() {
        assert_eq!(video(0, 1).validate(), Ok(()));
        assert_eq!(video(MAX_FRAGS - 1, MAX_FRAGS).validate(), Ok(()));
        assert_eq!(video(0, 0).validate(), Err(InvalidVideoFrame::NoFragments));
        assert_eq!(
            video(0, MAX_FRAGS + 1).validate(),
            Err(InvalidVideoFrame::TooManyFragments {
                frags: MAX_FRAGS + 1
            })
        );
        assert_eq!(
            video(3, 3).validate(),
            Err(InvalidVideoFrame::FragmentOutOfRange { frag: 3, frags: 3 })
        );
        assert_eq!(MAX_REASSEMBLED_BYTES, 64 * 1024 * 1024);
    }

    #[test]
    fn session_messages_roundtrip() {
        let msgs = vec![
            SessionMsg::Approval(Approval::Granted(Permissions {
                control: true,
                files: false,
                audio: true,
            })),
            SessionMsg::StreamConfig(StreamConfig::default()),
            SessionMsg::Video(VideoFrame {
                codec: Codec::H264,
                keyframe: true,
                monitor: 0,
                timestamp_us: 42,
                frag: 0,
                frags: 1,
                data: vec![0, 0, 0, 1, 0x67],
            }),
            SessionMsg::Input(Input::Key {
                scancode: 0x1E,
                extended: false,
                down: true,
            }),
            SessionMsg::Disconnect(DisconnectReason::KeyRemoved),
            SessionMsg::PairResult(PairedMode::Direct),
            SessionMsg::PairFailed { attempts_left: 2 },
        ];
        for m in msgs {
            let bytes = postcard::to_allocvec(&m).expect("encode");
            let back: SessionMsg = postcard::from_bytes(&bytes).expect("decode");
            assert_eq!(back, m);
        }
    }
}
