//! Parse + the GFM projection — the whole `read` verb minus IO. Walks the
//! block tree recursively, which is exactly why the tree's depth cap must
//! hold at parse time.

#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(src) = std::str::from_utf8(data) {
        let doc = opendocs_core::Document::parse(src);
        let _ = opendocs_core::markdown::to_markdown(&doc);
    }
});
