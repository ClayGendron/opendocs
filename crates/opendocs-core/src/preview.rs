//! Restrict preview to document styles, embedded media and our exact
//! pinned script. A file's self-declared digest alone is not provenance.
use crate::{Document, doc::ZoneKind, output::CliError, validate::runtime_hash};

pub fn html(doc: &Document) -> Result<String, CliError> {
    checked(doc).map(|(source, _)| source)
}
pub fn checked(doc: &Document) -> Result<(String, Vec<crate::output::Warning>), CliError> {
    let warnings = crate::mutation::check(doc)?;
    let trusted = include_str!("../../../runtime/pinned.js");
    if doc
        .zone(ZoneKind::Runtime)
        .is_some_and(|z| z.text(&doc.src) != trusted)
    {
        return Err(CliError::new(
            "UNKNOWN_RUNTIME",
            "cannot preview an unrecognized document runtime",
        ));
    }
    let policy = format!(
        r#"<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; font-src data:; script-src '{}'; base-uri 'none'; form-action 'none'">"#,
        runtime_hash(trusted)
    );
    let mut html = doc.src.clone();
    let head = doc
        .tokens
        .iter()
        .find(|t| t.start_name() == Some("head"))
        .ok_or_else(|| CliError::new("ODOC-R001", "missing head"))?;
    html.insert_str(head.span().end, &policy);
    Ok((html, warnings))
}
