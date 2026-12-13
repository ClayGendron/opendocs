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

fn items(doc: &Document) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    if doc.book() {
        for mut tab in sheet::parse(doc).map_err(describe)? {
            // Two entry points in a new workbook, plus every populated cell.
            for key in ["A1", "B1"] {
                tab.cells.entry(key.into()).or_default();
            }
            for (key, text) in &tab.cells {
                items.push(Item {
                    id: tab.id.clone(),
                    label: format!("{}!{key}", tab.name),
                    text: text.clone(),
                    value: Some(tab.value(key).to_owned()),
                });
            }
        }
    } else {
        for block in doc.blocks.iter().filter(|b| b.editable_text()) {
            let Some(id) = &block.id else { continue };
            // Op::Edit replaces the entire inner HTML. Skip rich text, comments
            // and other structures rather than silently flattening them.
            let text = match &doc.tokens[block.inner_tokens.clone()] {
                [] => String::new(),
                [Token::Text { span }] => decode_entities(span.slice(&doc.src)),
                _ => continue,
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
        self.draft.clone_from(&self.items[index].text);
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
