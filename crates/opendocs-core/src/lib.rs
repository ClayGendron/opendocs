//! opendocs core: parse, model, and validate opendocs single-file HTML.
//!
//! Layering, bottom up:
//!
//! - [`scan`] — byte-level tokens that preserve the source shape
//! - [`doc`] — zones and the content-zone block tree
//! - [`manifest`] — manifest schema and canonical JSON serialization
//! - [`validate`] — the ODOC-R rule table from `spec/format-v0.1.md` §8
//! - [`markdown`] — the GFM projection behind `read` (D-0006)
//! - [`output`] — the envelope, exit ladder, and stream discipline (D-0003)

pub mod budget;
pub mod capture;
pub mod doc;
pub mod manifest;
pub mod markdown;
pub mod media;
pub mod office;
pub mod output;
pub mod scan;
pub mod sheet;
pub mod validate;

pub use doc::Document;
pub use manifest::{DocType, Manifest};
pub use validate::{Finding, Severity};
pub mod mutation;
pub mod preview;
