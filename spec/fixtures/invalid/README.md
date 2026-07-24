# Invalid fixtures

One file per document-state rule in `spec/format-v0.1.md` §8. Each is a
minimal corruption of `web-minimal.html` (or `doc-minimal.html` where
the rule needs a runtime) and violates **exactly one** rule — a
conforming validator must report that rule and no other. OD-R016 is an
operation rule (batch nesting) and cannot be represented as a file at
rest.

| File | Rule | Corruption |
|------|------|------------|
| `od-r001-missing-charset.html` | OD-R001 | `<meta charset="utf-8">` removed from the shell |
| `od-r002-zone-order.html` | OD-R002 | agent-prompt zone moved before the manifest |
| `od-r003-runtime-in-web.html` | OD-R003 | a (correctly pinned) runtime zone present in a web-type file |
| `od-r004-hash-mismatch.html` | OD-R004 | one character of `data-od-hash` altered; content unchanged |
| `od-r005-bad-type.html` | OD-R005 | `manifest.type` is `"webpage"`, not in the enum |
| `od-r006-theme-element-selector.html` | OD-R006 | bare `p { … }` rule in the theme zone |
| `od-r007-missing-id.html` | OD-R007 | a `<p>` block with no `data-od` |
| `od-r008-bad-id-form.html` | OD-R008 | 4-char id `k7f2` (pre-decision length; now invalid) |
| `od-r009-duplicate-id.html` | OD-R009 | two blocks share `a7k2mq` |
| `od-r010-implied-close.html` | OD-R010 | `</p>` omitted, closed implicitly by `</main>` |
| `od-r011-single-quoted-attr.html` | OD-R011 | `data-od='a7k2mq'` single-quoted |
| `od-r012-inline-style.html` | OD-R012 | `style="color: #ff0000"` on a content block |
| `od-r013-unescaped-island.html` | OD-R013 | manifest string contains a raw `<` (must be `\u003C`) |
| `od-r014-void-slash.html` | OD-R014 | `<hr … />` written with a self-closing slash |
| `od-r015-disallowed-element.html` | OD-R015 | a `<div>` in the content zone |
