Title: Could a Rust desktop call the document core directly?
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: Compare stock GPUI with RSCode’s fork, then test the parts that matter for a small HTML editor.

## Framework evidence

[GPUI 0.3.0](https://github.com/zed-industries/gpui/blob/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9/README.md)
is Apache-2.0. Its maintainers identify two deployed products, Zed and
Delta. They target Metal, DirectX 11 and wgpu and warn of pre-1.0
breaking changes and no minimum supported Rust version. Their 120 fps
goal is not a measurement of this editor. The README also describes
optional downstream fixes for event loop starvation and EGL error
handling. A shipping team needs to own version pins, platform testing
and the choice of which fixes to carry.

The official examples include [text input](https://github.com/zed-industries/gpui/tree/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9/crates/gpui/examples)
and accessibility. The application still has to implement composition,
text selection and appropriate accessible roles and actions, then test
them with native input methods and assistive technology.

[RSCode’s vendor notes](https://github.com/rokartur/rscode/blob/d606fe93fe82ca03302a1a8eebd217f9c04d2030/native/vendor/README.md)
show a retained-mode fork, longbridge/gpui-fast at f0a91cf9, plus
local patches to GPUI and three platforms. Upgrades involve reapplying
changes. That is one team's choice. We should first measure published
crates with no fork. The [workbench study](2026-12-13-rscode-workbench.md)
also shows why native rendering alone would leave us with HTML work.
RSCode has separate web view adapters on each platform.

## What a trial can decide

The existing CLI, MCP and desktop share Rust file operations. A GPUI
window can hold a Rust session and call those operations without
marshalling data to a Svelte frontend. Test selection, explicit edits,
workbook formulas, id preservation, locking and conflicting writes.
Measure a minimal Linux installer against the owner's 5 MB limit.

Drawing an outline does not establish browser fidelity. The exported
file must still work offline, including the pinned JavaScript for page
breaks, slides and workbook interaction. Matching the actual reader
would require an OS web view or an external browser even with a pure
Rust shell. Replacing the shell alone would also leave accessibility,
menus, file pickers, preview focus and print integration to verify.
