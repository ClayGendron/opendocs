# Desktop editor

Open or create a page, report, deck or workbook in the Tauri 2 desktop app. The outline, text editor and saved preview share one open document.

## Install the app

Choose a successful [Desktop build](https://github.com/ClayGendron/opendocs/actions/workflows/desktop.yml) for your revision. Sign in to GitHub and download the installer for your platform. Check that your system permits unsigned development builds.

| Platform | Installer | HTML engine |
| --- | --- | --- |
| Linux | Debian package | WebKitGTK 4.1 |
| macOS | Disk image | WKWebView |
| Windows | NSIS executable | WebView2 |

The app uses the system web view. Linux requires compatible WebKitGTK libraries. Windows needs the WebView2 runtime.

## Edit a paragraph

1. Download the [example report](../report.html) to your computer.
2. Choose **Open file** or press Ctrl O (⌘ O on macOS). Choose the HTML file.
3. Select the count under **Text blocks**. The ID alongside the editor remains the same after a save.
4. Change the text. The preview keeps showing the last saved version.
5. Press Ctrl S (⌘ S on macOS) or choose **Save**. Check the updated preview.

The editor handles one text block at a time. Saving replaces inline styling and links inside that block with plain text. The editor warns on formatted blocks. Use **Discard edit** to return to the saved text before switching blocks.

## Handle a conflict

If the CLI is writing, wait for the lock to clear and try again. If another editor has already changed the file, the app refuses to overwrite the new version. Copy your draft somewhere safe, discard the pending edit, reopen the file and reconcile your change. Save or copy any draft before closing the window.

## How the window works

Rust keeps the path and last saved bytes. Svelte displays editable leaves and sends an ID and new text back to Rust. Selecting a slide centers it in the preview. Selecting another text block in a report leaves the saved preview alone. Saving checks the source under the same advisory lock used by the CLI. The preview adds a local reader font without changing the stored theme.

## Build a presentation

Choose **New slides**, enter a title and select 16:9 or 4:3. Pick a new HTML path. Select the numbered heading for a slide in the sidebar. Use **+ Slide** to add a slide after it, or the arrows above the list to move it.

Select a heading or block and add text or an image below it. Use **+ Notes** for the presenter’s script. Choose **Reveal** on a paragraph or image to show it on the next advance. Structural and style changes save immediately. Use **Save** for text edits.

Choose **Expand** and then **Present** in the preview. Click the slide to advance. Use **Back to editor** to return. Choose **Slide PNG** or **Deck PDF** for a new export path. These exports require a supported installed Chromium-family browser. See [Slides and presentations](slides.md) for the keyboard controls and an example.

## Edit a workbook

1. Choose **New workbook** or open the [estuary example](../../spec/examples/estuary-sheets.html).
2. Double-click a cell to select its input in the formula bar. You can also use arrow keys and Enter.
3. Type a value or a formula such as `=SUM(B2:B4)`. Use Shift+Enter for a line break. Press Enter again or choose **Save**. All tabs recalculate together.
4. Choose **+ Tab**, **Rename** or **Name range** to organize the data. Use **Paste range** for tab-separated rows and specify the exact destination rectangle.
5. Use **Export CSV** to save calculated values from the current tab.

A pending cell edit must be saved or discarded before switching cells. The scratch calculator below the tabs leaves the saved cells alone. See [Sheets and formulas](sheets.md) for supported inputs and limits.
