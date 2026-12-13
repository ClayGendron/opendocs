# OpenDocs GPUI probe

[Evaluation and window capture](../../context/01_research/2026-12-13-gpui-results.md)

An isolated Rust experiment for testing how much of an editor can use
`opendocs-core` directly. The main desktop app and CLI have separate builds.
Cargo pins both GPUI crates at 0.3.0. Linux uses X11 with a compatible
graphics driver. The native build needs Rust, a C/C++ toolchain, pkg-config,
Fontconfig, FreeType, X11 and xkbcommon development libraries.

Run from this directory on a Linux desktop. Use a disposable copy because
Save writes to the opened file.

```sh
cargo test --locked --no-default-features
cargo build --release --locked -j 4
sample="$(mktemp -d)/article.html"
cp ../../spec/fixtures/web-article.html "$sample"
target/release/opendocs-gpui --inspect "$sample"
target/release/opendocs-gpui "$sample"
```

The diagnostic reads the same session without opening a window. It prints
the profile, editable count, first stable ID, its tag or cell address, and
title. For a headless build, use
`cargo run --locked --no-default-features -- --inspect FILE`.

On macOS, add `--features gpui_platform/runtime_shaders` to the native
build if the Xcode Metal toolchain is unavailable. CI compiles and links
the app with this feature on macOS. It runs the session suite and
opens all four formats via `--inspect` on Linux, macOS and Windows.

## Try an edit

1. Pick a row with a click or Up and Down. Ctrl+Home and Ctrl+End jump to
   the first and last rows. The outline renders visible rows on demand.
2. Type to append or press Ctrl+A and type to replace the value. Backspace
   removes one Unicode scalar. Ctrl+C copies the draft and Ctrl+V pastes.
3. Ctrl+S commits one edit, and Esc discards the draft. Save or discard
   before changing rows or quitting with Ctrl+Q.

For a blank workbook, save `2` in A1 and `=A1+3` in B1. The saved value
should be `5`. Change A1 to `9`, save and inspect B1 again. The formula
should still be present and the result should be `12`.

## What this tests

The session validates on open and holds the exact source snapshot.
Document and slide edits target a stable block ID. Sheet edits use the
tab name and address, and keep selection by tab ID and address. Both go
through `mutation::save` with the expected snapshot, so the CLI and this
editor share validation, locking, stale-write protection and atomic saves.
A conflict preserves the draft. Copy it with Ctrl+C before discarding
and reopening the changed file.

The outline exposes plain text leaves and populated cells, plus A1 and B1
on every tab. It omits rich text, numeric or ambiguous references and images.
It does not execute the HTML runtime, render a paginated preview, present slides or draw a spreadsheet
grid. Input is a keyboard probe without cursor placement, IME composition
or undo. Load, save, validation and recalculation run synchronously.

## Reproduce the Linux trial

On Debian x86-64, install dpkg, Xvfb, xauth, xdotool, dbus-run-session,
ImageMagick, ps and a Vulkan driver such as Mesa lavapipe. Start in
this directory and build the CLI as well as the probe above.

```sh
cargo build --locked --manifest-path ../../Cargo.toml -p opendocs-cli
python3 measure.py --capture /tmp/new-deck-view.png
```

The script builds a temporary XZ-compressed DEB, compares its extracted
executable with the original, and runs the extracted copy on a private
display. The temporary package has minimal metadata and no dependency
resolution or desktop integration. Never distribute or install it.
The script checks keyboard saves for all four formats, then jumps to
the last cell of a 10,000-row workbook and saves a new formula.
Pass a new path for the optional capture or omit that argument. Timings
include process launch, window search, focus and image sampling. Memory
includes any software rasterizer in the process.
