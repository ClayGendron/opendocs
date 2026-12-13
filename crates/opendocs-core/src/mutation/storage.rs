//! A persistent lock file survives rename. Deleting it on unlock would
//! allow another writer to lock a new inode while a waiter owns the old one.
use super::{Change, Receipt, Result, transform};
use crate::output::{CliError, Outcome};
use fs2::FileExt;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tempfile::NamedTempFile;

#[derive(Default)]
pub struct Options<'a> {
    pub timeout: Duration,
    pub dry_run: bool,
    pub fail_on_warning: bool,
    /// The editor supplies its open snapshot to detect intervening edits.
    pub expected: Option<&'a str>,
}
fn write_error(e: io::Error) -> CliError {
    CliError::new("FILE_WRITE", e.to_string())
}
fn path(name: &str) -> Result<PathBuf> {
    let p = Path::new(name);
    let file = p
        .file_name()
        .ok_or_else(|| CliError::usage("PATH", "expected a document filename"))?;
    if !name.ends_with(file.to_string_lossy().as_ref())
        || file
            .to_string_lossy()
            .trim_end_matches([' ', '.'])
            .to_ascii_lowercase()
            .ends_with(".odoc-lock")
    {
        return Err(CliError::new(
            "UNSAFE_PATH",
            "expected a regular document path",
        ));
    }
    let dir = p
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    Ok(dir.canonicalize().map_err(write_error)?.join(file))
}
fn check_regular(p: &Path) -> Result<()> {
    match p.symlink_metadata() {
        Ok(meta) if meta.is_file() => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(write_error(e)),
        _ => Err(CliError::new("UNSAFE_PATH", "expected a regular file")),
    }
}
fn lock(p: &Path, start: Instant, timeout: Duration) -> Result<File> {
    let side = p.with_file_name(format!(
        ".{}.odoc-lock",
        p.file_name().unwrap().to_string_lossy()
    ));
    if side.is_symlink() {
        return Err(CliError::new("UNSAFE_PATH", "lock path is a symlink"));
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(side)
        .map_err(write_error)?;
    loop {
        match FileExt::try_lock_exclusive(&file) {
            Ok(()) => return Ok(file),
            Err(e) if e.raw_os_error() == fs2::lock_contended_error().raw_os_error() => {
                let left = timeout.saturating_sub(start.elapsed());
                if left.is_zero() {
                    return Err(
                        CliError::busy("file_locked", format!("{} is busy", p.display()))
                            .suggest("retry with --timeout 2000"),
                    );
                }
                std::thread::sleep(left.min(Duration::from_millis(10)));
            }
            Err(e) => return Err(write_error(e)),
        }
    }
}

/// None selects the caller's stream. For create, no input is read.
/// File contents are read after acquiring both locks in canonical order.
pub fn save(
    file: &str,
    out: Option<&str>,
    stdin: Option<String>,
    change: Change,
    opts: Options<'_>,
) -> Result<Outcome<Receipt>> {
    let create = matches!(
        change,
        Change::Create { .. } | Change::Deck { .. } | Change::Workbook { .. }
    );
    let dest = out.unwrap_or(file);
    let output = (dest != "-").then(|| path(dest)).transpose()?;
    let input = (!create && file != "-").then(|| path(file)).transpose()?;
    let mut paths: Vec<_> = input.iter().chain(&output).collect();
    paths.sort();
    paths.dedup();
    let start = Instant::now();
    let _locks: Vec<_> = paths
        .iter()
        .map(|p| lock(p, start, opts.timeout))
        .collect::<Result<_>>()?;
    for p in paths {
        check_regular(p)?;
    }
    if create && output.as_ref().is_some_and(|p| p.exists()) {
        return Err(CliError::new(
            "FILE_EXISTS",
            "create will not replace an existing file",
        ));
    }
    let src = match input {
        Some(p) => fs::read_to_string(p).map_err(|e| {
            CliError::new("FILE_READ", e.to_string())
                .suggest("check the file exists and uses UTF-8 (ODOC-R001)")
        })?,
        None => stdin.unwrap_or_default(),
    };
    if opts.expected.is_some_and(|s| s != src) {
        return Err(CliError::new(
            "STALE_DOCUMENT",
            "file changed on disk, reopen before saving",
        ));
    }
    let (data, warnings) = transform(src, change)?;
    if opts.fail_on_warning && !warnings.is_empty() {
        return Err(CliError::new(
            warnings[0].code.clone(),
            warnings[0].message.clone(),
        ));
    }
    if let Some(p) = output.filter(|_| !opts.dry_run) {
        check_regular(&p)?;
        let mut tmp = NamedTempFile::new_in(p.parent().unwrap()).map_err(write_error)?;
        tmp.write_all(data.document.as_bytes())
            .map_err(write_error)?;
        if let Ok(meta) = p.metadata() {
            if meta.permissions().readonly() {
                return Err(CliError::new("FILE_WRITE", "destination is read-only"));
            }
            tmp.as_file()
                .set_permissions(meta.permissions())
                .map_err(write_error)?;
        }
        tmp.as_file().sync_all().map_err(write_error)?;
        if create {
            tmp.persist_noclobber(p)
        } else {
            tmp.persist(p)
        }
        .map_err(|e| write_error(e.error))?;
    }
    Ok(Outcome { data, warnings })
}
