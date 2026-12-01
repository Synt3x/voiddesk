//! Length-prefixed framing: `[u32 big-endian length][postcard payload]`.
//!
//! Limits are enforced before any payload is buffered, so a peer cannot make
//! the receiver allocate more than `max + 4` bytes per connection.
//!
//! # Session traffic inside Noise
//!
//! A Noise transport message holds at most [`NOISE_MAX_MSG`] bytes, including
//! the [`NOISE_TAG_LEN`]-byte authentication tag. Session messages
//! ([`crate::session::SessionMsg`]) can be up to [`MAX_FRAME`], so Noise is used
//! as a byte-stream cipher with framing on top:
//!
//! 1. The sender encodes each `SessionMsg` with [`encode`] (limit [`MAX_FRAME`])
//!    and appends it to an outgoing byte stream.
//! 2. The stream is cut with [`noise_chunks`] into pieces of at most
//!    [`NOISE_MAX_PLAINTEXT`] bytes. Each piece is encrypted as one Noise
//!    transport message. Chunk boundaries need not match frame boundaries.
//! 3. The receiver decrypts each Noise message in order and pushes the
//!    plaintext into a [`FrameDecoder`] (limit [`MAX_FRAME`]), then drains it
//!    with [`FrameDecoder::next_frame`].
//!
//! Because every chunk is at most [`NOISE_MAX_PLAINTEXT`] (far below
//! [`MAX_FRAME`]), this satisfies the decoder's caller contract.

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Largest frame accepted before a connection is authenticated (security.md).
pub const MAX_FRAME_PRE_AUTH: usize = 4 * 1024;

/// Largest frame accepted after authentication. Larger encoded video frames
/// are split into fragments (see `session::VideoFrame::frag`).
pub const MAX_FRAME: usize = 4 * 1024 * 1024;

const HEADER: usize = 4;

/// Largest Noise transport message, ciphertext including the tag (Noise spec).
pub const NOISE_MAX_MSG: usize = 65_535;

/// Authentication tag added to every Noise transport message (ChaChaPoly/AESGCM).
pub const NOISE_TAG_LEN: usize = 16;

/// Largest plaintext that fits in one Noise transport message.
pub const NOISE_MAX_PLAINTEXT: usize = NOISE_MAX_MSG - NOISE_TAG_LEN;

/// Splits an outgoing session byte stream into pieces of at most
/// [`NOISE_MAX_PLAINTEXT`] bytes; encrypt each piece as one Noise message.
/// An empty stream yields no pieces.
pub fn noise_chunks(stream: &[u8]) -> impl Iterator<Item = &[u8]> {
    stream.chunks(NOISE_MAX_PLAINTEXT)
}

#[derive(Debug, thiserror::Error)]
pub enum FrameError {
    #[error("frame of {len} bytes exceeds limit of {max} bytes")]
    TooLarge { len: usize, max: usize },
    #[error("could not encode or decode message: {0}")]
    Codec(#[from] postcard::Error),
}

/// Serializes `msg` and prepends its length. Fails if the result exceeds `max`.
pub fn encode<T: Serialize>(msg: &T, max: usize) -> Result<Vec<u8>, FrameError> {
    let mut out = vec![0u8; HEADER];
    out = postcard::to_extend(msg, out)?;
    let len = out.len() - HEADER;
    if len > max {
        return Err(FrameError::TooLarge { len, max });
    }
    let len32 = u32::try_from(len).map_err(|_| FrameError::TooLarge { len, max })?;
    out[..HEADER].copy_from_slice(&len32.to_be_bytes());
    Ok(out)
}

/// Incremental decoder for a byte stream. Feed it with [`push`](Self::push),
/// then call [`next_frame`](Self::next_frame) until it returns `Ok(None)`.
///
/// **Caller contract:** read from the socket in chunks no larger than the
/// current limit (e.g. a `[u8; MAX_FRAME_PRE_AUTH]` buffer before login) and
/// drain all complete frames after every `push`. Then `push` never fails for
/// a well-behaved peer.
///
/// Any error means the peer misbehaved; close the connection.
#[derive(Debug)]
pub struct FrameDecoder {
    buf: Vec<u8>,
    max: usize,
}

impl FrameDecoder {
    pub fn new(max: usize) -> Self {
        Self {
            buf: Vec::new(),
            max,
        }
    }

    /// Raise the limit, e.g. from [`MAX_FRAME_PRE_AUTH`] to [`MAX_FRAME`]
    /// after login succeeds.
    pub fn set_max(&mut self, max: usize) {
        self.max = max;
    }

    /// Appends received bytes. Fails if the buffer would grow past one full frame.
    pub fn push(&mut self, bytes: &[u8]) -> Result<(), FrameError> {
        let len = self.buf.len() + bytes.len();
        // A well-behaved peer never has more than one frame plus the next
        // header outstanding; allow one extra frame of slack for pipelining.
        let limit = 2 * (self.max + HEADER);
        if len > limit {
            return Err(FrameError::TooLarge { len, max: limit });
        }
        self.buf.extend_from_slice(bytes);
        Ok(())
    }

    /// Returns the next complete message, `Ok(None)` if more bytes are needed.
    pub fn next_frame<T: DeserializeOwned>(&mut self) -> Result<Option<T>, FrameError> {
        if self.buf.len() < HEADER {
            return Ok(None);
        }
        let mut header = [0u8; HEADER];
        header.copy_from_slice(&self.buf[..HEADER]);
        let len = u32::from_be_bytes(header) as usize;
        if len > self.max {
            return Err(FrameError::TooLarge { len, max: self.max });
        }
        if self.buf.len() < HEADER + len {
            return Ok(None);
        }
        let msg = postcard::from_bytes(&self.buf[HEADER..HEADER + len])?;
        self.buf.drain(..HEADER + len);
        Ok(Some(msg))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::{ClientToRelay, ErrorCode, RelayToClient};

    #[test]
    fn roundtrip_byte_by_byte() {
        let msgs = vec![
            ClientToRelay::Ping,
            ClientToRelay::ListHosts,
            ClientToRelay::Ping,
        ];
        let mut stream = Vec::new();
        for m in &msgs {
            stream.extend(encode(m, MAX_FRAME).expect("encode"));
        }
        let mut dec = FrameDecoder::new(MAX_FRAME);
        let mut got = Vec::new();
        for b in stream {
            dec.push(&[b]).expect("push");
            while let Some(m) = dec.next_frame::<ClientToRelay>().expect("decode") {
                got.push(m);
            }
        }
        assert_eq!(got, msgs);
    }

    #[test]
    fn rejects_oversized_header_before_buffering_payload() {
        let mut dec = FrameDecoder::new(MAX_FRAME_PRE_AUTH);
        dec.push(&(1_000_000u32).to_be_bytes())
            .expect("push header");
        assert!(matches!(
            dec.next_frame::<ClientToRelay>(),
            Err(FrameError::TooLarge { .. })
        ));
    }

    #[test]
    fn push_refuses_unbounded_growth() {
        let mut dec = FrameDecoder::new(16);
        assert!(dec.push(&[0u8; 100]).is_err());
    }

    #[test]
    fn encode_respects_limit() {
        let big = RelayToClient::Error(ErrorCode::Internal);
        assert!(encode(&big, 0).is_err());
        assert!(encode(&big, MAX_FRAME_PRE_AUTH).is_ok());
    }

    #[test]
    fn large_session_msg_survives_noise_chunking() {
        use crate::session::{Codec, SessionMsg, VideoFrame};
        let msg = SessionMsg::Video(VideoFrame {
            codec: Codec::H264,
            keyframe: true,
            monitor: 0,
            timestamp_us: 7,
            frag: 0,
            frags: 1,
            data: (0..1_000_000u32).map(|i| (i % 251) as u8).collect(),
        });
        let mut stream = encode(&msg, MAX_FRAME).expect("encode");
        stream.extend(encode(&SessionMsg::Clipboard("hi".into()), MAX_FRAME).expect("encode"));

        let chunks: Vec<&[u8]> = noise_chunks(&stream).collect();
        assert!(chunks.len() > 1);
        assert!(
            chunks
                .iter()
                .all(|c| !c.is_empty() && c.len() <= NOISE_MAX_PLAINTEXT)
        );
        assert!(
            chunks
                .iter()
                .all(|c| c.len() + NOISE_TAG_LEN <= NOISE_MAX_MSG)
        );

        let mut dec = FrameDecoder::new(MAX_FRAME);
        let mut got = Vec::new();
        for c in chunks {
            dec.push(c).expect("push");
            while let Some(m) = dec.next_frame::<SessionMsg>().expect("decode") {
                got.push(m);
            }
        }
        assert_eq!(got, vec![msg, SessionMsg::Clipboard("hi".into())]);
    }

    #[test]
    fn empty_stream_has_no_chunks() {
        assert_eq!(noise_chunks(&[]).count(), 0);
    }

    #[test]
    fn garbage_payload_is_an_error() {
        let mut dec = FrameDecoder::new(MAX_FRAME);
        dec.push(&[0, 0, 0, 2, 0xFF, 0xFF]).expect("push");
        assert!(matches!(
            dec.next_frame::<ClientToRelay>(),
            Err(FrameError::Codec(_))
        ));
    }
}
