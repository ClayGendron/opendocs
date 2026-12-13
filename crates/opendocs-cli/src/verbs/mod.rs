pub mod images;
pub mod outline;
pub mod read;
pub mod validate;

use opendocs_core::Document;
use opendocs_core::output::CliError;
use std::io::Read as _;

/// Load a document from a path, or from stdin when the operand is `-`.
pub fn load(file: &str) -> Result<(Document, String), CliError> {
    let (src, label) = if file == "-" {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| CliError::new("STDIN_READ", format!("cannot read stdin: {e}")))?;
        (buf, "-".to_string())
    } else {
        let src = std::fs::read_to_string(file).map_err(|e| {
            // Not a rule finding: undecodable bytes can't be scanned, so a
            // line/col would be invented — but the rule connection should
            // still be visible. (Owner call, 2026-07-24.)
            if e.kind() == std::io::ErrorKind::InvalidData {
                CliError::new("FILE_READ", format!("cannot read {file}: not valid UTF-8"))
                    .suggest("opendocs files are UTF-8 end to end (ODOC-R001); re-encode the file")
            } else {
                CliError::new("FILE_READ", format!("cannot read {file}: {e}"))
                    .suggest("pass `-` to read the document from stdin")
            }
        })?;
        (src, file.to_string())
    };
    let doc = Document::parse(src);

    // The parser refuses to build blocks past MAX_NESTING_DEPTH (the tree
    // itself is bounded — see doc.rs), so this is purely about honesty:
    // the model is incomplete, and no verb may emit output derived from a
    // truncated tree.
    if doc.depth_exceeded {
        return Err(CliError::new(
            "NESTING_TOO_DEEP",
            format!(
                "{label}: content nests more than {} levels deep",
                opendocs_core::doc::MAX_NESTING_DEPTH
            ),
        )
        .suggest("flatten the deepest blocks — the v0.1 content model nests only a few levels"));
    }

    Ok((doc, label))
}
pub mod render;
pub mod sheets;
pub mod write;
