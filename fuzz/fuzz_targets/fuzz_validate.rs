//! Parse + the full ODOC-R rule table — the whole `validate` verb minus IO.

#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(src) = std::str::from_utf8(data) {
        let doc = opendocs_core::Document::parse(src);
        let _ = opendocs_core::validate::validate(&doc);
    }
});
