//! Explicit profiles keep legacy reserved files on the refusal path.
use crate::{
    DocType, Document, manifest::canonical_json, output::CliError, validate::runtime_hash,
};
use serde_json::Value;
pub const SLIDE: &str = include_str!("../../../runtime/slide.js");

pub fn runtime(doc: &Document) -> &'static str {
    if doc.book() {
        crate::sheet::JS
    } else if doc.deck() {
        SLIDE
    } else {
        include_str!("../../../runtime/pinned.js")
    }
}

fn pin(kind: &str, hash: &str) -> Option<String> {
    let versions: Value =
        serde_json::from_str(include_str!("../../../runtime/office-versions.json"))
            .expect("checked version registry");
    versions[kind]
        .as_object()?
        .iter()
        .find(|(_, h)| h.as_str() == Some(hash))
        .map(|(v, _)| v.clone())
}

/// A registered release remains readable without replacing the runtime on disk.
pub(crate) fn trusted(doc: &Document) -> Option<&str> {
    let Some(zone) = doc.zone(crate::doc::ZoneKind::Runtime) else {
        return Some(runtime(doc));
    };
    let js = zone.text(&doc.src);
    if !doc.book() && !doc.deck() {
        return (js == runtime(doc)).then_some(runtime(doc));
    }
    let actual = pin(doc.doc_type()?.as_str(), &runtime_hash(js))?;
    (doc.tokens[zone.token].attr("data-odoc-version")?.value == actual).then_some(js)
}
impl Document {
    pub fn earlier_reader(&self) -> bool {
        (self.deck() || self.book()) && trusted(self).is_some_and(|js| js != runtime(self))
    }
    pub fn deck(&self) -> bool {
        self.doc_type() == Some(DocType::Slide)
            && self
                .manifest
                .as_ref()
                .is_ok_and(|m| m.value.get("deck").is_some())
    }
    pub fn book(&self) -> bool {
        self.doc_type() == Some(DocType::Sheet)
            && self
                .manifest
                .as_ref()
                .is_ok_and(|m| m.value.get("workbook").is_some())
    }
    pub fn block_tag(&self, name: &str) -> bool {
        if self.book() {
            return name == "section";
        }
        crate::doc::is_block_element(name) || (self.deck() && matches!(name, "section" | "aside"))
    }
}

pub(crate) fn shell(
    title: &str,
    manifest: Value,
    css: &str,
    body: &str,
    runtime: &str,
    instructions: &str,
) -> Result<String, CliError> {
    if title.trim().is_empty() {
        return Err(CliError::usage("EMPTY_TITLE", "provide a nonempty title"));
    }
    let title = crate::mutation::escape(title)?;
    let kind = manifest["type"].as_str().unwrap_or_default();
    let hash = runtime_hash(runtime);
    let version = pin(kind, &hash)
        .ok_or_else(|| CliError::new("RUNTIME_PIN", "missing interactive runtime pin"))?;
    let json = canonical_json(&manifest);
    Ok(format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<script id="odoc-runtime" data-odoc-version="{version}" data-odoc-hash="{hash}">{runtime}</script>
<style id="odoc-theme">
{css}</style>
<script type="application/json" id="odoc-manifest">
{json}
</script>
<script type="text/llms" id="odoc-agent-prompt">
# opendocs agent instructions
format: opendocs/0.1
type: {kind}
Use opendocs outline FILE for stable ids. Never patch the runtime or manifest.
{instructions}
Validation passing is NOT delivery. Run opendocs validate FILE, then
opendocs render FILE --out check.png and inspect the saved image.
If no capture is available report "not visually verified".
</script>
</head>
<body>
<main id="odoc-content">
{body}
</main>
</body>
</html>
"#
    ))
}

pub(crate) fn deck(title: &str, ratio: &str, id: &str, heading: &str) -> Result<String, CliError> {
    let (width, height) = match ratio {
        "16:9" => ("16in", "9in"),
        "4:3" => ("12in", "9in"),
        _ => return Err(CliError::usage("ASPECT", "choose 16:9 or 4:3")),
    };
    let css = format!(
        ":root {{ --odoc-ratio:{}; }}\n{}",
        ratio.replace(':', "/"),
        include_str!("../../../runtime/slide.css")
            .replace("OD_WIDTH", width)
            .replace("OD_HEIGHT", height)
    );
    let manifest = serde_json::json!({"type":"slide","format":"opendocs/0.1","deck":ratio,"styles":{"odoc-slide":{},"odoc-cover":{},"odoc-lead":{},"odoc-fragment":{},"odoc-callout":{}}});
    let body = format!(
        r#"<section data-odoc="{id}" class="odoc-cover">
<h1 data-odoc="{heading}">{}</h1>
</section>"#,
        crate::mutation::escape(title)?
    );
    shell(
        title,
        manifest,
        &css,
        &body,
        SLIDE,
        "Insert --tag section beside a slide. Insert --tag aside for speaker notes.\nUse restyle --token odoc-fragment for staged reveals. Request images by id.",
    )
}
