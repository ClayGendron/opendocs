//! Strict byte-level scanner for opendocs canonical HTML.
//!
//! Deliberately *not* a DOM parser. `validate` has to catch ODOC-R010
//! (implied close), ODOC-R011 (attribute quoting) and ODOC-R014 (void form),
//! and an HTML5 tree builder normalizes away all three before anyone can
//! look: it closes `<p>` implicitly, forgets that an attribute was
//! single-quoted, and drops the stray `/` in `<hr />`. So the scanner
//! keeps the source shape exactly as written and hands every token a byte
//! span, which is also what lets diagnostics cite `file:line`.
//!
//! It is lenient by construction: deviations are *recorded*, not rejected.
//! Judging them is `validate`'s job (see `crate::validate`), because a
//! scanner that refused non-canonical input could never report which rule
//! the input broke.

/// A half-open byte range into the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    pub fn slice<'a>(&self, src: &'a str) -> &'a str {
        &src[self.start..self.end]
    }
}

/// How an attribute value was quoted in the source. ODOC-R011 requires
/// `Double`; the other two variants exist so the rule can fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quote {
    Double,
    Single,
    /// Bare value (`data-odoc=a7k2mq`) or a valueless boolean attribute.
    Unquoted,
}

#[derive(Debug, Clone)]
pub struct Attr {
    pub name: String,
    /// Entity-decoded value.
    pub value: String,
    pub quote: Quote,
    /// False for a valueless boolean attribute, which ODOC-R011 must not
    /// mistake for an unquoted value.
    pub has_value: bool,
    /// Span covering `name="value"` as written.
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum Token {
    Doctype {
        span: Span,
    },
    Start {
        name: String,
        attrs: Vec<Attr>,
        /// True when the tag was written `<hr />` — an ODOC-R014 violation
        /// for void elements, meaningless HTML otherwise.
        self_closing: bool,
        /// Spans of junk inside the tag that is neither attribute nor
        /// whitespace (ODOC-R011's "no stray junk" half).
        stray: Vec<Span>,
        span: Span,
    },
    End {
        name: String,
        span: Span,
    },
    Text {
        span: Span,
    },
    Comment {
        span: Span,
    },
    /// Verbatim content of a `script`/`style` element. Never entity-decoded:
    /// raw-text elements have no entities, and the manifest island depends
    /// on its bytes surviving untouched (ODOC-R013).
    RawText {
        span: Span,
    },
}

impl Token {
    pub fn span(&self) -> Span {
        match self {
            Token::Doctype { span }
            | Token::Start { span, .. }
            | Token::End { span, .. }
            | Token::Text { span }
            | Token::Comment { span }
            | Token::RawText { span } => *span,
        }
    }

    /// Start-tag name, lowercased, or `None` for other tokens.
    pub fn start_name(&self) -> Option<&str> {
        match self {
            Token::Start { name, .. } => Some(name),
            _ => None,
        }
    }

    pub fn attr(&self, want: &str) -> Option<&Attr> {
        match self {
            Token::Start { attrs, .. } => attrs.iter().find(|a| a.name == want),
            _ => None,
        }
    }
}

/// Elements whose content is raw text rather than markup.
fn is_raw_text(name: &str) -> bool {
    matches!(name, "script" | "style")
}

/// The void elements reachable in the v0.1 content model plus the shell's
/// `meta`/`link`. Void elements never have an end tag (ODOC-R014).
pub fn is_void(name: &str) -> bool {
    matches!(name, "img" | "hr" | "br" | "meta" | "link")
}

pub fn scan(src: &str) -> Vec<Token> {
    Scanner {
        src,
        b: src.as_bytes(),
        pos: 0,
    }
    .run()
}

struct Scanner<'a> {
    src: &'a str,
    b: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn run(mut self) -> Vec<Token> {
        let mut out = Vec::new();
        while self.pos < self.b.len() {
            if self.b[self.pos] == b'<' {
                if self.starts_with_ci("<!--") {
                    out.push(self.comment());
                    continue;
                }
                if self.starts_with_ci("<!doctype") {
                    out.push(self.doctype());
                    continue;
                }
                if self.starts_with_ci("</") {
                    out.push(self.end_tag());
                    continue;
                }
                if self
                    .b
                    .get(self.pos + 1)
                    .is_some_and(|c| c.is_ascii_alphabetic())
                {
                    let tok = self.start_tag();
                    // A raw-text element swallows everything up to its own
                    // end tag; scanning its body as markup would misread
                    // CSS `>` combinators and JSON `<` alike.
                    if let Some(name) = tok.start_name()
                        && is_raw_text(name)
                    {
                        let name = name.to_string();
                        out.push(tok);
                        out.push(self.raw_text(&name));
                        continue;
                    }
                    out.push(tok);
                    continue;
                }
            }
            out.push(self.text());
        }
        out
    }

    /// Compares bytes, never `&str` slices: `self.pos + pat.len()` is not
    /// guaranteed to land on a char boundary (`<é` is the minimal case), and
    /// slicing a `&str` there panics.
    fn starts_with_ci(&self, pat: &str) -> bool {
        let end = self.pos + pat.len();
        end <= self.b.len() && self.b[self.pos..end].eq_ignore_ascii_case(pat.as_bytes())
    }

    /// Advance to just past the next occurrence of `needle`, or to EOF.
    /// Returns the position where the token ends.
    fn consume_through(&mut self, needle: &str) -> usize {
        match self.src[self.pos..].find(needle) {
            Some(off) => {
                self.pos += off + needle.len();
                self.pos
            }
            None => {
                self.pos = self.b.len();
                self.pos
            }
        }
    }

    fn comment(&mut self) -> Token {
        let start = self.pos;
        let end = self.consume_through("-->");
        Token::Comment {
            span: Span::new(start, end),
        }
    }

    fn doctype(&mut self) -> Token {
        let start = self.pos;
        let end = self.consume_through(">");
        Token::Doctype {
            span: Span::new(start, end),
        }
    }

    fn end_tag(&mut self) -> Token {
        let start = self.pos;
        self.pos += 2; // `</`
        let name = self.tag_name();
        let end = self.consume_through(">");
        Token::End {
            name,
            span: Span::new(start, end),
        }
    }

    fn text(&mut self) -> Token {
        let start = self.pos;
        // Step at least one byte so a stray `<` that begins nothing cannot
        // stall the loop.
        self.pos += 1;
        while self.pos < self.b.len() && self.b[self.pos] != b'<' {
            self.pos += 1;
        }
        Token::Text {
            span: Span::new(start, self.pos),
        }
    }

    fn raw_text(&mut self, name: &str) -> Token {
        let start = self.pos;
        let close = format!("</{name}");
        let end = match self.src[self.pos..].to_ascii_lowercase().find(&close) {
            Some(off) => {
                self.pos += off;
                self.pos
            }
            None => {
                self.pos = self.b.len();
                self.pos
            }
        };
        Token::RawText {
            span: Span::new(start, end),
        }
    }

    fn tag_name(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.b.len()
            && (self.b[self.pos].is_ascii_alphanumeric() || self.b[self.pos] == b'-')
        {
            self.pos += 1;
        }
        self.src[start..self.pos].to_ascii_lowercase()
    }

    fn skip_ws(&mut self) -> bool {
        let start = self.pos;
        while self.pos < self.b.len() && self.b[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        self.pos > start
    }

    fn start_tag(&mut self) -> Token {
        let start = self.pos;
        self.pos += 1; // `<`
        let name = self.tag_name();
        let mut attrs = Vec::new();
        let mut stray = Vec::new();
        let mut self_closing = false;

        loop {
            if self.pos >= self.b.len() {
                break;
            }
            self.skip_ws();
            match self.b.get(self.pos) {
                None => break,
                Some(b'>') => {
                    self.pos += 1;
                    break;
                }
                Some(b'/') => {
                    // Only a `/` immediately before `>` is the self-closing
                    // form; anywhere else it is stray junk.
                    if self.b.get(self.pos + 1) == Some(&b'>') {
                        self_closing = true;
                        self.pos += 2;
                        break;
                    }
                    stray.push(Span::new(self.pos, self.pos + 1));
                    self.pos += 1;
                }
                Some(c) if c.is_ascii_alphabetic() || *c == b'_' || *c == b':' => {
                    attrs.push(self.attr());
                }
                Some(_) => {
                    let from = self.pos;
                    self.pos += 1;
                    while self.pos < self.b.len()
                        && !self.b[self.pos].is_ascii_whitespace()
                        && self.b[self.pos] != b'>'
                        && !self.b[self.pos].is_ascii_alphanumeric()
                    {
                        self.pos += 1;
                    }
                    stray.push(Span::new(from, self.pos));
                }
            }
        }

        Token::Start {
            name,
            attrs,
            self_closing,
            stray,
            span: Span::new(start, self.pos),
        }
    }

    fn attr(&mut self) -> Attr {
        let start = self.pos;
        while self.pos < self.b.len()
            && !self.b[self.pos].is_ascii_whitespace()
            && !matches!(self.b[self.pos], b'=' | b'>' | b'/')
        {
            self.pos += 1;
        }
        let name = self.src[start..self.pos].to_ascii_lowercase();

        let save = self.pos;
        self.skip_ws();
        if self.b.get(self.pos) != Some(&b'=') {
            // Valueless boolean attribute; whitespace we skipped belongs to
            // the tag, not to us.
            self.pos = save;
            return Attr {
                name,
                value: String::new(),
                quote: Quote::Unquoted,
                has_value: false,
                span: Span::new(start, save),
            };
        }
        self.pos += 1; // `=`
        self.skip_ws();

        let (raw, quote) = match self.b.get(self.pos) {
            Some(b'"') => {
                self.pos += 1;
                let vs = self.pos;
                while self.pos < self.b.len() && self.b[self.pos] != b'"' {
                    self.pos += 1;
                }
                let raw = &self.src[vs..self.pos];
                self.pos = (self.pos + 1).min(self.b.len());
                (raw, Quote::Double)
            }
            Some(b'\'') => {
                self.pos += 1;
                let vs = self.pos;
                while self.pos < self.b.len() && self.b[self.pos] != b'\'' {
                    self.pos += 1;
                }
                let raw = &self.src[vs..self.pos];
                self.pos = (self.pos + 1).min(self.b.len());
                (raw, Quote::Single)
            }
            _ => {
                let vs = self.pos;
                while self.pos < self.b.len()
                    && !self.b[self.pos].is_ascii_whitespace()
                    && self.b[self.pos] != b'>'
                {
                    self.pos += 1;
                }
                (&self.src[vs..self.pos], Quote::Unquoted)
            }
        };

        Attr {
            name,
            value: decode_entities(raw),
            quote,
            has_value: true,
            span: Span::new(start, self.pos),
        }
    }
}

/// Longest byte sequence that can be an entity this decoder recognizes.
/// The bound is the largest numeric character reference, `&#x10FFFF;` —
/// `&`, `#`, `x`, six hex digits for the maximum Unicode scalar value, and
/// `;`. The decimal form `&#1114111;` is one shorter, and every named
/// entity in the v0.1 set (`amp` … `nbsp`) is shorter still. A `;` further
/// away than this cannot terminate anything we would decode, so the `&` is
/// literal text.
const MAX_ENTITY_BYTES: usize = 10;

/// Decode the entity set the v0.1 content model can produce. Unknown
/// entities pass through verbatim rather than being mangled.
pub fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let tail = &rest[amp..];
        // Scan bytes for the `;`: a fixed char-slice window would panic when
        // the cut lands inside a multibyte character, and a bare `&` in
        // ordinary prose is legal text that must not crash the reader.
        let window = tail.len().min(MAX_ENTITY_BYTES);
        let Some(semi) = tail.as_bytes()[..window].iter().position(|&b| b == b';') else {
            out.push('&');
            rest = &tail[1..];
            continue;
        };
        let name = &tail[1..semi];
        let decoded = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            _ => name
                .strip_prefix('#')
                .and_then(|n| match n.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => n.parse::<u32>().ok(),
                })
                .and_then(char::from_u32),
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &tail[semi + 1..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// 1-based line and column for a byte offset. The column counts characters,
/// not bytes, so a diagnostic on a line containing non-ASCII prose points
/// where a human's cursor would be.
pub fn line_col(src: &str, offset: usize) -> (usize, usize) {
    // Clamp to a char boundary: offsets come from byte spans and a caller
    // may hand us one that lands mid-character.
    let mut cut = offset.min(src.len());
    while cut > 0 && !src.is_char_boundary(cut) {
        cut -= 1;
    }
    let upto = &src[..cut];
    let line = upto.matches('\n').count() + 1;
    let col = upto
        .rfind('\n')
        .map_or(upto.chars().count(), |nl| upto[nl + 1..].chars().count())
        + 1;
    (line, col)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn starts(src: &str) -> Vec<Token> {
        scan(src)
    }

    #[test]
    fn records_single_quotes_rather_than_normalizing_them() {
        let toks = starts("<p data-odoc='a7k2mq'>hi</p>");
        let attr = toks[0].attr("data-odoc").expect("data-odoc");
        assert_eq!(attr.quote, Quote::Single);
        assert_eq!(attr.value, "a7k2mq");
    }

    #[test]
    fn records_self_closing_slash() {
        let toks = starts("<hr data-odoc=\"r0he6t\" />");
        assert!(matches!(
            toks[0],
            Token::Start {
                self_closing: true,
                ..
            }
        ));
    }

    #[test]
    fn raw_text_swallows_markup_like_bytes() {
        let toks = starts("<style id=\"odoc-theme\">p > a { content: \"<\"; }</style>");
        let raw = toks
            .iter()
            .find_map(|t| match t {
                Token::RawText { span } => Some(*span),
                _ => None,
            })
            .expect("raw text");
        assert_eq!(
            raw.slice("<style id=\"odoc-theme\">p > a { content: \"<\"; }</style>"),
            "p > a { content: \"<\"; }"
        );
    }

    #[test]
    fn stray_junk_inside_a_tag_is_recorded() {
        let toks = starts("<p data-odoc=\"a7k2mq\" / >x</p>");
        let Token::Start { stray, .. } = &toks[0] else {
            panic!("expected start tag");
        };
        assert_eq!(stray.len(), 1);
    }

    #[test]
    fn decodes_the_v01_entity_set() {
        assert_eq!(
            decode_entities("a &amp; b &lt;c&gt; &#39;d&#39;"),
            "a & b <c> 'd'"
        );
        assert_eq!(decode_entities("&unknown; stays"), "&unknown; stays");
    }

    #[test]
    fn multibyte_after_a_lone_angle_bracket_does_not_panic() {
        // `<é` puts a multibyte char exactly where the tag-name probes
        // slice. Malformed input must produce tokens, never a panic —
        // `validate` has to be able to report on a broken file.
        for src in ["<é", "<", "<!é", "</é", "<!doctypé", "&", "<a href=\"é"] {
            let _ = scan(src);
        }
    }

    #[test]
    fn bare_ampersand_before_multibyte_does_not_panic() {
        // A bare `&` is legal prose; the entity window must not cut a char.
        assert_eq!(
            decode_entities("Hello &0123456789é x."),
            "Hello &0123456789é x."
        );
        assert_eq!(decode_entities("&é"), "&é");
        assert_eq!(decode_entities("a & b"), "a & b");
    }

    #[test]
    fn entity_window_covers_the_largest_reference_we_decode() {
        // The bound must admit the longest thing we can decode…
        assert_eq!("&#x10FFFF;".len(), MAX_ENTITY_BYTES);
        assert_eq!(decode_entities("&#x10FFFF;"), "\u{10FFFF}");
        assert_eq!(decode_entities("&#1114111;"), "\u{10FFFF}");
        // …and reject a `;` beyond it as ordinary text.
        assert_eq!(decode_entities("&#x0000010FFFF;"), "&#x0000010FFFF;");
    }

    #[test]
    fn columns_count_characters_not_bytes() {
        let src = "héllo\nwörld";
        assert_eq!(line_col(src, "héllo\nw".len()), (2, 2));
        // An offset landing mid-character clamps instead of panicking.
        let _ = line_col(src, 2);
    }

    #[test]
    fn line_col_is_one_based() {
        assert_eq!(line_col("ab\ncd", 0), (1, 1));
        assert_eq!(line_col("ab\ncd", 3), (2, 1));
        assert_eq!(line_col("ab\ncd", 4), (2, 2));
    }
}
