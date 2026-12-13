Title: How RSCode draws a window
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: One workbench owns the models. Cached parts redraw independently and OS views display HTML.

## What transfers to the opendocs editor?

I inspected [rokartur/rscode at d606fe9](https://github.com/rokartur/rscode/tree/d606fe93fe82ca03302a1a8eebd217f9c04d2030)
from the prior-art registry, without building the application. These
observations describe the source. I did not measure memory or latency.

* ARCHITECTURE.md lines 58–117 and native/crates/app/src/workbench.rs
  around 663 show a GPUI entity per window. Rendering coordinates the
  active model, outline, panels and dirty state. The initial view can
  draw before background services finish.
* In that crate, workbench/part_view.rs uses a weak workbench handle to
  render cached title, grid and status views. A scroll can invalidate
  one part. A counter makes unnecessary rendering testable.
* webview.rs dispatches to macos.rs, windows.rs and linux.rs for
  WKWebView, WebView2 and WebKitGTK. workbench/webview_panels.rs
  separates visible panels, origin, saved state and pending messages.
  The application distinguishes editor chrome and HTML surfaces.

## Fit

For the existing Tauri 2 and Svelte track, let Rust own the open path,
source snapshot and save transaction. Derive the outline and text editor
from stable block ids. Keep keyboard, focus, pending edits and status in
one window. Isolate the HTML preview and avoid loading it on selection
or status changes. Test keyboard save, stale snapshots and navigation.
Porting GPUI, Bun or the extension host would introduce a second UI
stack for functions outside the single-document scope. The design above
is an inference, with no speed claim.
