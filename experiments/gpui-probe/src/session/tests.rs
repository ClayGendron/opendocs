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
