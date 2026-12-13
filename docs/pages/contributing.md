# Contributing

Start with a source checkout of [opendocs](https://github.com/ClayGendron/opendocs) and the current stable Rust toolchain. Read `context/README.md` for the research, decision and spec process.

## Test the Rust workspace

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features
cargo test --all-features
cargo check --manifest-path fuzz/Cargo.toml
```

The Rust suite includes conformance corpus cases, fixture budgets, golden outputs and mutation contracts. CI also runs all three libFuzzer targets on nightly. See `fuzz/README.md` for longer runs.

## Run the browser checks

Use Node 22 or later. Playwright installs engines for testing only.

```sh
npm ci
npx playwright install --with-deps chromium firefox webkit
npm run runtime
git diff --exit-code
npm test
```

Run this in a clean checkout. Regenerating the runtime must reproduce the checked-in script and fixture pins.

## Develop the desktop app

Install [Tauri’s platform prerequisites](https://v2.tauri.app/start/prerequisites/) before starting the Svelte development server and native window.

```sh
cd desktop
npm ci
npm run tauri dev
```

## Build the documentation

From the repository root, install the root dependencies and build the static site. Open `docs/dist/index.html` or serve that folder over HTTP. Editing a Markdown file in `docs/pages` and rebuilding refreshes both the page and search index.

```sh
npm ci
npm run docs
python3 -m http.server 3000 --directory docs/dist
```

With Playwright Chromium installed, run `npm run test:docs`. The site includes its own fonts and icons. See the [font license](../../desktop/src-tauri/fonts/OFL.txt) and [icon license](https://github.com/lucide-icons/lucide/blob/main/LICENSE).
