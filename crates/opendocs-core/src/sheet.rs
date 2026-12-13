//! Workbook data lives in canonical JSON islands. HTML tables are bounded projections.
use crate::{
    Document, doc::ZoneKind, manifest::canonical_json, mutation::escape, office, output::CliError,
    scan::Token,
};
use ironcalc_base::Model;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
type Result<T> = std::result::Result<T, CliError>;
type Map = BTreeMap<String, String>;
fn invalid(msg: impl Into<String>) -> CliError {
    CliError::new("WORKBOOK", msg.into())
}
pub const JS: &str = include_str!("../../../runtime/sheet.js");
#[derive(Default, Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Tab {
    pub id: String,
    pub name: String,
    pub cells: Map,
    pub names: Map,
    pub results: Map,
    /// The unformatted numbers distinguish text from numbers and retain precision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub numbers: Option<Map>,
}
#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum Edit {
    Add {
        name: String,
    },
    Rename {
        tab: String,
        name: String,
    },
    Drop {
        tab: String,
    },
    Set {
        range: String,
        values: Vec<Vec<String>>,
    },
    Define {
        name: String,
        range: String,
    },
    Undefine {
        name: String,
    },
}

#[derive(Clone, Copy)]
struct Coord {
    row: usize,
    col: usize,
}
fn column(mut n: usize) -> String {
    let mut name = String::new();
    while n > 0 {
        n -= 1;
        name.insert(0, (b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    name
}
fn address(row: usize, col: usize) -> String {
    format!("{}{row}", column(col))
}
fn coord(s: &str) -> Result<Coord> {
    let err = || invalid(format!("expected cell A1 through IV10000, found {s:?}"));
    let i = s.find(|c: char| c.is_ascii_digit()).ok_or_else(err)?;
    let (c, r) = s.split_at(i);
    if c.len() > 2 || !c.bytes().all(|b| b.is_ascii_uppercase()) || r.starts_with('0') {
        return Err(err());
    }
    let col = c.bytes().fold(0, |n, b| n * 26 + usize::from(b - b'A' + 1));
    let row = r.parse().map_err(|_| err())?;
    if !(1..=10000).contains(&row) || !(1..=256).contains(&col) {
        return Err(err());
    }
    Ok(Coord { row, col })
}
fn bounds(range: &str) -> Result<(Coord, Coord)> {
    let (start, end) = range.split_once(':').unwrap_or((range, range));
    let (a, b) = (coord(start)?, coord(end)?);
    if a.row > b.row || a.col > b.col {
        return Err(invalid("range endpoints are reversed"));
    }
    Ok((a, b))
}
fn index(tabs: &[Tab], name: &str) -> Result<usize> {
    tabs.iter()
        .position(|t| t.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| invalid(format!("no tab named {name}")))
}
fn resolve(tabs: &[Tab], range: &str) -> Result<(usize, Coord, Coord)> {
    for (i, t) in tabs.iter().enumerate() {
        if let Some((_, r)) = t.names.iter().find(|(k, _)| k.eq_ignore_ascii_case(range)) {
            let (a, b) = bounds(r)?;
            return Ok((i, a, b));
        }
    }
    let (name, r) = range.rsplit_once('!').unwrap_or((&tabs[0].name, range));
    let (a, b) = bounds(&r.to_ascii_uppercase())?;
    Ok((index(tabs, name)?, a, b))
}
fn absolute(c: Coord) -> String {
    let col = column(c.col);
    let row = c.row;
    format!("{}{col}{}{row}", "$", "$")
}
fn identifier(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && name.len() <= 31
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b' ')
        && !name.ends_with(' ')
}
fn validate_tabs(tabs: &[Tab]) -> Result<()> {
    if tabs.is_empty() {
        return Err(invalid("a workbook needs a tab"));
    }
    let mut seen = HashSet::new();
    let mut names = HashSet::new();
    for t in tabs {
        if !crate::validate::is_valid_id(&t.id)
            || !identifier(&t.name)
            || !seen.insert(t.name.to_ascii_lowercase())
        {
            return Err(invalid(
                "use unique tab names up to 31 letters, digits, spaces or underscores, starting with a letter",
            ));
        }
        for (k, v) in &t.cells {
            coord(k)?;
            if v.is_empty() || v.contains('\0') || v.len() > 32767 {
                return Err(invalid(
                    "cell input must contain 1 to 32767 bytes without NUL",
                ));
            }
            if v.starts_with('=') && (v.len() > 4096 || !t.results.contains_key(k)) {
                return Err(invalid(
                    "missing cached formula value or formula over 4096 bytes",
                ));
            }
        }
        if t.numbers
            .iter()
            .flatten()
            .any(|(k, v)| !t.cells.contains_key(k) || !v.parse::<f64>().is_ok_and(f64::is_finite))
        {
            return Err(invalid("invalid numeric cache"));
        }
        if t.results.keys().any(|k| !t.cells.contains_key(k)) {
            return Err(invalid("orphan result"));
        }
        for (k, r) in &t.names {
            if !identifier(k)
                || k.contains(' ')
                || !names.insert(k.to_ascii_lowercase())
                || coord(&k.to_ascii_uppercase()).is_ok()
            {
                return Err(invalid("use a unique named range, not a cell address"));
            }
            bounds(r)?;
        }
    }
    Ok(())
}

impl Tab {
    pub fn value(&self, key: &str) -> &str {
        self.results
            .get(key)
            .or_else(|| self.cells.get(key))
            .map_or("", String::as_str)
    }
    pub fn size(&self) -> (usize, usize) {
        self.cells
            .keys()
            .filter_map(|key| coord(key).ok())
            .fold((1, 1), |(r, c), p| (r.max(p.row), c.max(p.col)))
    }
    pub fn csv(&self) -> String {
        let (rows, cols) = self.size();
        let mut out = String::new();
        for r in 1..=rows {
            for c in 1..=cols {
                if c > 1 {
                    out.push(',')
                }
                let val = self.value(&address(r, c));
                if val.contains([',', '"', '\r', '\n']) {
                    out.push('"');
                    out.push_str(&val.replace('"', "\"\""));
                    out.push('"')
                } else {
                    out += val
                }
            }
            out += "\r\n";
        }
        out
    }
    fn html(&self) -> Result<String> {
        let data = canonical_json(&serde_json::json!(self));
        let (rows, cols) = self.size();
        let mut out = format!(
            "<section data-odoc=\"{}\" data-odoc-tab=\"{}\">\n<script type=\"application/json\" class=\"odoc-sheet-data\">\n{data}\n</script>\n<table><caption>{} · {} of {rows} rows · {} of {cols} columns</caption>\n<thead><tr><th></th>",
            self.id,
            self.name,
            self.name,
            rows.min(200),
            cols.min(16)
        );
        for c in 1..=cols.min(16) {
            out += &format!("<th>{}</th>", column(c))
        }
        out += "</tr></thead>\n<tbody>\n";
        for r in 1..=rows.min(200) {
            out += &format!("<tr><th>{r}</th>");
            for c in 1..=cols.min(16) {
                out += &format!("<td>{}</td>", escape(self.value(&address(r, c)))?)
            }
            out += "</tr>\n";
        }
        out += "</tbody></table>\n</section>";
        Ok(out)
    }
}

fn body(tabs: &[Tab]) -> Result<String> {
    validate_tabs(tabs)?;
    Ok(tabs
        .iter()
        .map(Tab::html)
        .collect::<Result<Vec<_>>>()?
        .join("\n"))
}
pub fn parse(doc: &Document) -> Result<Vec<Tab>> {
    if !doc.book() {
        return Err(invalid("expected a workbook"));
    }
    let zone = doc
        .zone(ZoneKind::Content)
        .ok_or_else(|| invalid("missing content"))?;
    let mut tabs = Vec::new();
    for token in &doc.tokens {
        if let Token::RawText { span } = token
            && span.start >= zone.inner.start
            && span.end <= zone.inner.end
        {
            tabs.push(
                serde_json::from_str::<Tab>(span.slice(&doc.src))
                    .map_err(|e| invalid(format!("invalid sheet data: {e}")))?,
            );
        }
    }
    if zone.inner.slice(&doc.src) != format!("\n{}\n", body(&tabs)?) {
        return Err(invalid(
            "sheet data and fallback must match canonical workbook HTML",
        ));
    }
    Ok(tabs)
}

pub(crate) fn create(title: &str, id: String) -> Result<String> {
    let tab = Tab {
        id,
        name: "Sheet1".into(),
        numbers: Some(Map::new()),
        ..Tab::default()
    };
    office::shell(
        title,
        serde_json::json!({"format":"opendocs/0.1","type":"sheet","workbook":1,"styles":{}}),
        concat!(
            "#odoc-content { height:calc(100vh - 16px); }\n",
            include_str!("../../../runtime/sheet.css")
        ),
        &body(&[tab])?,
        JS,
        "Use get FILE Sheet1!A1:C3 for values and formulas. Write with set, set-range,\ntab and define. Sheet data is canonical. Never patch the fallback table.",
    )
}
fn recalc(tabs: &mut [Tab], rename: Option<(usize, String)>) -> Result<()> {
    let mut model = Model::new_empty("Workbook", "en", "UTC", "en").map_err(invalid)?;
    if tabs[0].name != "Sheet1" {
        model
            .rename_sheet("Sheet1", &tabs[0].name)
            .map_err(invalid)?
    }
    for t in &tabs[1..] {
        model.add_sheet(&t.name).map_err(invalid)?
    }
    for t in tabs.iter() {
        for (k, r) in &t.names {
            let (a, b) = bounds(r)?;
            let reference = format!("'{}'!{}:{}", t.name, absolute(a), absolute(b));
            model
                .new_defined_name(k, None, &reference)
                .map_err(invalid)?;
        }
    }
    for (i, t) in tabs.iter().enumerate() {
        for (k, v) in &t.cells {
            let c = coord(k)?;
            model
                .set_user_input(i as u32, c.row as i32, c.col as i32, v.clone())
                .map_err(invalid)?;
        }
    }
    let renamed = rename.is_some();
    if let Some((i, name)) = rename {
        model.rename_sheet(&tabs[i].name, &name).map_err(invalid)?;
        tabs[i].name = name;
    }
    model.evaluate();
    for (i, t) in tabs.iter_mut().enumerate() {
        t.results.clear();
        let numbers = t.numbers.insert(Map::new());
        for (k, v) in &mut t.cells {
            let c = coord(k)?;
            let (i, r, col) = (i as u32, c.row as i32, c.col as i32);
            if renamed
                && v.starts_with('=')
                && let Some(formula) = model.get_cell_formula(i, r, col).map_err(invalid)?
            {
                *v = formula
            }
            if let ironcalc_base::cell::CellValue::Number(n) =
                model.get_cell_value_by_index(i, r, col).map_err(invalid)?
            {
                numbers.insert(k.clone(), n.to_string());
            }
            let result = model.get_formatted_cell_value(i, r, col).map_err(invalid)?;
            if v.starts_with('=') || &result != v {
                t.results.insert(k.clone(), result);
            }
        }
    }
    Ok(())
}

pub(crate) fn apply(
    doc: &Document,
    edit: Edit,
    used: &mut HashSet<String>,
) -> Result<(String, String)> {
    let mut tabs = parse(doc)?;
    let mut rename = None;
    let i = match edit {
        Edit::Add { name } => {
            tabs.push(Tab {
                id: crate::mutation::mint(used)?,
                name,
                ..Tab::default()
            });
            tabs.len() - 1
        }
        Edit::Rename { tab, name } => {
            let i = index(&tabs, &tab)?;
            if !identifier(&name) {
                return Err(invalid("invalid tab name"));
            }
            rename = Some((i, name));
            i
        }
        Edit::Drop { tab } => {
            if tabs.len() == 1 {
                return Err(invalid("cannot remove the last tab"));
            }
            let i = index(&tabs, &tab)?;
            tabs.remove(i);
            i.min(tabs.len() - 1)
        }
        Edit::Set { range, values } => {
            let (i, a, b) = resolve(&tabs, &range)?;
            if values.len() != b.row - a.row + 1
                || values.iter().any(|row| row.len() != b.col - a.col + 1)
            {
                return Err(invalid("matrix dimensions must match the entire range"));
            }
            for (dr, row) in values.into_iter().enumerate() {
                for (dc, v) in row.into_iter().enumerate() {
                    let key = address(a.row + dr, a.col + dc);
                    tabs[i].results.remove(&key);
                    if let Some(nums) = &mut tabs[i].numbers {
                        nums.remove(&key);
                    }
                    if v.is_empty() {
                        tabs[i].cells.remove(&key);
                    } else {
                        if v.starts_with('=') {
                            tabs[i].results.insert(key.clone(), String::new());
                        }
                        tabs[i].cells.insert(key, v);
                    }
                }
            }
            i
        }
        Edit::Define { name, range } => {
            let (i, a, b) = resolve(&tabs, &range)?;
            let range = format!("{}:{}", address(a.row, a.col), address(b.row, b.col));
            tabs[i].names.insert(name, range);
            i
        }
        Edit::Undefine { name } => tabs
            .iter_mut()
            .position(|t| {
                let old = t.names.len();
                t.names.retain(|key, _| !name.eq_ignore_ascii_case(key));
                t.names.len() != old
            })
            .ok_or_else(|| invalid("unknown name"))?,
    };
    validate_tabs(&tabs)?;
    recalc(&mut tabs, rename)?;
    let html = format!("\n{}\n", body(&tabs)?);
    let src = lol_html::rewrite_str(
        &doc.src,
        lol_html::RewriteStrSettings {
            element_content_handlers: vec![lol_html::element!("main#odoc-content", |el| {
                el.set_inner_content(&html, lol_html::html_content::ContentType::Html);
                Ok(())
            })],
            ..Default::default()
        },
    )
    .map_err(|e| invalid(e.to_string()))?;
    let zone = doc
        .zone(ZoneKind::Content)
        .ok_or_else(|| invalid("missing content"))?;
    let mut expected = doc.src.clone();
    expected.replace_range(zone.inner.start..zone.inner.end, &html);
    if src != expected {
        return Err(invalid("unexpected rewrite outside the workbook"));
    }
    Ok((src, tabs[i].id.clone()))
}
#[derive(Serialize)]
pub struct Range {
    pub tab: String,
    pub id: String,
    pub names: Map,
    pub values: Vec<Vec<String>>,
    pub inputs: Vec<Vec<String>>,
}
/// Plain reads need only a single, terminated TSV buffer, even for sparse ranges.
pub fn tsv(tabs: &[Tab], range: &str) -> Result<String> {
    if tabs.is_empty() {
        return Err(invalid("missing sheet"));
    }
    let (i, a, b) = resolve(tabs, range)?;
    let mut out = String::new();
    for r in a.row..=b.row {
        for c in a.col..=b.col {
            if c != a.col {
                out.push('\t')
            }
            let value = tabs[i].value(&address(r, c));
            if value.contains(['\t', '\r', '\n', '"']) {
                out.push('"');
                out += &value.replace('"', "\"\"");
                out.push('"');
            } else {
                out += value
            }
        }
        out.push('\n')
    }
    Ok(out)
}
pub fn get(tabs: &[Tab], range: &str) -> Result<Range> {
    if tabs.is_empty() {
        return Err(invalid("missing sheet"));
    }
    let (i, a, b) = resolve(tabs, range)?;
    let t = &tabs[i];
    let mut data = Range {
        tab: t.name.clone(),
        id: t.id.clone(),
        names: t.names.clone(),
        values: vec![],
        inputs: vec![],
    };
    for r in a.row..=b.row {
        let mut values = vec![];
        let mut inputs = vec![];
        for c in a.col..=b.col {
            let key = address(r, c);
            values.push(t.value(&key).to_string());
            inputs.push(t.cells.get(&key).cloned().unwrap_or_default());
        }
        data.values.push(values);
        data.inputs.push(inputs);
    }
    Ok(data)
}
pub fn export(tabs: &[Tab], name: &str) -> Result<String> {
    Ok(tabs[index(tabs, name)?].csv())
}
