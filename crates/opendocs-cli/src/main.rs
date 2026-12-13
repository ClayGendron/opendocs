//! The `opendocs` binary: a thin clap front end over `opendocs-core`.
//!
//! Every verb resolves to a `Response` and leaves through
//! `opendocs_core::output::emit`, which owns the exit ladder, the stream
//! split, and the single-JSON-envelope guarantee (D-0003).

mod mcp;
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

    /// Emit one JSON envelope (stderr when filtering a document)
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
    /// Screenshot a file with an installed browser. Inspect the resulting PNG.
    Render {
        file: String,
        #[arg(long, short = 'o')]
        out: Option<String>,
        /// Capture one slide to PNG by section ID
        #[arg(long)]
        slide: Option<String>,
    },
    /// Serve the opendocs MCP tool over stdio.
    Mcp,
    #[command(flatten)]
    Write(verbs::write::Write),
    /// Read a worksheet cell, range or defined name. JSON includes formulas.
    Get { file: String, range: String },
    /// Export the calculated values from a tab as CSV.
    Export {
        file: String,
        #[arg(long)]
        tab: String,
        #[arg(short = 'o', long)]
        out: String,
    },
    /// Print the block tree with stable ids, depth, and block kind
    Outline {
        /// Document to read; `-` reads stdin
        #[arg(value_name = "FILE")]
        file: String,
    },
    /// List image metadata or extract one image by stable id
    Images {
        file: String,
        id: Option<String>,
        /// Write original bytes to a fresh path. Omit for native MCP image content.
        #[arg(long, short = 'o')]
        out: Option<String>,
    },
    /// Print the document's content
    Read {
        /// Document to read; `-` reads stdin
        #[arg(value_name = "FILE")]
        file: String,

        /// Projection to emit
        #[arg(long = "as", value_enum, default_value_t = ReadAs::Markdown)]
        format: ReadAs,
        /// Refer to image ids in Markdown. Fetch bytes with images FILE ID.
        #[arg(long)]
        image_refs: bool,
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

    use std::io::IsTerminal;
    let tty = std::io::stdout().is_terminal();
    let (mode, style) = output::resolve_tty(cli.json, cli.plain, cli.color.into(), tty);
    let quiet = cli.quiet;

    if matches!(cli.command, Command::Mcp) {
        return mcp::serve();
    }
    ExitCode::from(
        cli.dispatch(Terminal {
            mode,
            style,
            quiet,
            tty,
        })
        .code(),
    )
}

trait Sink: Sized {
    type Output;
    const MCP: bool;
    fn tty(&self) -> bool {
        false
    }
    fn send<T: serde::Serialize + output::Render>(self, response: Response<T>) -> Self::Output;
    fn images(self, r: Response<verbs::images::Images>) -> Self::Output {
        self.send(r)
    }
    fn shot(self, r: Response<verbs::render::Shot>) -> Self::Output
    where
        Self: Sized,
    {
        self.send(r)
    }
    fn write(self, r: Response<verbs::write::Written>, _filter: bool) -> Self::Output
    where
        Self: Sized,
    {
        self.send(r)
    }
}
struct Terminal {
    tty: bool,
    mode: Mode,
    style: Style,
    quiet: bool,
}
impl Sink for Terminal {
    type Output = Exit;
    const MCP: bool = false;
    fn tty(&self) -> bool {
        self.tty
    }
    fn send<T: serde::Serialize + output::Render>(self, r: Response<T>) -> Exit {
        output::emit(r, self.mode, &self.style, self.quiet)
    }
    fn write(self, r: Response<verbs::write::Written>, filter: bool) -> Exit {
        if filter {
            output::emit_filter(r, self.mode, self.quiet, |r| &r.0.document)
        } else {
            self.send(r)
        }
    }
}

impl Cli {
    fn dispatch<S: Sink>(self, sink: S) -> S::Output {
        let stream = match &self.command {
            Command::Write(w) => w.stdin() || w.filter(),
            Command::Get { file, .. }
            | Command::Export { file, .. }
            | Command::Images { file, .. }
            | Command::Render { file, .. }
            | Command::Read { file, .. }
            | Command::Outline { file }
            | Command::Validate { file } => file == "-",
            Command::Mcp => true,
        };
        if S::MCP && stream {
            return sink.send(Response::<()>::from(Err(CliError::usage(
                "MCP_TRANSPORT",
                "use file operands and do not start another server",
            ))));
        }
        match self.command {
            Command::Get { file, range } => sink.send(verbs::sheets::run(
                &file,
                &range,
                None,
                self.fail_on_warning,
                self.json || S::MCP,
            )),
            Command::Export { file, tab, out } => sink.send(verbs::sheets::run(
                &file,
                &tab,
                Some(out),
                self.fail_on_warning,
                self.json || S::MCP,
            )),
            Command::Images { file, id, out } => sink.images(verbs::images::run(
                &file,
                id,
                out,
                S::MCP,
                self.fail_on_warning,
            )),
            Command::Render { file, out, slide } => {
                let out = if S::MCP {
                    out
                } else {
                    Some(out.unwrap_or_else(|| "check.png".into()))
                };
                sink.shot(verbs::render::run(&file, out, slide, self.fail_on_warning))
            }
            Command::Mcp => unreachable!("server handled before dispatch"),
            Command::Write(w) => {
                let filter = w.filter();
                let tty = sink.tty();
                sink.write(w.run(self.fail_on_warning, tty), filter)
            }
            Command::Outline { file } => sink.send(verbs::outline::run(&file)),
            Command::Read {
                file,
                format,
                image_refs,
            } => sink.send(verbs::read::run(
                &file,
                image_refs,
                match format {
                    ReadAs::Markdown => verbs::read::Projection::Markdown,
                    ReadAs::Html => verbs::read::Projection::Html,
                    ReadAs::Json => verbs::read::Projection::Json,
                },
            )),
            Command::Validate { file } => {
                let mut r = verbs::validate::run(&file);
                if self.fail_on_warning && !r.warnings.is_empty() && r.exit == Exit::Ok {
                    r.exit = Exit::Error;
                    r.error = Some(CliError::new("WARNINGS", "validation has warnings").payload);
                }
                sink.send(r)
            }
        }
    }
}

fn is_help(e: &clap::Error) -> bool {
    use clap::error::ErrorKind::*;
    matches!(
        e.kind(),
        DisplayHelp | DisplayVersion | DisplayHelpOnMissingArgumentOrSubcommand
    )
}

/// Route JSON after a failed parse without treating an option value as
/// the input. clap stops at an unknown option even with ignore_errors.
/// Use the same option schema but keep scanning after invalid options.
fn filter_usage() -> bool {
    use clap::CommandFactory;
    let mut cli = Cli::command();
    cli.build();
    let mut schema = &cli;
    let mut args = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned());
    let (mut file, mut output) = (None, None);
    let mut positional = false;
    while let Some(arg) = args.next() {
        if !positional {
            if arg == "--" {
                positional = true;
                continue;
            }
            if let Some(long) = arg.strip_prefix("--") {
                let (key, attached) = long
                    .split_once('=')
                    .map_or((long, None), |(k, v)| (k, Some(v)));
                if let Some(opt) = schema
                    .get_arguments()
                    .find(|a| a.get_long() == Some(key) && a.get_action().takes_values())
                {
                    let value = attached.map(str::to_owned).or_else(|| args.next());
                    if opt.get_id() == "output" {
                        output = value;
                    }
                }
                continue;
            }
            if let Some(short) = arg.strip_prefix('-').filter(|s| !s.is_empty()) {
                let mut flags = short.chars();
                while let Some(flag) = flags.next() {
                    if let Some(opt) = schema
                        .get_arguments()
                        .find(|a| a.get_short() == Some(flag) && a.get_action().takes_values())
                    {
                        let rest = flags.as_str();
                        let value = if rest.is_empty() {
                            args.next()
                        } else {
                            Some(rest.strip_prefix('=').unwrap_or(rest).to_owned())
                        };
                        if opt.get_id() == "output" {
                            output = value;
                        }
                        break;
                    }
                }
                continue;
            }
        }
        if std::ptr::eq(schema, &cli) {
            let Some(command) = cli.find_subcommand(&arg) else {
                return false;
            };
            if !command.get_arguments().any(|a| a.get_id() == "output") {
                return false;
            }
            schema = command;
        } else if file.is_none() {
            file = Some(arg);
        }
    }
    output.or(file).as_deref() == Some("-")
}

/// clap's own errors, mapped onto the exit ladder: help and version are a
/// successful answer (0); anything else is a usage error (2).
fn usage_exit(e: clap::Error, wants_json: bool) -> Exit {
    if is_help(&e) {
        let _ = e.print();
        return Exit::Ok;
    }

    if !wants_json {
        eprint!("{}", e.render().ansi());
    }

    if wants_json {
        let err = CliError::usage("USAGE", strip_ansi(&e.render().to_string()));
        let response: Response<()> = Response {
            data: None,
            warnings: Vec::new(),
            error: Some(err.payload),
            exit: Exit::Usage,
        };
        if filter_usage() {
            return output::emit_filter(response, Mode::Json, true, |_| "");
        }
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
