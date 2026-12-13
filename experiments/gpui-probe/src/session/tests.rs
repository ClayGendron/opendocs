use super::*;
use tempfile::{TempDir, tempdir};

fn apply(file: &str, change: Change) {
    mutation::save(file, None, None, change, Options::default()).unwrap();
}

fn sample(change: Change) -> (TempDir, String) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("test.html").to_str().unwrap().to_owned();
    apply(&path, change);
    (dir, path)
}

fn web() -> Change {
    Change::Create {
        paged: false,
        title: "First".into(),
    }
}

#[test]
fn web_doc_and_slide_keep_stable_identity_and_escape_text() {
    for change in [
        web(),
        Change::Create {
            paged: true,
            title: "Memo".into(),
        },
        Change::Deck {
            ratio: "16:9".into(),
            title: "Talk".into(),
        },
    ] {
        let (_dir, path) = sample(change);
        let mut session = Session::open(&path).unwrap();
        let id = session.current().id.clone();
        let before = session.source.clone();
        let text = "  café & <em>菊</em>  ";
        session.draft = text.into();
        assert_eq!(fs::read_to_string(&path).unwrap(), before);
        session.save().unwrap();
        let opened = Session::open(&path).unwrap();
        assert_eq!(opened.current().id, id);
        assert_eq!(opened.draft, text);
        assert!(opened.source.contains("&lt;em&gt;"));
    }
}

#[test]
fn workbook_recalculates_and_reopens_with_formula_intact() {
    let (_dir, path) = sample(Change::Workbook {
        title: "Budget".into(),
    });
    let mut session = Session::open(&path).unwrap();
    let tab = session.current().id.clone();
    session.draft = "2".into();
    assert!(session.select(1).is_err());
    session.save().unwrap();
    session.select(1).unwrap();
    session.draft = "=A1+3".into();
    session.save().unwrap();
    assert_eq!(session.current().label, "Sheet1!B1");
    assert_eq!(session.current().value.as_deref(), Some("5"));
    session.select(0).unwrap();
    session.draft = "9".into();
    session.save().unwrap();
    let mut reopened = Session::open(&path).unwrap();
    reopened.select(1).unwrap();
    assert_eq!(reopened.current().id, tab);
    assert_eq!(reopened.draft, "=A1+3");
    assert_eq!(reopened.current().value.as_deref(), Some("12"));
}

#[test]
fn refuses_to_overwrite_busy_or_changed_files_and_keeps_draft() {
    let (dir, path) = sample(web());
    let mut session = Session::open(&path).unwrap();
    session.draft = "Local edit".into();
    let lock = fs::File::open(dir.path().join(".test.html.odoc-lock")).unwrap();
    fs2::FileExt::lock_exclusive(&lock).unwrap();
    assert!(session.save().unwrap_err().contains("file_locked"));
    assert_eq!(session.source, fs::read_to_string(&path).unwrap());
    drop(lock);

    apply(
        &path,
        Change::Batch(vec![Op::Edit {
            id: session.current().id.clone(),
            text: "Another editor".into(),
        }]),
    );
    assert!(session.save().unwrap_err().contains("STALE_DOCUMENT"));
    assert_eq!(session.draft, "Local edit");
    assert_eq!(Session::open(&path).unwrap().draft, "Another editor");
}

#[test]
fn sparse_sheet_selection_uses_tab_identity_beyond_html_preview() {
    let (_dir, path) = sample(Change::Workbook {
        title: "Two tabs".into(),
    });
    apply(
        &path,
        Change::Sheet(sheet::Edit::Add {
            name: "Actuals".into(),
        }),
    );
    for address in ["A10000", "AA2", "Z2"] {
        apply(
            &path,
            Change::Sheet(sheet::Edit::Set {
                range: format!("Actuals!{address}"),
                values: vec![vec!["4".into()]],
            }),
        );
    }
    let mut session = Session::open(&path).unwrap();
    assert_eq!(session.items.len(), 7);
    assert_eq!(session.items[4].label, "Actuals!Z2");
    assert_eq!(session.items[5].label, "Actuals!AA2");
    session.select(6).unwrap();
    assert_eq!(session.current().label, "Actuals!A10000");
    let id = session.current().id.clone();
    assert_ne!(id, session.items[0].id);
    session.draft = "=Z2+AA2".into();
    session.save().unwrap();
    assert_eq!(session.current().id, id);
    assert_eq!(session.current().value.as_deref(), Some("8"));
}

#[test]
fn rich_text_is_excluded_from_plain_edits() {
    assert_eq!(plain_text("A &amp; B &lt; C").as_deref(), Some("A & B < C"));
    for entity in ["&#128;", "&#x+41;", "&#0;", "&#x3c;", "&copy;"] {
        assert_eq!(plain_text(entity), None);
    }
    assert_eq!(plain_text("&copy &amp;"), None);
    assert_eq!(plain_text("&amp;copy;").as_deref(), Some("&copy;"));
    let (_dir, path) = sample(web());
    let source = fs::read_to_string(&path)
        .unwrap()
        .replace(">First</h1>", "><em>First</em></h1>");
    let doc = Document::parse(source);
    mutation::check(&doc).unwrap();
    assert!(items(&doc).unwrap().is_empty());
}

#[test]
fn selecting_another_block_updates_only_that_id() {
    let (_dir, path) = sample(web());
    let first = Session::open(&path).unwrap().current().id.clone();
    apply(
        &path,
        Change::Batch(vec![Op::Insert {
            before: None,
            after: Some(first.clone()),
            tag: "p".into(),
            text: "Original".into(),
        }]),
    );
    let mut session = Session::open(&path).unwrap();
    session.select(1).unwrap();
    let second = session.current().id.clone();
    session.draft = "Revised".into();
    session.save().unwrap();
    assert_eq!(session.current().id, second);
    let reopened = Session::open(&path).unwrap();
    assert_eq!(reopened.items.len(), 2);
    assert_eq!(reopened.items[0].id, first);
    assert_eq!(reopened.items[0].text, "First");
    assert_eq!(reopened.items[1].id, second);
    assert_eq!(reopened.items[1].text, "Revised");
}

#[test]
fn adjacent_text_tokens_keep_comparisons_editable() {
    let (_dir, path) = sample(web());
    let input = fs::read_to_string(&path).unwrap();
    for text in ["Temperature < 10 degrees", "Temperature &lt; 10 degrees"] {
        fs::write(
            &path,
            input.replace(">First</h1>", &format!(">{text}</h1>")),
        )
        .unwrap();
        let mut session = Session::open(&path).unwrap();
        assert_eq!(session.draft, "Temperature < 10 degrees");
        session.draft.push_str(" Celsius");
        session.save().unwrap();
        assert_eq!(
            Session::open(&path).unwrap().draft,
            "Temperature < 10 degrees Celsius"
        );
    }
}
