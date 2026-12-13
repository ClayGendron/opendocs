# GPUI experiment

This is a disposable Rust client of the existing opendocs-core library.
It lives outside both release workspaces. Use **copies** of local files.
The Save button and Ctrl+S write to the file you opened.

## Try it

Start in this directory with current stable Rust. For Linux, use X11,
Fontconfig, the xkbcommon and xkbcommon-x11 development packages and
a working graphics driver. For macOS, add
`--features gpui_platform/runtime_shaders` to the native build command
if the Xcode Metal toolchain is unavailable.

```sh
cargo test --locked --no-default-features
cargo build --release --locked
target/release/opendocs-gpui --inspect ../../spec/examples/estuary-sheets.html
sample=$(mktemp -d)
cp ../../spec/examples/estuary-slides.html "$sample/deck.html"
target/release/opendocs-gpui "$sample/deck.html"
```

Choose a row or use Up and Down. Ctrl+Home and Ctrl+End jump to an
endpoint. Type to append or press Ctrl+A before replacing a value.
Ctrl+C copies the whole draft. Ctrl+V pastes. Esc discards unsaved
changes. Save, reopen and compare in a browser. Ctrl+Q quits.

The window shows plain blocks and cell inputs. Mixed inline markup
is skipped to avoid flattening formatting. The outline includes A1
and B1 on each tab even when empty. This trial has no HTML preview,
rich text cursor, IME composition, native application menus or file
picker. Loading, model construction and saving run synchronously.
