//! `validate` — the ODOC-R rules from `spec/format-v0.1.md` §8.
//!
//! Violations exit 1 but still return every finding: an agent that ran
//! `validate` needs the rule ids, not just a failure.

use opendocs_core::output::{CliError, Mode, Render, Response, Style, Warning};
use opendocs_core::validate as rules;
use serde::Serialize;

#[derive(Serialize)]
pub struct Report {
    pub file: String,
    pub valid: bool,
    pub findings: Vec<Item>,
}

#[derive(Serialize)]
pub struct Item {
    pub code: String,
    pub severity: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
}

pub fn run(file: &str) -> Response<Report> {
    let (doc, label) = match super::load(file) {
        Ok(v) => v,
        Err(e) => return Response::from(Err(e)),
    };

    let findings = rules::validate(&doc);
    let errors = findings
        .iter()
        .filter(|f| f.severity == rules::Severity::Error)
        .count();

    let warnings: Vec<Warning> = findings
        .iter()
        .filter(|f| f.severity == rules::Severity::Warning)
        .map(|f| Warning::new(f.code, f.message.clone()))
        .collect();

    let report = Report {
        file: label.clone(),
        valid: errors == 0,
        findings: findings
            .iter()
            .map(|f| Item {
                code: f.code.to_string(),
                severity: f.severity.as_str().to_string(),
                line: f.line,
                column: f.col,
                message: f.message.clone(),
            })
            .collect(),
    };

    if errors == 0 {
        return Response::warn(report, warnings);
    }

    // Deliberately no `suggestion` here. Pointing at `opendocs repair`
    // would be the obvious affordance, but that verb lands with the
    // mutation spec — an agent following the suggestion would get a usage
    // error for its trouble. Whether these rules are mechanically
    // repairable is already public in the §8 table; restore the suggestion
    // when the verb exists.
    let err = CliError::new(
        "INVALID_DOCUMENT",
        format!(
            "{label}: {errors} rule violation{}",
            if errors == 1 { "" } else { "s" }
        ),
    );

    let mut response = Response::failed(report, err);
    response.warnings = warnings;
    response
}

impl Render for Report {
    fn render(&self, mode: Mode, style: &Style) -> String {
        let mut out = String::new();

        for f in &self.findings {
            match mode {
                // Stable, tab-separated: severity, rule, line, column, message.
                Mode::Plain => out.push_str(&format!(
                    "{}\t{}\t{}\t{}\t{}\n",
                    f.severity, f.code, f.line, f.column, f.message
                )),
                _ => {
                    let tag = if f.severity == "error" {
                        style.red(&f.code)
                    } else {
                        style.yellow(&f.code)
                    };
                    out.push_str(&format!(
                        "{}  {tag}  {}\n",
                        style.dim(&format!("{}:{}:{}", self.file, f.line, f.column)),
                        f.message
                    ));
                }
            }
        }

        if mode != Mode::Plain {
            let errors = self
                .findings
                .iter()
                .filter(|f| f.severity == "error")
                .count();
            if errors == 0 {
                out.push_str(&format!(
                    "{} {} conforms to opendocs/0.1\n",
                    style.green("ok"),
                    style.bold(&self.file)
                ));
            }
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(code: &str, severity: &str) -> Item {
        Item {
            code: code.into(),
            severity: severity.into(),
            line: 64,
            column: 1,
            message: "something is wrong".into(),
        }
    }

    fn report(valid: bool, findings: Vec<Item>) -> Report {
        Report {
            file: "f.html".into(),
            valid,
            findings,
        }
    }

    /// Rich mode is TTY-only, so these are its only coverage.
    #[test]
    fn rich_confirms_a_clean_document() {
        let out = report(true, vec![]).render(Mode::Rich, &Style { color: false });
        assert_eq!(out, "ok f.html conforms to opendocs/0.1\n");
    }

    #[test]
    fn rich_cites_file_line_column_and_rule() {
        let out = report(false, vec![item("ODOC-R008", "error")])
            .render(Mode::Rich, &Style { color: false });
        assert_eq!(out, "f.html:64:1  ODOC-R008  something is wrong\n");
    }

    #[test]
    fn rich_still_confirms_when_only_warnings_are_present() {
        // Warnings are §11 budget tripwires, not conformance failures, so
        // the document is still `ok` (and the exit code is still 0).
        let out = report(true, vec![item("BUDGET", "warning")])
            .render(Mode::Rich, &Style { color: false });
        assert!(out.contains("BUDGET"));
        assert!(out.ends_with("conforms to opendocs/0.1\n"), "got: {out:?}");
    }

    #[test]
    fn plain_is_tab_separated_with_no_summary_line() {
        let out = report(true, vec![]).render(Mode::Plain, &Style { color: false });
        assert_eq!(out, "", "a clean document is silent in plain mode");

        let out = report(false, vec![item("ODOC-R015", "error")])
            .render(Mode::Plain, &Style { color: false });
        assert_eq!(out, "error\tODOC-R015\t64\t1\tsomething is wrong\n");
    }

    #[test]
    fn color_is_applied_only_when_asked() {
        let plain = report(false, vec![item("ODOC-R015", "error")])
            .render(Mode::Rich, &Style { color: false });
        let colored = report(false, vec![item("ODOC-R015", "error")])
            .render(Mode::Rich, &Style { color: true });
        assert!(!plain.contains('\x1b'));
        assert!(colored.contains('\x1b'));
    }
}
