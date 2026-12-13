//! The cross-cutting output contract from D-0003, implemented once so no
//! verb can get it wrong.
//!
//! Everything a verb produces goes through [`emit`]. That chokepoint — not
//! per-verb discipline — is what makes the guarantees structural:
//!
//! - exit ladder 0 (including warnings) / 1 error / 2 usage / 3 busy
//! - data on stdout, diagnostics on stderr, always
//! - `--json` writes exactly one envelope to stdout, error envelopes included
//! - piped output is byte-identical to `--plain`
//! - `BrokenPipe` is success (SIGPIPE-as-success)

use serde::Serialize;
use std::io::{self, IsTerminal, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Ok = 0,
    Error = 1,
    Usage = 2,
    Busy = 3,
}

impl Exit {
    pub fn code(self) -> u8 {
        self as u8
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Warning {
    pub code: String,
    pub message: String,
}

impl Warning {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

/// D-0003's error shape: a stable `code`, a human `message`, and the
/// affordances that let an agent recover without guessing.
#[derive(Debug, Clone, Serialize)]
pub struct ErrorPayload {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
    #[serde(rename = "validValues", skip_serializing_if = "Option::is_none")]
    pub valid_values: Option<Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct CliError {
    pub payload: ErrorPayload,
    pub exit: Exit,
}

impl CliError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            payload: ErrorPayload {
                code: code.into(),
                message: message.into(),
                suggestion: None,
                valid_values: None,
            },
            exit: Exit::Error,
        }
    }

    pub fn usage(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            exit: Exit::Usage,
            ..Self::new(code, message)
        }
    }

    pub fn busy(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            exit: Exit::Busy,
            ..Self::new(code, message)
        }
    }

    pub fn suggest(mut self, s: impl Into<String>) -> Self {
        self.payload.suggestion = Some(s.into());
        self
    }

    pub fn valid_values<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.payload.valid_values = Some(values.into_iter().map(Into::into).collect());
        self
    }
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.payload.message)
    }
}

impl std::error::Error for CliError {}

/// What a verb returns on success: data plus any warnings. Warnings never
/// change the exit code (D-0003: 0 *including* warnings).
#[derive(Debug, Clone)]
pub struct Outcome<T> {
    pub data: T,
    pub warnings: Vec<Warning>,
}

impl<T> Outcome<T> {
    pub fn new(data: T) -> Self {
        Self {
            data,
            warnings: Vec::new(),
        }
    }
}

#[derive(Serialize)]
struct Envelope<'a, T> {
    success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<&'a T>,
    warnings: &'a [Warning],
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<&'a ErrorPayload>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// One JSON envelope on stdout.
    Json,
    /// Line-oriented stable fields. What pipes get, byte for byte.
    Plain,
    /// Human-facing rendering for a terminal.
    Rich,
}

#[derive(Debug, Clone, Copy)]
pub struct Style {
    pub color: bool,
}

impl Style {
    pub fn paint(&self, code: &str, s: &str) -> String {
        if self.color {
            format!("\x1b[{code}m{s}\x1b[0m")
        } else {
            s.to_string()
        }
    }

    pub fn dim(&self, s: &str) -> String {
        self.paint("2", s)
    }

    pub fn bold(&self, s: &str) -> String {
        self.paint("1", s)
    }

    pub fn red(&self, s: &str) -> String {
        self.paint("31", s)
    }

    pub fn yellow(&self, s: &str) -> String {
        self.paint("33", s)
    }

    pub fn green(&self, s: &str) -> String {
        self.paint("32", s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorChoice {
    Auto,
    Always,
    Never,
}

/// Resolve mode and style from the flags and the environment. The TTY is
/// probed exactly once, here.
pub fn resolve(json: bool, plain: bool, color: ColorChoice) -> (Mode, Style) {
    resolve_tty(json, plain, color, io::stdout().is_terminal())
}
pub fn resolve_tty(json: bool, plain: bool, color: ColorChoice, tty: bool) -> (Mode, Style) {
    let mode = if json {
        Mode::Json
    } else if plain || !tty {
        // Piping must produce exactly what `--plain` produces.
        Mode::Plain
    } else {
        Mode::Rich
    };
    let color = match color {
        ColorChoice::Always => true,
        ColorChoice::Never => false,
        ColorChoice::Auto => tty && mode == Mode::Rich && std::env::var_os("NO_COLOR").is_none(),
    };
    (mode, Style { color })
}

/// How a verb's data renders in the two text modes. JSON rendering comes
/// from `Serialize`.
pub trait Render {
    fn render(&self, mode: Mode, style: &Style) -> String;
    /// Let preformatted responses hand their buffer directly to stdout.
    fn into_rendered(self, mode: Mode, style: &Style) -> String
    where
        Self: Sized,
    {
        self.render(mode, style)
    }
}

/// For responses that carry no data — a usage error, say. Nothing renders,
/// which keeps stdout clean while the envelope still reaches JSON callers.
impl Render for () {
    fn render(&self, _mode: Mode, _style: &Style) -> String {
        String::new()
    }
}

/// What [`emit`] writes. Data and error are not exclusive: `validate` on a
/// non-conforming document exits 1 *and* must still hand back its findings,
/// which is the whole reason an agent ran it.
pub struct Response<T> {
    pub data: Option<T>,
    pub warnings: Vec<Warning>,
    pub error: Option<ErrorPayload>,
    pub exit: Exit,
}

impl<T> Response<T> {
    pub fn ok(data: T) -> Self {
        Self {
            data: Some(data),
            warnings: Vec::new(),
            error: None,
            exit: Exit::Ok,
        }
    }

    pub fn warn(data: T, warnings: Vec<Warning>) -> Self {
        Self {
            warnings,
            ..Self::ok(data)
        }
    }

    /// Data plus a failing exit — the `validate` shape.
    pub fn failed(data: T, error: CliError) -> Self {
        Self {
            data: Some(data),
            warnings: Vec::new(),
            error: Some(error.payload),
            exit: error.exit,
        }
    }
}

impl<T> From<Result<Outcome<T>, CliError>> for Response<T> {
    fn from(result: Result<Outcome<T>, CliError>) -> Self {
        match result {
            Ok(o) => Self::warn(o.data, o.warnings),
            Err(e) => Self {
                data: None,
                warnings: Vec::new(),
                error: Some(e.payload),
                exit: e.exit,
            },
        }
    }
}

impl<T: Serialize> Response<T> {
    pub fn json(&self) -> String {
        serde_json::to_string(&Envelope {
            success: self.exit == Exit::Ok,
            data: self.data.as_ref(),
            warnings: &self.warnings,
            error: self.error.as_ref(),
        })
        .expect("envelope serializes")
    }
}

/// D-0003 filter mode reserves stdout for the document, even under --json.
pub fn emit_filter<T: Serialize>(
    r: Response<T>,
    mode: Mode,
    quiet: bool,
    document: impl FnOnce(&T) -> &str,
) -> Exit {
    let mut err = io::stderr().lock();
    if let Some(data) = &r.data {
        let mut out = io::stdout().lock();
        if let Err(e) = out
            .write_all(document(data).as_bytes())
            .and_then(|_| out.flush())
        {
            if e.kind() == io::ErrorKind::BrokenPipe {
                return Exit::Ok;
            }
            let failed: Response<()> =
                Response::from(Err(CliError::new("STDOUT_WRITE", e.to_string())));
            let _ = writeln!(err, "{}", failed.json());
            return Exit::Error;
        }
    }
    if mode == Mode::Json {
        let _ = writeln!(err, "{}", r.json());
    } else {
        if !quiet {
            for w in r.warnings {
                let _ = writeln!(err, "warning: {} [{}]", w.message, w.code);
            }
        }
        if let Some(e) = r.error {
            let _ = writeln!(err, "error: {} [{}]", e.message, e.code);
        }
    }
    r.exit
}

/// Non-filter data and diagnostics.
pub fn emit<T>(response: Response<T>, mode: Mode, style: &Style, quiet: bool) -> Exit
where
    T: Serialize + Render,
{
    let stdout = io::stdout();
    let mut out = stdout.lock();

    let write_result = match mode {
        Mode::Json => {
            writeln!(out, "{}", response.json())
        }
        _ => match response.data {
            Some(data) => {
                let body = data.into_rendered(mode, style);
                if body.is_empty() {
                    Ok(())
                } else if body.ends_with(['\n', '\0']) {
                    write!(out, "{body}")
                } else {
                    writeln!(out, "{body}")
                }
            }
            None => Ok(()),
        },
    };

    if let Err(e) = write_result
        && e.kind() == io::ErrorKind::BrokenPipe
    {
        // Downstream stopped reading (`| head -1`). That is success.
        return Exit::Ok;
    }

    if out
        .flush()
        .is_err_and(|e| e.kind() == io::ErrorKind::BrokenPipe)
    {
        return Exit::Ok;
    }

    // Diagnostics never touch stdout, in any mode. Under --json the single
    // envelope already carries them, so stderr stays silent.
    if mode != Mode::Json {
        let mut err = io::stderr().lock();
        if !quiet {
            for w in &response.warnings {
                let _ = writeln!(
                    err,
                    "{}: {} [{}]",
                    style.yellow("warning"),
                    w.message,
                    w.code
                );
            }
        }
        if let Some(e) = &response.error {
            let _ = writeln!(err, "{}: {}", style.red("error"), e.message);
            if let Some(s) = &e.suggestion {
                let _ = writeln!(err, "  {} {s}", style.dim("try:"));
            }
            if let Some(v) = &e.valid_values {
                let _ = writeln!(err, "  {} {}", style.dim("valid:"), v.join(", "));
            }
        }
    }

    response.exit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_match_the_ladder() {
        assert_eq!(Exit::Ok.code(), 0);
        assert_eq!(Exit::Error.code(), 1);
        assert_eq!(Exit::Usage.code(), 2);
        assert_eq!(Exit::Busy.code(), 3);
    }

    #[test]
    fn error_envelope_carries_code_suggestion_and_valid_values() {
        let e = CliError::new("BAD_FORMAT", "unknown format")
            .suggest("use --as markdown")
            .valid_values(["markdown", "html", "json"]);
        let env: Envelope<'_, ()> = Envelope {
            success: false,
            data: None,
            warnings: &[],
            error: Some(&e.payload),
        };
        let json = serde_json::to_string(&env).expect("serializes");
        assert!(json.contains(r#""success":false"#));
        assert!(json.contains(r#""code":"BAD_FORMAT""#));
        assert!(json.contains(r#""suggestion":"use --as markdown""#));
        assert!(json.contains(r#""validValues":["markdown","html","json"]"#));
        assert!(!json.contains(r#""data""#));
    }

    #[test]
    fn absent_optional_error_fields_are_omitted() {
        let e = CliError::new("X", "y");
        let json = serde_json::to_string(&e.payload).expect("serializes");
        assert_eq!(json, r#"{"code":"X","message":"y"}"#);
    }

    #[test]
    fn explicit_color_choices_ignore_the_tty() {
        let (_, style) = resolve(false, true, ColorChoice::Always);
        assert!(style.color);
        let (_, style) = resolve(false, true, ColorChoice::Never);
        assert!(!style.color);
    }

    #[test]
    fn json_flag_wins_over_plain() {
        let (mode, _) = resolve(true, true, ColorChoice::Auto);
        assert_eq!(mode, Mode::Json);
    }
}
