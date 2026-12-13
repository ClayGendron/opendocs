Title: GPUI in production and the opendocs desktop
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: A native Rust client edited all four profiles. Its minimal Linux package exceeded the installer cap before adding HTML preview.

## Recommendation

Keep Tauri 2 and Svelte for v0.1. Continue to put document behavior
in Rust. GPUI is credible for a production team building a custom
GPU-rendered interface and willing to own native integration. Zed and
Delta are deployment evidence. The framework is pre-1.0, can break
APIs between releases and tracks current stable Rust. See the
[upstream and RSCode study](2026-12-13-gpui-feasibility.md) for
primary sources and maintenance trade-offs.

## Size is already a constraint

| Linux amd64 package | Bytes on disk | Against 5,000,000 |
| --- | ---: | ---: |
| [Tauri desktop in CI](https://github.com/ClayGendron/opendocs/actions/runs/49135123005/job/151146996201) | 4,084,590 | 915,410 under |
| [GPUI trial](../../experiments/gpui-probe/README.md) | 5,247,824 | 247,824 over |

These are package measurements at f769ed8. The Tauri product build
includes its existing editor and preview integration. The GPUI
experiment has only a stripped 20,945,656-byte executable and minimal
Debian control data. It excludes fonts, desktop integration and HTML
preview. Different build environments and package contents preclude
attributing the whole difference to the framework. This is a failed
size test for this configuration. Further optimization may change it.

## What carries over

The trial calls the same Rust crate as Tauri, the CLI and MCP.
`Session::open` reads and validates a snapshot. The GPUI window owns
selection and a draft. On explicit save the session sends a stable
block ID or a qualified cell address to `mutation::save` along with
the expected source. Core owns the lock, validation, atomic replacement
and IronCalc evaluation. No CLI subprocess, frontend IPC, JavaScript,
TypeScript, WebView or GPUI fork is involved in this editing path.

This shares document operations. Each client still builds its own view
of the open file. The GPUI client only exposes plain text and cell
inputs. It skips mixed markup, images and ambiguous character references.
It does not paginate, display a slide as a slide, draw a spreadsheet
grid or implement the browser runtime. The screenshot shows the extent
of the native UI.

## Verification

At [f769ed8](https://github.com/ClayGendron/opendocs/commit/f769ed8),
the [CI matrix](https://github.com/ClayGendron/opendocs/actions/runs/49135122987)
linked a debug GPUI executable, passed seven session tests and ran
`--inspect` on all four formats on Linux, macOS and Windows. The files
yielded one doc block, one web block, 12 editable slide blocks and 43
cell rows. The tests also covered noninitial selections, a second tab,
an advisory lock, an external edit, retaining a rejected draft, HTML
escaping and reloading formulas. The macOS build enabled runtime
Metal shader compilation. CI did not open native windows or measure
GPUI installers on macOS or Windows.

![Native GPUI outline and text editor showing the first heading of the estuary deck](2026-12-13-gpui-window.png)

### Linux window and package test

Follow [the reproduction steps](../../experiments/gpui-probe/README.md#reproduce-the-linux-trial).
The experiment used Debian 13 amd64, rustc 1.100.1, GPUI 0.3.0 with
X11, and the release profile used by the Tauri app. The local build
used identical Rust source, core checkout and lockfile from a sibling
directory with the relative core path adjusted. The executable SHA-256
was `3d3be81f30c75a5587140ae0a2d535e865ef8436b8c891f26807ad6dd12b0421`.
dpkg-deb 1.22.22 used XZ level 9. The script extracted and compared
the payload byte for byte before running it. No package was installed.

In three runs on a private Xvfb display with Mesa llvmpipe, keyboard
edits through the window preserved the expected full outline in web,
doc and slide files. A dirty attempt to quit stayed open and preserved
the file. Esc discarded the draft. Editing the second slide block left
the first intact. Saving A1 and B1 recalculated 5 and then 12 with the
formula intact. In a separate workbook with two populated columns and
10,000 rows, Ctrl+End followed by a save changed B10000 to
`=A10000+1`. The CLI read back 10001. Short test inputs issued expected
markup-ratio warnings. All three packages measured the same size.

| Input | Observed first paint in ms, in run order | Median ms | Median RSS in MiB |
| --- | --- | ---: | ---: |
| web-minimal | 2736, 586, 583 | 586 | 108.5 |
| doc-minimal | 657, 585, 584 | 585 | 108.3 |
| estuary-slides | 652, 596, 594 | 596 | 108.6 |
| book | 597, 596, 600 | 597 | 108.1 |
| large | 1152, 598, 1085 | 1085 | 123.6 |

The clock starts before process launch and stops at the first sampled
nonblank window. It includes finding and focusing the window and
capturing a reduced image. RSS was sampled half a second later. The
first launch was slower. Software rendering, driver
caching and sampling overhead limit these numbers to this host. They
cannot establish frame rate, interactive latency on a physical GPU or
a speedup over Tauri.

## What would justify a migration?

1. Show a user-visible gain on identical files and hardware. Compare
   page navigation and grid input latency, including large saves.
   This trial draws only visible rows but constructs all cell records
   synchronously. Validation and view construction both parse tabs.
   Reuse a validated model and move expensive work off the UI thread
   before benchmarking either shell.
2. Verify the HTML authoring preview, printing and page breaks with
   actual system views. GPUI needs no TypeScript or JavaScript
   in the shell. HTML files still need their pinned browser scripts
   for interactive behavior. RSCode also maintains separate platform
   web views. A native shell alone would leave that integration to us.
3. Verify selection, undo, IME composition, focus across surfaces,
   screen readers, clipboard, platform shortcuts, Wayland and driver
   fallback on real systems. Budget for framework upgrades. Require
   feature-complete installers under 5 MB on all three operating
   systems before reconsidering the release stack.
