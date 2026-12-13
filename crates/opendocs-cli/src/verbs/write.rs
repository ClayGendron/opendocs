use super::super::*;
use clap::{Args, Subcommand};
use opendocs_core::mutation::{self, Change, Op, Options};
use opendocs_core::output::Render;
use std::{
    io::{self, Read},
    time::Duration,
};

#[derive(Args)]
pub struct Destination {
    file: String,
    /// Write aside. Use - for stdout.
    #[arg(short = 'o', long)]
    output: Option<String>,
    /// Wait up to this many milliseconds for the advisory lock.
    #[arg(long)]
    timeout: Option<u64>,
    #[arg(short = 'n', long)]
    dry_run: bool,
    /// Terminate plain receipt ids with NUL.
    #[arg(short = '0', long)]
    null: bool,
}
#[derive(Args)]
pub struct Position {
    #[arg(long, conflicts_with = "after", required_unless_present = "after")]
    before: Option<String>,
    #[arg(long)]
    after: Option<String>,
}
#[derive(Clone, Copy, ValueEnum)]
pub enum Kind {
    Web,
    Doc,
    Slide,
    Sheet,
}
#[derive(Args)]
pub struct Content {
    #[arg(long, required_unless_present = "image", conflicts_with = "image")]
    text: Option<String>,
    /// Embed a local image. Supply --alt with a description.
    #[arg(long, requires = "alt")]
    image: Option<String>,
    #[arg(long, requires = "image")]
    alt: Option<String>,
}

#[derive(Subcommand)]
pub enum Write {
    /// Start a new document with a heading. Never overwrite.
    Create {
        #[command(flatten)]
        dest: Destination,
        #[arg(long="type",value_enum,default_value_t=Kind::Web)]
        kind: Kind,
        #[arg(long)]
        title: String,
        /// Slide aspect ratio (16:9 or 4:3)
        #[arg(long)]
        aspect: Option<String>,
    },
    /// Add a tab. Rename an existing tab with --rename OLD.
    Tab {
        #[command(flatten)]
        dest: Destination,
        #[arg(long)]
        name: String,
        #[arg(long)]
        rename: Option<String>,
    },
    /// Remove a worksheet by name.
    DropTab {
        #[command(flatten)]
        dest: Destination,
        tab: String,
    },
    /// Set one cell by A1 address or defined name.
    Set {
        #[command(flatten)]
        dest: Destination,
        range: String,
        #[arg(
            long,
            required_unless_present = "formula",
            conflicts_with = "formula",
            allow_negative_numbers = true
        )]
        value: Option<String>,
        #[arg(long)]
        formula: Option<String>,
    },
    /// Fill an exact rectangle from a JSON matrix or a JSON file.
    SetRange {
        #[command(flatten)]
        dest: Destination,
        range: String,
        #[arg(long, required_unless_present = "input", conflicts_with = "input")]
        values: Option<String>,
        #[arg(long)]
        input: Option<String>,
    },
    /// Define a workbook-wide name for a rectangle.
    Define {
        #[command(flatten)]
        dest: Destination,
        name: String,
        #[arg(long)]
        range: String,
    },
    /// Remove a defined name.
    Undefine {
        #[command(flatten)]
        dest: Destination,
        name: String,
    },
    /// Add a sibling and return its new stable id.
    Insert {
        #[command(flatten)]
        dest: Destination,
        #[command(flatten)]
        pos: Position,
        #[arg(long, conflicts_with = "image", default_value = "p")]
        tag: String,
        #[command(flatten)]
        content: Content,
    },
    /// Replace a leaf block's contents with literal text.
    Edit {
        #[command(flatten)]
        dest: Destination,
        id: String,
        #[command(flatten)]
        content: Content,
    },
    /// Remove this block and its descendants.
    Remove {
        #[command(flatten)]
        dest: Destination,
        id: String,
    },
    /// Move a subtree to a sibling position.
    Move {
        #[command(flatten)]
        dest: Destination,
        id: String,
        #[command(flatten)]
        pos: Position,
    },
    /// Apply a style token from the manifest.
    Restyle {
        #[command(flatten)]
        dest: Destination,
        id: String,
        #[arg(long)]
        token: String,
    },
    /// Apply a JSON array of operations atomically.
    Batch {
        #[command(flatten)]
        dest: Destination,
        #[arg(long)]
        ops: String,
    },
}
impl Write {
    pub fn dest(&self) -> &Destination {
        match self {
            Self::Create { dest, .. }
            | Self::Tab { dest, .. }
            | Self::DropTab { dest, .. }
            | Self::Set { dest, .. }
            | Self::SetRange { dest, .. }
            | Self::Define { dest, .. }
            | Self::Undefine { dest, .. }
            | Self::Insert { dest, .. }
            | Self::Edit { dest, .. }
            | Self::Move { dest, .. }
            | Self::Remove { dest, .. }
            | Self::Restyle { dest, .. }
            | Self::Batch { dest, .. } => dest,
        }
    }
    pub fn filter(&self) -> bool {
        let d = self.dest();
        d.output.as_ref().unwrap_or(&d.file) == "-"
    }
    pub fn stdin(&self) -> bool {
        self.dest().file == "-" && !matches!(self, Self::Create { .. })
    }
    fn change(self) -> Result<Change, CliError> {
        use opendocs_core::sheet::Edit;
        Ok(Change::Batch(vec![match self {
            Self::Tab { name, rename, .. } => {
                return Ok(Change::Sheet(match rename {
                    Some(tab) => Edit::Rename { tab, name },
                    None => Edit::Add { name },
                }));
            }
            Self::DropTab { tab, .. } => return Ok(Change::Sheet(Edit::Drop { tab })),
            Self::Define { name, range, .. } => {
                return Ok(Change::Sheet(Edit::Define { name, range }));
            }
            Self::Undefine { name, .. } => return Ok(Change::Sheet(Edit::Undefine { name })),
            Self::Set {
                range,
                value,
                formula,
                ..
            } => {
                let raw = if let Some(f) = formula {
                    if !f.starts_with('=') || f.len() == 1 {
                        return Err(CliError::usage("FORMULA", "begin a formula with ="));
                    }
                    f
                } else {
                    let s = value.unwrap_or_default();
                    if s.starts_with('=') {
                        format!("'{s}")
                    } else {
                        s
                    }
                };
                return Ok(Change::Sheet(Edit::Set {
                    range,
                    values: vec![vec![raw]],
                }));
            }
            Self::SetRange {
                range,
                values,
                input,
                ..
            } => {
                let data = match input {
                    Some(path) => std::fs::read_to_string(path)
                        .map_err(|e| CliError::new("FILE_READ", e.to_string()))?,
                    None => values.unwrap_or_default(),
                };
                return Ok(Change::Sheet(Edit::Set {
                    range,
                    values: super::sheets::matrix(&data)?,
                }));
            }
            Self::Create {
                kind,
                title,
                aspect,
                ..
            } => {
                if matches!(kind, Kind::Slide) {
                    return Ok(Change::Deck {
                        title,
                        ratio: aspect.unwrap_or_else(|| "16:9".into()),
                    });
                }
                if aspect.is_some() {
                    return Err(CliError::usage("ASPECT", "--aspect requires slide type"));
                }
                if matches!(kind, Kind::Sheet) {
                    return Ok(Change::Workbook { title });
                }
                return Ok(Change::Create {
                    paged: matches!(kind, Kind::Doc),
                    title,
                });
            }
            Self::Edit { id, content, .. } => match content.image {
                Some(path) => Op::ImageEdit {
                    id,
                    src: super::images::embed(&path)?,
                    alt: content.alt.unwrap_or_default(),
                },
                None => Op::Edit {
                    id,
                    text: content.text.unwrap_or_default(),
                },
            },
            Self::Move { id, pos, .. } => Op::Move {
                id,
                before: pos.before,
                after: pos.after,
            },
            Self::Insert {
                tag, content, pos, ..
            } => match content.image {
                Some(path) => Op::ImageInsert {
                    src: super::images::embed(&path)?,
                    alt: content.alt.unwrap_or_default(),
                    before: pos.before,
                    after: pos.after,
                },
                None => Op::Insert {
                    tag,
                    text: content.text.unwrap_or_default(),
                    before: pos.before,
                    after: pos.after,
                },
            },
            Self::Restyle { id, token, .. } => Op::Restyle { id, token },
            Self::Remove { id, .. } => Op::Remove { id },
            Self::Batch { ops, .. } => {
                return serde_json::from_str(&ops)
                    .map(Change::Batch)
                    .map_err(|e| CliError::usage("BATCH_JSON", e.to_string()));
            }
        }]))
    }
    pub fn run(self, strict: bool, tty: bool) -> Response<Written> {
        Response::from((|| {
            let d = self.dest();
            let null = d.null;
            let file = d.file.clone();
            let out = d.output.clone();
            let timeout = d
                .timeout
                .or_else(|| std::env::var("OPENDOCS_TIMEOUT").ok()?.parse().ok())
                .unwrap_or(0);
            let opts = Options {
                timeout: Duration::from_millis(timeout),
                dry_run: d.dry_run,
                fail_on_warning: strict,
                expected: None,
            };
            if self.filter() && tty && out.is_none() {
                return Err(CliError::usage(
                    "TTY",
                    "use -o - to print a document to a terminal",
                ));
            }
            let stdin = self.stdin();
            let change = self.change()?;
            let mut src = String::new();
            if stdin {
                io::stdin()
                    .read_to_string(&mut src)
                    .map_err(|e| CliError::new("STDIN_READ", e.to_string()))?;
            }
            let outcome = mutation::save(&file, out.as_deref(), Some(src), change, opts)?;
            Ok(output::Outcome {
                data: Written(outcome.data, null),
                warnings: outcome.warnings,
            })
        })())
    }
}

#[derive(serde::Serialize)]
#[serde(transparent)]
pub struct Written(pub mutation::Receipt, #[serde(skip)] bool);
impl Render for Written {
    fn render(&self, _: Mode, _: &Style) -> String {
        if self.1 {
            self.0.ids.join("\0") + "\0"
        } else {
            self.0.ids.join("\n")
        }
    }
}
