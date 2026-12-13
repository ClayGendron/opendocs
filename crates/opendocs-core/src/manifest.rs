//! The manifest island: schema v0.1 (§5) and canonical serialization (§7).

use serde_json::{Map, Value};
use std::fmt::Write as _;

pub const FORMAT_V01: &str = "opendocs/0.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocType {
    Web,
    Doc,
    Slide,
    Sheet,
}

impl DocType {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "web" => Some(Self::Web),
            "doc" => Some(Self::Doc),
            "slide" => Some(Self::Slide),
            "sheet" => Some(Self::Sheet),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Doc => "doc",
            Self::Slide => "slide",
            Self::Sheet => "sheet",
        }
    }

    /// ODOC-R003: every type but `web` carries the runtime zone.
    pub fn requires_runtime(self) -> bool {
        self != Self::Web
    }

    /// v0.1 tools must refuse to mutate these and report them as
    /// valid-but-unsupported (§4).
    pub fn is_supported_v01(self) -> bool {
        matches!(self, Self::Web | Self::Doc)
    }

    pub const ALL: [&'static str; 4] = ["web", "doc", "slide", "sheet"];
}

#[derive(Debug, Clone)]
pub struct Manifest {
    pub value: Value,
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Self, serde_json::Error> {
        Ok(Self {
            value: serde_json::from_str(text)?,
        })
    }

    fn get(&self, key: &str) -> Option<&Value> {
        self.value.as_object()?.get(key)
    }

    pub fn format(&self) -> Option<&str> {
        self.get("format")?.as_str()
    }

    pub fn doc_type(&self) -> Option<DocType> {
        DocType::parse(self.get("type")?.as_str()?)
    }

    /// The raw `type` string even when it is not a valid enum member, so
    /// ODOC-R005 can name what it actually found.
    pub fn type_str(&self) -> Option<&str> {
        self.get("type")?.as_str()
    }

    pub fn page(&self) -> Option<&Map<String, Value>> {
        self.get("page")?.as_object()
    }

    pub fn style_tokens(&self) -> Vec<String> {
        self.get("styles")
            .and_then(Value::as_object)
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default()
    }

    /// The declared format version when it is well-formed but not v0.1 —
    /// the `UNSUPPORTED_VERSION` path (§5, §12): this tool cannot know
    /// another version's schema, so version-scoped checks (ODOC-R017 and
    /// §5 detail) are suppressed for such files.
    pub fn declares_other_version(&self) -> Option<&str> {
        self.format()
            .filter(|f| is_format_string(f) && *f != FORMAT_V01)
    }
}

/// Schema violations, as human-readable messages. Empty means the manifest
/// conforms to §5. Unknown keys are not this function's job: they are
/// ODOC-R017's ([`unknown_key_errors`]), applied only to files declaring
/// v0.1 — §12's append-only reader contract requires ignoring unknown keys
/// in files declaring newer versions.
pub fn schema_errors(value: &Value) -> Vec<String> {
    let mut errs = Vec::new();
    let Some(obj) = value.as_object() else {
        errs.push("manifest must be a JSON object".into());
        return errs;
    };

    match obj.get("format").and_then(Value::as_str) {
        None => errs.push("missing required string key `format`".into()),
        Some(f) if !is_format_string(f) => {
            errs.push(format!(
                "`format` must be \"opendocs/<major>.<minor>\", found {f:?}"
            ));
        }
        Some(_) => {}
    }

    let doc_type = match obj.get("type").and_then(Value::as_str) {
        None => {
            errs.push("missing required string key `type`".into());
            None
        }
        Some(t) => match DocType::parse(t) {
            None => {
                errs.push(format!(
                    "`type` must be one of {}, found {t:?}",
                    DocType::ALL.join(" | ")
                ));
                None
            }
            Some(dt) => Some(dt),
        },
    };

    if let Some(version) = obj.get("workbook")
        && (obj.get("type").and_then(Value::as_str) != Some("sheet")
            || version.as_u64() != Some(1)
            || obj.contains_key("page"))
    {
        errs.push("workbook requires sheet type, model 1 and no page settings".into());
    }
    if let Some(deck) = obj.get("deck") {
        if doc_type != Some(DocType::Slide)
            || !matches!(deck.as_str(), Some("16:9" | "4:3"))
            || obj.contains_key("page")
        {
            errs.push("deck requires slide type, 16:9 or 4:3, and no page settings".into());
        }
    }
    match (doc_type, obj.get("page")) {
        (Some(DocType::Web), Some(_)) => {
            errs.push("`page` MUST be absent for web-type documents".into());
        }
        (Some(DocType::Doc), None) => {
            errs.push("`page` is required for doc-type documents".into());
        }
        (_, Some(page)) => match page.as_object() {
            None => errs.push("`page` must be an object".into()),
            Some(p) => errs.extend(page_errors(p)),
        },
        (_, None) => {}
    }

    if let Some(styles) = obj.get("styles") {
        match styles.as_object() {
            None => errs.push("`styles` must be an object".into()),
            Some(map) => {
                for (name, v) in map {
                    if !is_token_name(name) {
                        errs.push(format!("style token {name:?} must match ^odoc-[a-z0-9-]+$"));
                    }
                    if !v.is_object() {
                        errs.push(format!("style token {name:?} must map to an object"));
                    }
                }
            }
        }
    }

    errs
}

/// ODOC-R017 (D-0009): the manifest is closed-world for the version the
/// file declares. Every level of the §5 schema is covered — top level,
/// `page.*`, `page.size.*`, and the reserved `{}` values in `styles`.
/// Callers gate on the declared version; this function assumes v0.1.
pub fn unknown_key_errors(value: &Value) -> Vec<String> {
    let mut errs = Vec::new();
    let Some(obj) = value.as_object() else {
        return errs; // not-an-object is ODOC-R005's finding
    };

    for key in obj.keys() {
        if key == "workbook" && obj.get("type").and_then(Value::as_str) == Some("sheet") {
            continue;
        }
        if key == "deck" && obj.get("type").and_then(Value::as_str) == Some("slide") {
            continue;
        }
        if !matches!(key.as_str(), "format" | "type" | "page" | "styles") {
            errs.push(format!(
                "unknown manifest key `{key}` (§5 defines: format, page, styles, type)"
            ));
        }
    }

    if let Some(page) = obj.get("page").and_then(Value::as_object) {
        for key in page.keys() {
            if !matches!(key.as_str(), "size" | "margins" | "orientation") {
                errs.push(format!(
                    "unknown manifest key `page.{key}` (§5 defines: margins, orientation, size)"
                ));
            }
        }
        if let Some(size) = page.get("size").and_then(Value::as_object) {
            for key in size.keys() {
                if !matches!(key.as_str(), "height" | "width") {
                    errs.push(format!(
                        "unknown manifest key `page.size.{key}` (§5 defines: height, width)"
                    ));
                }
            }
        }
    }

    if let Some(styles) = obj.get("styles").and_then(Value::as_object) {
        for (token, v) in styles {
            if let Some(meta) = v.as_object() {
                for key in meta.keys() {
                    errs.push(format!(
                        "unknown manifest key `styles.{token}.{key}` (the token object is reserved and MUST be empty in v0.1)"
                    ));
                }
            }
        }
    }

    errs
}

fn page_errors(page: &Map<String, Value>) -> Vec<String> {
    let mut errs = Vec::new();
    match page.get("size") {
        None => errs.push("`page.size` is required".into()),
        Some(Value::String(s)) if matches!(s.as_str(), "a4" | "letter" | "legal") => {}
        Some(Value::Object(o)) => {
            for k in ["height", "width"] {
                if !o.get(k).is_some_and(Value::is_string) {
                    errs.push(format!("`page.size.{k}` must be a CSS length string"));
                }
            }
        }
        Some(other) => errs.push(format!(
            "`page.size` must be \"a4\" | \"letter\" | \"legal\" or {{height, width}}, found {other}"
        )),
    }

    match page.get("margins") {
        None => errs.push("`page.margins` is required".into()),
        Some(Value::String(_)) => {}
        Some(_) => errs.push("`page.margins` must be a CSS margin shorthand string".into()),
    }

    match page.get("orientation") {
        None => {}
        Some(Value::String(s)) if matches!(s.as_str(), "portrait" | "landscape") => {}
        Some(other) => errs.push(format!(
            "`page.orientation` must be \"portrait\" | \"landscape\", found {other}"
        )),
    }

    errs
}

fn is_format_string(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("opendocs/") else {
        return false;
    };
    let mut parts = rest.split('.');
    let (Some(major), Some(minor), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !major.is_empty()
        && !minor.is_empty()
        && major.bytes().all(|c| c.is_ascii_digit())
        && minor.bytes().all(|c| c.is_ascii_digit())
}

fn is_token_name(s: &str) -> bool {
    s.strip_prefix("odoc-").is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    })
}

/// ODOC-R013 canonical serialization: LF newlines, two-space indent, keys
/// sorted by Unicode code point at every level, minimal escaping plus `<`
/// escaped as `<`, non-ASCII raw. Does not include the surrounding
/// newlines that separate the island from its tags.
pub fn canonical_json(value: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, value, 0);
    out
}

fn write_value(out: &mut String, value: &Value, depth: usize) {
    match value {
        Value::Object(map) if map.is_empty() => out.push_str("{}"),
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| a.chars().cmp(b.chars()));
            out.push_str("{\n");
            for (i, key) in keys.iter().enumerate() {
                indent(out, depth + 1);
                write_string(out, key);
                out.push_str(": ");
                write_value(out, &map[*key], depth + 1);
                if i + 1 < keys.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            indent(out, depth);
            out.push('}');
        }
        Value::Array(items) if items.is_empty() => out.push_str("[]"),
        Value::Array(items) => {
            out.push_str("[\n");
            for (i, item) in items.iter().enumerate() {
                indent(out, depth + 1);
                write_value(out, item, depth + 1);
                if i + 1 < items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            indent(out, depth);
            out.push(']');
        }
        Value::String(s) => write_string(out, s),
        Value::Null => out.push_str("null"),
        Value::Bool(b) => {
            let _ = write!(out, "{b}");
        }
        Value::Number(n) => {
            let _ = write!(out, "{n}");
        }
    }
}

fn indent(out: &mut String, depth: usize) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            // The whole point of ODOC-R013: `</script>` inside a string would
            // otherwise truncate the island the moment a browser reads it.
            '<' => out.push_str("\\u003C"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Keys sorted by code point at every level, as written in the source.
/// Requires serde_json's `preserve_order` feature to be meaningful.
pub fn keys_are_sorted(value: &Value) -> bool {
    match value {
        Value::Object(map) => {
            let keys: Vec<&String> = map.keys().collect();
            keys.windows(2)
                .all(|w| w[0].chars().cmp(w[1].chars()) == std::cmp::Ordering::Less)
                && map.values().all(keys_are_sorted)
        }
        Value::Array(items) => items.iter().all(keys_are_sorted),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn web_manifest_rejects_page() {
        let v = json!({"format": "opendocs/0.1", "type": "web", "page": {}});
        assert!(
            schema_errors(&v)
                .iter()
                .any(|e| e.contains("MUST be absent"))
        );
    }

    #[test]
    fn doc_manifest_requires_page_fields() {
        let v = json!({"format": "opendocs/0.1", "type": "doc", "page": {"size": "a4"}});
        assert!(schema_errors(&v).iter().any(|e| e.contains("margins")));
    }

    #[test]
    fn bad_type_is_reported_with_the_value_found() {
        let v = json!({"format": "opendocs/0.1", "type": "webpage"});
        let errs = schema_errors(&v);
        assert!(errs.iter().any(|e| e.contains("\"webpage\"")));
    }

    #[test]
    fn valid_minimal_web_manifest_has_no_errors() {
        let v = json!({"format": "opendocs/0.1", "styles": {}, "type": "web"});
        assert_eq!(schema_errors(&v), Vec::<String>::new());
    }

    #[test]
    fn unknown_keys_are_ignored_per_the_append_only_reader_contract() {
        let v = json!({"format": "opendocs/0.2", "type": "web", "futureKey": 7});
        assert_eq!(schema_errors(&v), Vec::<String>::new());
    }

    #[test]
    fn unknown_keys_are_reported_at_every_schema_level() {
        let v = json!({
            "format": "opendocs/0.1",
            "type": "doc",
            "pages": {},
            "page": {
                "size": {"height": "10in", "width": "8in", "depth": "1in"},
                "margins": "25mm",
                "color": "red"
            },
            "styles": {"odoc-lead": {"weight": "bold"}}
        });
        let errs = unknown_key_errors(&v);
        assert!(errs.iter().any(|e| e.contains("`pages`")), "{errs:#?}");
        assert!(errs.iter().any(|e| e.contains("`page.color`")), "{errs:#?}");
        assert!(
            errs.iter().any(|e| e.contains("`page.size.depth`")),
            "{errs:#?}"
        );
        assert!(
            errs.iter().any(|e| e.contains("`styles.odoc-lead.weight`")),
            "{errs:#?}"
        );
        assert_eq!(errs.len(), 4, "{errs:#?}");
    }

    #[test]
    fn conforming_manifest_has_no_unknown_keys() {
        let v = json!({
            "format": "opendocs/0.1",
            "page": {"margins": "25mm", "orientation": "portrait", "size": "a4"},
            "styles": {"odoc-lead": {}},
            "type": "doc"
        });
        assert_eq!(unknown_key_errors(&v), Vec::<String>::new());
    }

    #[test]
    fn other_version_detection_requires_a_well_formed_format_string() {
        let other = Manifest::parse(r#"{"format": "opendocs/0.2", "type": "web"}"#).unwrap();
        assert_eq!(other.declares_other_version(), Some("opendocs/0.2"));
        let v01 = Manifest::parse(r#"{"format": "opendocs/0.1", "type": "web"}"#).unwrap();
        assert_eq!(v01.declares_other_version(), None);
        // A malformed format string is ODOC-R005's finding, not a version claim.
        let junk = Manifest::parse(r#"{"format": "odocs/9", "type": "web"}"#).unwrap();
        assert_eq!(junk.declares_other_version(), None);
    }

    #[test]
    fn canonical_json_sorts_keys_and_escapes_angle_brackets() {
        let v: Value = serde_json::from_str(r#"{"type":"web","format":"opendocs/0.1"}"#).unwrap();
        assert_eq!(
            canonical_json(&v),
            "{\n  \"format\": \"opendocs/0.1\",\n  \"type\": \"web\"\n}"
        );
        let v = json!({"a": "x <script> y"});
        assert!(canonical_json(&v).contains("\\u003Cscript>"));
        assert!(!canonical_json(&v).contains("</"));
    }

    #[test]
    fn non_ascii_stays_raw() {
        let v = json!({"t": "café — ok"});
        assert!(canonical_json(&v).contains("café — ok"));
    }

    #[test]
    fn sortedness_check_sees_source_order() {
        let unsorted: Value = serde_json::from_str(r#"{"type":"web","format":"x"}"#).unwrap();
        let sorted: Value = serde_json::from_str(r#"{"format":"x","type":"web"}"#).unwrap();
        assert!(!keys_are_sorted(&unsorted));
        assert!(keys_are_sorted(&sorted));
    }
}
