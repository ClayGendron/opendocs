# Desktop v0.1

Install stable Rust, Node 22 and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).
From desktop run `npm ci`, then `npm run tauri dev`. Open an opendocs file or use New to create one. Pick a text block on the left, replace its text and save.
The preview shows the last saved bytes. A formatted block warns that
plain-text replacement removes inline markup. To keep those spans,
discard the edit. If another writer changed the file, copy your draft,
discard and reopen before trying again.

Files stay local. The native picker supplies the path. The preview
is a sandboxed frame with the pinned script and embedded fonts only.
On Windows install WebView2 beforehand. CI builds unsigned test installers
and checks every byte count. Release signing remains outside this pilot.
The Latin subset of Source Sans 3 comes from Fontsource 5.2.8, under
the [OFL](src-tauri/fonts/OFL.txt).
