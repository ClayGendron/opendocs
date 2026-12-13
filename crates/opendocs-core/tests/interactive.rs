use opendocs_core::{
    Document, budget,
    mutation::{Change, check, transform},
    sheet::{self, Edit},
};
#[test]
fn sheet_roundtrip_ten_thousand_rows() {
    let title = "Readings".into();
    let (start, _) = transform(String::new(), Change::Workbook { title }).unwrap();
    let id = start.ids[0].clone();
    let mut values: Vec<Vec<String>> = (1..=10000)
        .map(|n| vec![format!("Reading {n}"), n.to_string()])
        .collect();
    values[0][0] = "=SUM(B1:B10000)".into();
    let (filled, _) = transform(
        start.document,
        Change::Sheet(Edit::Set {
            range: "Sheet1!A1:B10000".into(),
            values,
        }),
    )
    .unwrap();
    assert_eq!(filled.ids, vec![id]);
    assert_eq!(filled.document.matches("<tbody>").count(), 1);
    assert_eq!(filled.document.matches("<tr>").count(), 201);
    let doc = Document::parse(filled.document);
    assert!(check(&doc).unwrap().is_empty());
    let tabs = sheet::parse(&doc).unwrap();
    assert_eq!(tabs[0].value("A1"), "50005000");
    assert_eq!(tabs[0].value("A10000"), "Reading 10000");
    assert_eq!(tabs[0].csv().lines().count(), 10000);
}
#[test]
fn examples_are_pinned_and_meet_budgets() {
    for src in [
        include_str!("../../../spec/examples/estuary-sheets.html"),
        include_str!("../../../spec/examples/estuary-slides.html"),
    ] {
        let doc = Document::parse(src);
        let measured = budget::measure(&doc);
        println!("{:?}: {measured:?}", doc.doc_type());
        assert!(measured.overhead_ok() && measured.ratio_ok());
        assert!(opendocs_core::preview::checked(&doc).unwrap().1.is_empty());
    }
}
