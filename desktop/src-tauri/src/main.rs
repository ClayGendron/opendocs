#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use opendocs_core::{
    Document,
    mutation::{Change, Op, Options, save},
    preview,
    scan::Token,
};
use serde::Serialize;
use std::{fs, sync::Mutex};

struct OpenFile {
    path: String,
    source: String,
}
type Session = Mutex<Option<OpenFile>>;

#[derive(Serialize)]
struct View {
    name: String,
    kind: String,
    html: String,
    blocks: Vec<Leaf>,
}
#[derive(Serialize)]
struct Leaf {
    id: String,
    tag: String,
    encoded: Vec<String>,
    formatted: bool,
}

impl OpenFile {
    fn open(path: String) -> Result<Self, String> {
        let source = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        Ok(Self { source, path })
    }
    fn view(&self, selected: Option<&str>) -> Result<View, String> {
        let doc = Document::parse(self.source.clone());
        let html = preview::editor(&doc, selected, include_bytes!("../fonts/body.woff2"))
            .map_err(|e| e.to_string())?;
        let blocks = doc
            .blocks
            .iter()
            .filter(|b| b.editable_text())
            .map(|b| {
                let mut text = Vec::new();
                let mut formatted = false;
                for t in &doc.tokens[b.inner_tokens.clone()] {
                    match t {
                        Token::Text { span } => text.push(span.slice(&doc.src).to_owned()),
                        Token::Start { name, .. } => {
                            formatted = true;
                            if name == "br" {
                                text.push("\n".to_owned())
                            }
                        }
                        _ => {}
                    }
                }
                Leaf {
                    id: b.id.clone().unwrap_or_default(),
                    tag: b.tag.clone(),
                    encoded: text,
                    formatted,
                }
            })
            .collect();
        Ok(View {
            name: std::path::Path::new(&self.path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            kind: doc.doc_type().ok_or("missing type")?.as_str().into(),
            html,
            blocks,
        })
    }
    fn edit(&mut self, id: String, text: String) -> Result<View, String> {
        let result = save(
            &self.path,
            None,
            None,
            Change::Batch(vec![Op::Edit {
                id: id.clone(),
                text,
            }]),
            Options {
                expected: Some(&self.source),
                ..Default::default()
            },
        )
        .map_err(|e| format!("{} ({})", e, e.payload.code))?;
        self.source = result.data.document;
        self.view(Some(&id))
    }
}

#[tauri::command]
async fn open_document(state: tauri::State<'_, Session>) -> Result<Option<View>, String> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter("opendocs", &["html"])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let path = file
        .path()
        .to_str()
        .ok_or("Use a UTF-8 filename")?
        .to_owned();
    let doc = OpenFile::open(path)?;
    let view = doc.view(None)?;
    *state.lock().map_err(|_| "Session unavailable")? = Some(doc);
    Ok(Some(view))
}
#[tauri::command]
async fn save_document(
    state: tauri::State<'_, Session>,
    id: String,
    text: String,
) -> Result<View, String> {
    state
        .lock()
        .map_err(|_| "Session unavailable")?
        .as_mut()
        .ok_or("Open a file first")?
        .edit(id, text)
}
fn main() {
    tauri::Builder::default()
        .manage(Session::default())
        .invoke_handler(tauri::generate_handler![open_document, save_document])
        .run(tauri::generate_context!())
        .expect("could not start opendocs");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_formats_roundtrip_and_conflict() {
        for kind in ["doc", "web"] {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("sample.html");
            let path = file.to_str().unwrap();
            let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../spec/fixtures/{kind}-minimal.html"));
            let src = fs::read_to_string(fixture).unwrap();
            fs::write(
                &file,
                src.replace(
                    "</main>",
                    r#"<p data-odoc="b12345">Caf&eacute; &mdash; 21 &<!--note-->copy;</p>
</main>"#,
                ),
            )
            .unwrap();
            let mut doc = OpenFile::open(path.to_owned()).unwrap();
            let view = doc.view(None).unwrap();
            assert_eq!(view.kind, kind);
            assert!(view.html.contains("Content-Security-Policy"));
            assert_eq!(
                view.html.contains("odoc-runtime\" data-odoc-version"),
                kind == "doc"
            );
            let first = &view.blocks[0];
            let id = view.blocks[1].id.clone();
            assert_eq!(
                view.blocks[1].encoded,
                ["Caf&eacute; &mdash; 21 &", "copy;"]
            );
            let lock = fs::File::create(dir.path().join(".sample.html.odoc-lock")).unwrap();
            fs2::FileExt::lock_exclusive(&lock).unwrap();
            assert!(
                doc.edit(id.clone(), "lost".into())
                    .err()
                    .unwrap()
                    .contains("file_locked")
            );
            drop(lock);
            let next = doc.edit(id.clone(), "A & B".into()).unwrap();
            assert!(next.html.contains("A &amp; B"));
            let reopened = OpenFile::open(path.to_owned()).unwrap().view(None).unwrap();
            assert_eq!(reopened.blocks[0].id, first.id);
            assert_eq!(reopened.blocks[0].encoded, first.encoded);
            assert_eq!(reopened.blocks[1].id, id);
            assert_eq!(reopened.blocks[1].encoded, ["A &amp; B"]);
            assert!(next.html.contains("data-selection=\"b12345\""));
            assert!(!doc.source.contains("data-selection="));
            fs::write(path, doc.source.replace("A &amp; B", "Agent edit")).unwrap();
            assert!(
                doc.edit(id, "lost".into())
                    .err()
                    .unwrap()
                    .contains("STALE_DOCUMENT")
            );
            assert!(fs::read_to_string(path).unwrap().contains("Agent edit"));
        }
    }
}
