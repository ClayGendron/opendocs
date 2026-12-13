# Installation

You need a browser to read a file. Install the CLI to create reports, automate edits or connect an agent.

## Download a binary

Open [CLI release builds](https://github.com/ClayGendron/opendocs/actions/workflows/release.yml) and select a successful run for your revision. Sign in to GitHub to download the artifact for your system. The archive name contains the CLI version, operating system and CPU architecture.

Extract `opendocs` or `opendocs.exe` to a directory on your PATH. On Linux and macOS, run `chmod +x opendocs` from the extraction folder first. These are unsigned development artifacts.

## Build from source

From a checkout of [opendocs](https://github.com/ClayGendron/opendocs) with current stable Rust and a working native linker, run the following. Use the revision that accompanies this documentation.

```sh
cargo install --locked --path crates/opendocs-cli
```

Cargo normally installs the executable in `~/.cargo/bin`. On Windows the default is `%USERPROFILE%\.cargo\bin`. Add that directory to PATH if your shell cannot find it.

## Check the installation

```sh
opendocs --version
opendocs --help
```

Look for `create`, `edit`, `render` and `mcp` in the command list. An older binary on PATH can hide a new installation.

## Optional tools

- For [screenshots](verification.md), install Chrome, Chromium or Edge separately.
- For the [scripted demo](first-report.md#run-the-full-demo), use Git and Python 3.11 or later.
- To make edits without a terminal, [install the desktop app](desktop.md).
