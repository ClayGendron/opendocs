//! Restrict preview to document styles, embedded media and our exact
//! pinned script. A file's self-declared digest alone is not provenance.
use crate::{Document, doc::ZoneKind, output::CliError, validate::runtime_hash};

type Preview = Result<(String, Vec<crate::output::Warning>), CliError>;

/// Restore the selected block after replacing a saved preview. The
/// script and reader stylesheet are local to the view, never persisted.
pub fn editor(doc: &Document, selected: Option<&str>, font: &[u8]) -> Result<String, CliError> {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let (mut html, _) = prepare(doc, selected)?;
    let at = doc
        .zone(ZoneKind::Theme)
        .ok_or_else(|| CliError::new("ODOC-R002", "missing theme"))?;
    let face = format!(
        "<style>@font-face{{font-family:'Source Sans 3';src:url(data:font/woff2;base64,{});font-weight:200 900}}</style>",
        STANDARD.encode(font)
    );
    html.insert_str(at.span.start + html.len() - doc.src.len(), &face);
    Ok(html)
}
pub fn checked(doc: &Document) -> Preview {
    prepare(doc, None)
}

fn prepare(doc: &Document, selected: Option<&str>) -> Preview {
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
    let (hash, script) = match selected {
        Some(id) if crate::validate::is_valid_id(id) => {
            let body = include_str!("focus.js");
            (
                format!(" '{}'", runtime_hash(body)),
                format!(r#"<script data-selection="{id}">{body}</script>"#),
            )
        }
        _ => (String::new(), String::new()),
    };
    let policy = format!(
        r#"<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; font-src data:; script-src '{}'{hash}; base-uri 'none'; form-action 'none'">{script}"#,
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
