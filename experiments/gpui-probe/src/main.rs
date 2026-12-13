pub mod session;
#[cfg(feature = "desktop")]
mod ui;

use crate::session::Session;
use std::io::{self, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag, path] if flag == "--inspect" => {
            let editor = Session::open(path)?;
            let first = editor.current();
            let result = writeln!(
                io::stdout().lock(),
                "{}\t{}\t{}\t{}\t{}",
                editor.kind,
                editor.items.len(),
                first.id,
                first.label,
                editor.title
            );
            match result {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
                Err(error) => Err(error.to_string()),
            }
        }
        #[cfg(feature = "desktop")]
        [path] if !path.starts_with("--") => ui::open(Session::open(path)?),
        _ => Err("Usage: opendocs-gpui [--inspect] FILE".into()),
    }
}
