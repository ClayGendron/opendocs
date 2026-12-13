#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use opendocs_core::{
    Document,
    mutation::{Change, Op, Options, save},
    preview,
    scan::Token,
    sheet,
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
    tabs: Vec<sheet::Tab>,
    selected: Option<String>,
    earlier: bool,
}
#[derive(Serialize)]
struct Leaf {
    id: String,
    tag: String,
    slide: Option<String>,
    token: String,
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
            .filter(|b| {
                b.editable_text() || (doc.deck() && matches!(b.tag.as_str(), "section" | "img"))
            })
            .map(|b| {
                let mut text = Vec::new();
                let mut formatted = false;
                let tag = &doc.tokens[b.token];
                let mut parent = b;
                while let Some(i) = parent.parent {
                    parent = &doc.blocks[i];
                }
                if b.tag == "img" {
                    text.push(
                        tag.attr("alt")
                            .map(|a| a.value.replace('&', "&amp;"))
                            .unwrap_or_default(),
                    );
                }
                if b.editable_text() {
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
                }
                Leaf {
                    slide: if doc.deck() { parent.id.clone() } else { None },
                    token: tag
                        .attr("class")
                        .map(|a| a.value.clone())
                        .unwrap_or_default(),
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
            tabs: if doc.book() {
                sheet::parse(&doc).map_err(|e| e.to_string())?
            } else {
                vec![]
            },
            selected: selected.map(str::to_owned),
            earlier: doc.earlier_reader(),
        })
    }
    fn edit(&mut self, id: String, text: String) -> Result<View, String> {
        self.apply(Change::Batch(vec![Op::Edit { id, text }]))
    }
    fn apply(&mut self, change: Change) -> Result<View, String> {
        let result = save(
            &self.path,
            None,
            None,
            change,
            Options {
                expected: Some(&self.source),
                ..Default::default()
            },
        )
        .map_err(|e| format!("{} ({})", e, e.payload.code))?;
        self.source = result.data.document;
        self.view(result.data.ids.first().map(String::as_str))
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

#[tauri::command]
async fn create_document(
    state: tauri::State<'_, Session>,
    kind: String,
    title: String,
    ratio: String,
) -> Result<Option<View>, String> {
    let change = match kind.as_str() {
        "slide" => Change::Deck { title, ratio },
        "sheet" => Change::Workbook { title },
        "doc" | "web" => Change::Create {
            title,
            paged: kind == "doc",
        },
        _ => return Err("Unknown format".into()),
    };
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_file_name("untitled.html")
        .add_filter("opendocs", &["html"])
        .save_file()
        .await
    else {
        return Ok(None);
    };
    let path = file
        .path()
        .to_str()
        .ok_or("Use a UTF-8 filename")?
        .to_owned();
    if !path.to_ascii_lowercase().ends_with(".html") {
        return Err("Choose a new .html file".into());
    }
    let source = save(&path, None, None, change, Options::default())
        .map_err(|e| e.to_string())?
        .data
        .document;
    let doc = OpenFile { path, source };
    let view = doc.view(None)?;
    *state.lock().map_err(|_| "Session unavailable")? = Some(doc);
    Ok(Some(view))
}

fn change_open(state: &Session, change: Change) -> Result<View, String> {
    state
        .lock()
        .map_err(|_| "Session unavailable")?
        .as_mut()
        .ok_or("Open a file first")?
        .apply(change)
}
#[tauri::command]
async fn select_block(state: tauri::State<'_, Session>, id: String) -> Result<View, String> {
    state
        .lock()
        .map_err(|_| "Session unavailable")?
        .as_ref()
        .ok_or("Open a file first")?
        .view(Some(&id))
}
#[tauri::command]
async fn edit_sheet(state: tauri::State<'_, Session>, edit: sheet::Edit) -> Result<View, String> {
    change_open(&state, Change::Sheet(edit))
}
#[tauri::command]
async fn edit_blocks(state: tauri::State<'_, Session>, edit: Op) -> Result<View, String> {
    change_open(&state, Change::Batch(vec![edit]))
}
#[tauri::command]
async fn choose_image(
    state: tauri::State<'_, Session>,
    id: String,
    alt: String,
    replace: bool,
) -> Result<Option<View>, String> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter(
            "Images",
            &["png", "jpg", "jpeg", "gif", "svg", "bmp", "webp", "avif"],
        )
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let src = opendocs_core::media::embed(file.path().to_str().ok_or("Use a UTF-8 filename")?)
        .map_err(|e| e.to_string())?;
    let op = if replace {
        Op::ImageEdit { id, src, alt }
    } else {
        Op::ImageInsert {
            before: None,
            after: Some(id),
            src,
            alt,
        }
    };
    change_open(&state, Change::Batch(vec![op])).map(Some)
}
#[tauri::command]
async fn export_file(
    state: tauri::State<'_, Session>,
    kind: String,
    target: String,
) -> Result<bool, String> {
    use std::io::Write;
    if !matches!(kind.as_str(), "csv" | "pdf" | "png") {
        return Err("Choose CSV, PDF or PNG".into());
    }
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_file_name(format!("export.{kind}"))
        .add_filter("Export", &[kind.as_str()])
        .save_file()
        .await
    else {
        return Ok(false);
    };
    let out = file
        .path()
        .to_str()
        .ok_or("Use a UTF-8 filename")?
        .to_owned();
    if !out.ends_with(&format!(".{kind}")) {
        return Err(format!("Choose a new .{kind} file"));
    }
    let source = state
        .lock()
        .map_err(|_| "Session unavailable")?
        .as_ref()
        .ok_or("Open a file first")?
        .source
        .clone();
    let doc = Document::parse(source);
    if kind == "csv" {
        let tabs = sheet::parse(&doc).map_err(|e| e.to_string())?;
        let csv = sheet::export(&tabs, &target).map_err(|e| e.to_string())?;
        let mut f = fs::File::create_new(out).map_err(|e| e.to_string())?;
        f.write_all(csv.as_bytes())
            .and_then(|_| f.sync_all())
            .map_err(|e| e.to_string())?;
    } else {
        let r =
            opendocs_core::capture::run(&doc, Some(out), (kind == "png").then_some(target), false);
        if let Some(e) = r.error {
            return Err(e.message);
        }
        if !r.data.is_some_and(|s| s.captured) {
            return Err(r
                .warnings
                .first()
                .map(|w| w.message.clone())
                .unwrap_or("Export failed".into()));
        }
    }
    Ok(true)
}
fn main() {
    tauri::Builder::default()
        .manage(Session::default())
        .invoke_handler(tauri::generate_handler![
            open_document,
            save_document,
            create_document,
            select_block,
            edit_sheet,
            edit_blocks,
            choose_image,
            export_file
        ])
        .run(tauri::generate_context!())
        .expect("could not start opendocs");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deck_and_workbook_roundtrip() {
        for (name, kind) in [("estuary-sheets", "sheet"), ("estuary-slides", "slide")] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("office.html");
            let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../spec/examples/{name}.html"));
            fs::copy(fixture, &path).unwrap();
            let path = path.to_str().unwrap().to_owned();
            let mut doc = OpenFile::open(path.clone()).unwrap();
            let view = doc.view(None).unwrap();
            assert_eq!(view.kind, kind);
            let id = if kind == "sheet" {
                let tab = &view.tabs[0];
                doc.apply(Change::Sheet(sheet::Edit::Set {
                    range: "Survey!B4".into(),
                    values: vec![vec!["9".into()]],
                }))
                .unwrap();
                tab.id.clone()
            } else {
                let slide = &view.blocks[0];
                doc.apply(Change::Batch(vec![Op::Insert {
                    after: Some(slide.id.clone()),
                    before: None,
                    tag: "section".into(),
                    text: "Questions".into(),
                }]))
                .unwrap();
                slide.id.clone()
            };
            let after = OpenFile::open(path).unwrap().view(None).unwrap();
            if kind == "sheet" {
                assert_eq!(after.tabs[0].id, id);
                assert_eq!(after.tabs[1].value("B2"), "17");
            } else {
                assert_eq!(after.blocks[0].id, id);
                assert_eq!(
                    after.blocks.iter().filter(|b| b.tag == "section").count(),
                    4
                );
                assert_eq!(
                    after
                        .blocks
                        .iter()
                        .find(|b| b.tag == "img")
                        .unwrap()
                        .encoded
                        .len(),
                    1
                );
            }
        }
    }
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
