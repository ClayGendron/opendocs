//! An outline over the shared core. Never write a projection back as HTML.
use opendocs_core::{
    Document,
    mutation::{self, Change, Op, Options},
    output::CliError,
    scan::{Token, decode_entities},
    sheet,
};
use std::fs;

pub struct Item {
    pub id: String,
    pub label: String,
    pub text: String,
    pub value: Option<String>,
}

pub struct Session {
    pub kind: &'static str,
    pub title: String,
    pub items: Vec<Item>,
    pub selected: usize,
    pub draft: String,
    path: String,
    source: String,
}

fn describe(e: CliError) -> String {
    format!("{} · {e}", e.payload.code)
}

// Addresses have already passed core validation. Sort by row then column,
// including AA after Z, without allocating a rectangular grid.
fn row_order(key: &str) -> (usize, &str, usize, &str) {
    let (column, row) = key.split_at(key.find(|c: char| c.is_ascii_digit()).unwrap_or(0));
    (row.len(), row, column.len(), column)
}

// The core handles a subset of HTML entities. Re-escaping an unresolved
// named reference would silently turn it into literal text on the next save.
fn plain_text(raw: &str) -> Option<String> {
    for (start, _) in raw.match_indices('&') {
        let tail = &raw[start + 1..];
        // HTML remaps some numeric references (e.g. &#128; to €).
        // Keep this probe conservative until core has a lossless text projection.
        if tail.starts_with('#') {
            return None;
        }
        if tail.starts_with(|c: char| c.is_ascii_alphanumeric()) {
            let end = tail.find(';')?;
            let reference = &raw[start..start + end + 2];
            if reference[1..].contains('&') || decode_entities(reference) == reference {
                return None;
            }
        }
    }
    Some(decode_entities(raw))
}

fn items(doc: &Document) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    if doc.book() {
        for mut tab in sheet::parse(doc).map_err(describe)? {
            // Two entry points in a new workbook, plus every populated cell.
            for key in ["A1", "B1"] {
                tab.cells.entry(key.into()).or_default();
            }
            let mut cells: Vec<_> = tab.cells.iter().collect();
            cells.sort_unstable_by_key(|(key, _)| row_order(key));
            for (key, text) in cells {
                items.push(Item {
                    id: tab.id.clone(),
                    label: format!("{}!{key}", tab.name),
                    text: text.clone(),
                    value: Some(tab.value(key).to_owned()),
                });
            }
        }
    } else {
        'blocks: for block in doc.blocks.iter().filter(|b| b.editable_text()) {
            let Some(id) = &block.id else { continue };
            // Op::Edit replaces the entire inner HTML. Skip rich text, comments
            // and other structures rather than silently flattening them.
            let mut raw = String::new();
            for token in &doc.tokens[block.inner_tokens.clone()] {
                let Token::Text { span } = token else {
                    continue 'blocks;
                };
                raw.push_str(span.slice(&doc.src));
            }
            let Some(text) = plain_text(&raw) else {
                continue;
            };
            items.push(Item {
                id: id.clone(),
                label: block.tag.clone(),
                text,
                value: None,
            });
        }
    }
    Ok(items)
}

impl Session {
    pub fn open(path: &str) -> Result<Self, String> {
        if path == "-"
            || !fs::symlink_metadata(path)
                .map_err(|e| e.to_string())?
                .is_file()
        {
            return Err("Choose a regular local OpenDocs file".into());
        }
        let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::from_source(path, source)
    }

    fn from_source(path: &str, source: String) -> Result<Self, String> {
        let doc = Document::parse(source);
        for warning in mutation::check(&doc).map_err(describe)? {
            eprintln!("{} · {}", warning.code, warning.message);
        }
        let items = items(&doc)?;
        let draft = items
            .first()
            .ok_or("No editable plain blocks or cells")?
            .text
            .clone();
        Ok(Self {
            kind: doc.doc_type().ok_or("Missing document type")?.as_str(),
            title: doc.title().unwrap_or_else(|| path.into()),
            items,
            selected: 0,
            draft,
            path: path.into(),
            source: doc.src,
        })
    }

    pub fn current(&self) -> &Item {
        &self.items[self.selected]
    }

    pub fn dirty(&self) -> bool {
        self.draft != self.current().text
    }

    pub fn select(&mut self, index: usize) -> Result<(), String> {
        if self.dirty() {
            return Err("Save or discard this draft before moving".into());
        }
        let item = self
            .items
            .get(index)
            .ok_or("This row is no longer available")?;
        self.draft.clone_from(&item.text);
        self.selected = index;
        Ok(())
    }

    pub fn save(&mut self) -> Result<(), String> {
        if !self.dirty() {
            return Ok(());
        }
        let item = self.current();
        let change = if item.value.is_some() {
            Change::Sheet(sheet::Edit::Set {
                range: item.label.clone(),
                values: vec![vec![self.draft.clone()]],
            })
        } else {
            Change::Batch(vec![Op::Edit {
                id: item.id.clone(),
                text: self.draft.clone(),
            }])
        };
        let receipt = mutation::save(
            &self.path,
            None,
            None,
            change,
            Options {
                expected: Some(&self.source),
                ..Options::default()
            },
        )
        .map_err(describe)?;
        let mut next = Self::from_source(&self.path, receipt.data.document)
            .map_err(|e| format!("Saved. Reopen file · {e}"))?;
        // Keep selection by identity. Clearing a cell can remove it from the outline.
        if let Some(index) = next
            .items
            .iter()
            .position(|i| i.id == item.id && i.label == item.label)
        {
            next.select(index)?;
        }
        *self = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
