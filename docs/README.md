# opendocs documentation

From the repository root with Node 22+ installed, build a standalone site.

```sh
npm ci
npm run docs
```

Open `docs/dist/index.html` in any browser, or serve the output with
`python3 -m http.server 3000 --directory docs/dist`. The pages, fonts,
search index and editable [example report](report.html) work offline.
You can also download **opendocs-documentation** from a successful
[CI run](https://github.com/ClayGendron/opendocs/actions/workflows/ci.yml).
Extract the whole archive and open `index.html`.

## Read the guides on GitHub

| Goal | Pages |
| --- | --- |
| Get started | [Introduction](pages/index.md), [installation](pages/install.md), [first report](pages/first-report.md) |
| Edit files | [Desktop editor](pages/desktop.md), [CLI reference](pages/cli.md), [MCP for agents](pages/mcp.md), [images](pages/images.md), [presentations](pages/slides.md), [spreadsheets](pages/sheets.md), [atomic edits](pages/transactions.md), [verification](pages/verification.md) |
| Understand the design | [File format](pages/format.md), [pagination](pages/pagination.md), [size and cost measurements](pages/performance.md) |
| Get involved | [Troubleshooting](pages/troubleshooting.md), [contributing](pages/contributing.md) |

Pages are authored in `pages/`. Update the navigation in `build.mjs` for
new pages. After building, run `npx playwright install chromium` and
`npm run test:docs`. The application test also needs `npm ci --prefix desktop`
and `npm --prefix desktop run build` before running `node desktop/tests/editor.mjs`
from the repository root.
