//! The §11 measurement contract, so every tool measures budgets the same
//! way. `validate` warns on breaches (§11: breaches are project tripwires,
//! not per-file errors); `stats` will report all three.

use crate::doc::{Document, ZoneKind};
use crate::scan::{Span, Token, decode_entities};

pub const WEB_OVERHEAD_CEILING: usize = 20 * 1024;
pub const DOC_OVERHEAD_CEILING: usize = 100 * 1024;
pub const MARKUP_RATIO_CEILING: f64 = 2.0;

#[derive(Debug, Clone, Copy)]
pub struct Budgets {
    pub total_bytes: usize,
    /// `<main id="odoc-content">` through `</main>` inclusive.
    pub content_bytes: usize,
    /// Total minus content-zone bytes.
    pub fixed_overhead: usize,
    /// Content-zone bytes excluding `data:` URI payloads, over plain-text
    /// bytes. `None` when the content zone has no text to divide by.
    pub markup_ratio: Option<f64>,
    pub overhead_ceiling: usize,
}

impl Budgets {
    pub fn overhead_ok(&self) -> bool {
        self.fixed_overhead <= self.overhead_ceiling
    }

    pub fn ratio_ok(&self) -> bool {
        self.markup_ratio.is_none_or(|r| r <= MARKUP_RATIO_CEILING)
    }
}

pub fn measure(doc: &Document) -> Budgets {
    let total_bytes = doc.src.len();
    let overhead_ceiling = match doc.doc_type() {
        Some(t) if t.requires_runtime() => DOC_OVERHEAD_CEILING,
        _ => WEB_OVERHEAD_CEILING,
    };

    let Some(zone) = doc.zone(ZoneKind::Content) else {
        return Budgets {
            total_bytes,
            content_bytes: 0,
            fixed_overhead: total_bytes,
            markup_ratio: None,
            overhead_ceiling,
        };
    };

    // §11 counts the wrapper tags too: open tag through `</main>`.
    let content_start = zone.span.start;
    let content_end = doc.src[zone.inner.end..]
        .find("</main>")
        .map_or(doc.src.len(), |off| zone.inner.end + off + "</main>".len());
    let content_bytes = content_end.saturating_sub(content_start);

    let media_bytes = data_uri_bytes(doc, Span::new(content_start, content_end));
    let text_bytes = plain_text_bytes(doc, Span::new(content_start, content_end));

    let markup_ratio = (text_bytes > 0)
        .then(|| (content_bytes.saturating_sub(media_bytes)) as f64 / text_bytes as f64);

    Budgets {
        total_bytes,
        content_bytes,
        fixed_overhead: total_bytes - content_bytes,
        markup_ratio,
        overhead_ceiling,
    }
}

/// Byte length of every `data:` URI attribute value in the range. D-0004
/// accounts for base64's fixed +33% separately, so the markup ratio must
/// not charge structural overhead for image payloads.
fn data_uri_bytes(doc: &Document, range: Span) -> usize {
    doc.tokens
        .iter()
        .filter(|t| {
            let s = t.span();
            s.start >= range.start && s.end <= range.end
        })
        .filter_map(|t| match t {
            Token::Start { attrs, .. } => Some(attrs),
            _ => None,
        })
        .flatten()
        .filter(|a| a.value.starts_with("data:"))
        .map(|a| a.value.len())
        .sum()
}

/// Plain text of the range: tags stripped, entities decoded, whitespace
/// kept as written.
fn plain_text_bytes(doc: &Document, range: Span) -> usize {
    doc.tokens
        .iter()
        .filter_map(|t| match t {
            // In a workbook the literal JSON island is canonical content.
            Token::RawText { span }
                if doc.book() && span.start >= range.start && span.end <= range.end =>
            {
                Some(span.end - span.start)
            }
            Token::Text { span } if span.start >= range.start && span.end <= range.end => {
                Some(decode_entities(span.slice(&doc.src)).len())
            }
            _ => None,
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Pins are the S-0008 (paged view) verification numbers in
    // Appendix A; the pre-rename set (2272/2056/1.33, 1.48, 3539) is
    // preserved there as the S-0001 block.
    #[test]
    fn web_minimal_matches_the_published_appendix_a_numbers() {
        let doc = Document::parse(include_str!("../../../spec/fixtures/web-minimal.html"));
        let b = measure(&doc);
        assert_eq!(b.total_bytes, 2297);
        assert_eq!(b.fixed_overhead, 2077);
        assert!(b.overhead_ok());
        let ratio = b.markup_ratio.expect("ratio");
        assert!((ratio - 1.35).abs() < 0.01, "ratio was {ratio}");
    }

    #[test]
    fn web_article_ratio_is_the_1_51_early_warning() {
        let doc = Document::parse(include_str!("../../../spec/fixtures/web-article.html"));
        let b = measure(&doc);
        let ratio = b.markup_ratio.expect("ratio");
        assert!((ratio - 1.51).abs() < 0.01, "ratio was {ratio}");
        assert!(b.ratio_ok());
    }

    #[test]
    fn doc_minimal_uses_the_doc_type_ceiling() {
        let doc = Document::parse(include_str!("../../../spec/fixtures/doc-minimal.html"));
        let b = measure(&doc);
        assert_eq!(b.total_bytes, 6490);
        assert_eq!(b.overhead_ceiling, DOC_OVERHEAD_CEILING);
        assert!(b.overhead_ok());
    }
}
