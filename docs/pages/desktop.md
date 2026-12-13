# Desktop editor

Open a web page or paged report in the Tauri 2 desktop app. The outline, text editor and saved preview share one open document.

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

Rust keeps the path and last saved bytes. Svelte displays editable leaves and sends an ID and new text back to Rust. Selection changes leave the saved HTML preview alone. Saving checks the source under the same advisory lock used by the CLI. The preview adds a local reader font without changing the stored theme.
