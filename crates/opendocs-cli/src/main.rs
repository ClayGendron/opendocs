//! The `opendocs` binary: a thin clap front end over `opendocs-core`.
//!
//! Every verb resolves to a `Response` and leaves through
//! `opendocs_core::output::emit`, which owns the exit ladder, the stream
//! split, and the single-JSON-envelope guarantee (D-0003).

mod verbs;

use clap::{Parser, Subcommand, ValueEnum};
use opendocs_core::output::{self, CliError, Exit, Mode, Response, Style};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "opendocs",
    version,
    about = "Create, edit, and validate opendocs single-file HTML documents",
    disable_help_subcommand = true
)]
struct Cli {
    #[command(subcommand)]
    command: Command,

    /// Emit exactly one JSON envelope on stdout
    #[arg(long, global = true)]
    json: bool,

    /// Line-oriented stable output; identical to what a pipe receives
    #[arg(long, global = true, conflicts_with = "json")]
    plain: bool,

    /// When to colorize terminal output
    #[arg(long, global = true, value_enum, default_value_t = Color::Auto)]
    color: Color,

    /// Suppress warnings on stderr
    #[arg(short, long, global = true)]
    quiet: bool,
    /// Treat warnings as errors. Mutations roll back.
    #[arg(long, global = true)]
    fail_on_warning: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Color {
    Auto,
    Always,
    Never,
}

impl From<Color> for output::ColorChoice {
    fn from(c: Color) -> Self {
        match c {
            Color::Auto => Self::Auto,
            Color::Always => Self::Always,
            Color::Never => Self::Never,
        }
    }
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
enum ReadAs {
    Markdown,
    Html,
    Json,
}

#[derive(Subcommand)]
enum Command {
    #[command(flatten)]
    Write(verbs::write::Write),
    /// Print the block tree with stable ids, depth, and block kind
    Outline {
        /// Document to read; `-` reads stdin
        #[arg(value_name = "FILE")]
        file: String,
    },
    /// Print the document's content
    Read {
        /// Document to read; `-` reads stdin
        #[arg(value_name = "FILE")]
        file: String,

        /// Projection to emit
        #[arg(long = "as", value_enum, default_value_t = ReadAs::Markdown)]
        format: ReadAs,
    },
    /// Check the document against the ODOC-R rules in spec/format-v0.1.md
    Validate {
        /// Document to check; `-` reads stdin
        #[arg(value_name = "FILE")]
        file: String,
    },
}

fn main() -> ExitCode {
    // `--json` has to survive a parse failure: D-0003 promises exactly one
    // envelope on stdout, and a usage error is still an answer.
    let wants_json = std::env::args()
        .take_while(|a| a != "--")
        .any(|a| a == "--json");

    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => return ExitCode::from(usage_exit(e, wants_json).code()),
    };

    let (mode, style) = output::resolve(cli.json, cli.plain, cli.color.into());

    let exit = match cli.command {
        Command::Write(command) => {
            let filter = command.filter();
            let result = command.run(cli.fail_on_warning);
            if filter {
                return ExitCode::from(
                    output::emit_filter(result, mode, cli.quiet, |r| &r.0.document).code(),
                );
            }
            emit(result, mode, &style, cli.quiet)
        }
        Command::Outline { file } => emit(verbs::outline::run(&file), mode, &style, cli.quiet),
        Command::Read { file, format } => match format {
            ReadAs::Markdown => emit(
                verbs::read::run(&file, verbs::read::Projection::Markdown),
                mode,
                &style,
                cli.quiet,
            ),
            ReadAs::Html => emit(
                verbs::read::run(&file, verbs::read::Projection::Html),
                mode,
                &style,
                cli.quiet,
            ),
            ReadAs::Json => emit(
                verbs::read::run(&file, verbs::read::Projection::Json),
                mode,
                &style,
                cli.quiet,
            ),
        },
        Command::Validate { file } => {
            let mut r = verbs::validate::run(&file);
            if cli.fail_on_warning && !r.warnings.is_empty() && r.exit == Exit::Ok {
                r.exit = Exit::Error;
                r.error = Some(CliError::new("WARNINGS", "validation has warnings").payload);
            }
            emit(r, mode, &style, cli.quiet)
        }
    };

    ExitCode::from(exit.code())
}

fn emit<T>(response: Response<T>, mode: Mode, style: &Style, quiet: bool) -> Exit
where
    T: serde::Serialize + output::Render,
{
    output::emit(response, mode, style, quiet)
}

/// clap's own errors, mapped onto the exit ladder: help and version are a
/// successful answer (0); anything else is a usage error (2).
fn usage_exit(e: clap::Error, wants_json: bool) -> Exit {
    use clap::error::ErrorKind;
    if matches!(
        e.kind(),
        ErrorKind::DisplayHelp
            | ErrorKind::DisplayVersion
            | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
    ) {
        let _ = e.print();
        return Exit::Ok;
    }

    // The human-readable diagnostic always goes to stderr.
    eprint!("{}", e.render().ansi());

    if wants_json {
        let err = CliError::usage("USAGE", strip_ansi(&e.render().to_string()));
        let response: Response<()> = Response {
            data: None,
            warnings: Vec::new(),
            error: Some(err.payload),
            exit: Exit::Usage,
        };
        return output::emit(response, Mode::Json, &Style { color: false }, true);
    }
    Exit::Usage
}

fn strip_ansi(s: &str) -> String {
    // clap renders styled text; the envelope carries plain strings only.
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out.trim_end().to_string()
}
