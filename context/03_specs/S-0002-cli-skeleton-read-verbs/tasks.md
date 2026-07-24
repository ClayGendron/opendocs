# S-0002 tasks

- [ ] Resolve [NEEDS CLARIFICATION]: markdown dialect (CommonMark vs GFM)
- [ ] Cargo workspace: opendocs-core + opendocs-cli; CI (fmt, clippy, test)
- [ ] opendocs-core::output — Envelope type, render chokepoint, exit-code wrapper, BrokenPipe→0
- [ ] clap wiring: usage errors → exit 2; `--` support; `-` operand; global flags (--json, --plain, --color, -q)
- [ ] TTY probe + NO_COLOR handling
- [ ] opendocs-core::doc — zone locator + read-only block model (file and stdin)
- [ ] Verb: outline (+ --json)
- [ ] Verb: validate (table-driven OD-R rules from S-0001)
- [ ] Verb: read (markdown default, --as html|json)
- [ ] Golden tests per verb × fixture
- [ ] Contract tests: exit ladder, SIGPIPE, one-JSON-value, piped==plain
- [ ] Residue gate + ledger close-out on landing (incl. Implemented-by on D-0003)
