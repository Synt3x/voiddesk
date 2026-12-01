//! Decrypted bytes from the peer into a session message. Must never panic.
#![no_main]

use libfuzzer_sys::fuzz_target;
use voiddesk_proto::session::SessionMsg;

fuzz_target!(|data: &[u8]| {
    let _ = postcard::from_bytes::<SessionMsg>(data);
});
