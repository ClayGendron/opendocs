use opendocs_core::{
    output::{CliError, Mode, Outcome, Render, Response, Style},
    sheet,
};
use serde::Serialize;
use std::io::Write;

#[derive(Serialize)]
#[serde(untagged)]
pub enum Data {
    Range(sheet::Range),
    Plain(String),
    Export { output: String, bytes: usize },
}
impl Render for Data {
    fn into_rendered(self, mode: Mode, style: &Style) -> String {
        match self {
            Self::Plain(s) => s,
            other => other.render(mode, style),
        }
    }
    fn render(&self, _: Mode, _: &Style) -> String {
        match self {
            Self::Range(d) => d
                .values
                .iter()
                .map(|r| r.join("\t"))
                .collect::<Vec<_>>()
                .join("\n"),
            Self::Plain(s) => s.clone(),
            Self::Export { output, .. } => output.clone(),
        }
    }
}
pub fn run(
    file: &str,
    target: &str,
    out: Option<String>,
    strict: bool,
    structured: bool,
) -> Response<Data> {
    Response::from((|| {
        let (doc, _) = super::load(file)?;
        let warnings = opendocs_core::mutation::check(&doc)?;
        if strict && !warnings.is_empty() {
            return Err(CliError::new("WARNINGS", "workbook has warnings"));
        }
        let tabs = sheet::parse(&doc)?;
        let data = if let Some(output) = out {
            if !output.to_ascii_lowercase().ends_with(".csv") {
                return Err(CliError::usage("CSV_PATH", "choose a fresh .csv path"));
            }
            let csv = sheet::export(&tabs, target)?;
            let mut f = std::fs::File::create_new(&output)
                .map_err(|e| CliError::new("FILE_WRITE", e.to_string()))?;
            f.write_all(csv.as_bytes())
                .and_then(|_| f.sync_all())
                .map_err(|e| CliError::new("FILE_WRITE", e.to_string()))?;
            Data::Export {
                output,
                bytes: csv.len(),
            }
        } else if !structured {
            Data::Plain(sheet::tsv(&tabs, target)?)
        } else {
            Data::Range(sheet::get(&tabs, target)?)
        };
        Ok(Outcome { data, warnings })
    })())
}

pub fn matrix(input: &str) -> Result<Vec<Vec<String>>, CliError> {
    use serde_json::Value;
    let rows: Vec<Vec<Value>> =
        serde_json::from_str(input).map_err(|e| CliError::usage("MATRIX", e.to_string()))?;
    rows.into_iter()
        .map(|row| {
            row.into_iter()
                .map(|v| match v {
                    Value::String(s) => Ok(s),
                    Value::Null => Ok(String::new()),
                    Value::Bool(_) | Value::Number(_) => Ok(v.to_string()),
                    _ => Err(CliError::usage(
                        "MATRIX",
                        "expected strings, numbers, booleans or null",
                    )),
                })
                .collect()
        })
        .collect()
}
