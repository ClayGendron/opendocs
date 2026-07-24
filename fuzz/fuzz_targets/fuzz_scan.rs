//! The byte-level scanner alone: the layer that owns UTF-8 boundaries.

#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // The CLI rejects non-UTF-8 files before the scanner sees them, so
    // valid UTF-8 is the scanner's actual input domain.
    if let Ok(src) = std::str::from_utf8(data) {
        let _ = opendocs_core::scan::scan(src);
    }
});
