//! Untrusted bytes from the network into the pre-auth frame decoder.
//! Must never panic or allocate past the limit, whatever the peer sends.
#![no_main]

use libfuzzer_sys::fuzz_target;
use voiddesk_proto::frame::{FrameDecoder, MAX_FRAME_PRE_AUTH};
use voiddesk_proto::relay::{ClientToRelay, HostToRelay};

fn feed<T: serde::de::DeserializeOwned>(stream: &[u8], chunk: usize) {
    let mut dec = FrameDecoder::new(MAX_FRAME_PRE_AUTH);
    for part in stream.chunks(chunk) {
        if dec.push(part).is_err() {
            return;
        }
        loop {
            match dec.next_frame::<T>() {
                Ok(Some(_)) => continue,
                Ok(None) => break,
                Err(_) => return, // peer misbehaved: connection would be closed
            }
        }
    }
}

fuzz_target!(|data: &[u8]| {
    // First two bytes pick the read size (1..=MAX_FRAME_PRE_AUTH), like a socket read.
    let Some((head, stream)) = data.split_first_chunk::<2>() else { return };
    let chunk = usize::from(u16::from_le_bytes(*head)) % MAX_FRAME_PRE_AUTH + 1;
    feed::<ClientToRelay>(stream, chunk);
    feed::<HostToRelay>(stream, chunk);
});
