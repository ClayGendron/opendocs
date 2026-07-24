# Invalid fixtures

One file per document-state rule in `spec/format-v0.1.md` §8. Each is a
minimal corruption of `web-minimal.html` (or `doc-minimal.html` where
the rule needs a runtime) and violates **exactly one** rule — a
conforming validator must report that rule and no other. ODOC-R016 is an
operation rule (batch nesting) and cannot be represented as a file at
rest.

| File | Rule | Corruption |
|------|------|------------|
| `odoc-r001-missing-charset.html` | ODOC-R001 | `<meta charset="utf-8">` removed from the shell |
| `odoc-r002-zone-order.html` | ODOC-R002 | agent-prompt zone moved before the manifest |
| `odoc-r003-runtime-in-web.html` | ODOC-R003 | a (correctly pinned) runtime zone present in a web-type file |
| `odoc-r004-hash-mismatch.html` | ODOC-R004 | one character of `data-odoc-hash` altered; content unchanged |
| `odoc-r005-bad-type.html` | ODOC-R005 | `manifest.type` is `"webpage"`, not in the enum |
| `odoc-r006-theme-element-selector.html` | ODOC-R006 | bare `p { … }` rule in the theme zone |
| `odoc-r007-missing-id.html` | ODOC-R007 | a `<p>` block with no `data-odoc` |
| `odoc-r008-bad-id-form.html` | ODOC-R008 | 4-char id `k7f2` (pre-decision length; now invalid) |
| `odoc-r009-duplicate-id.html` | ODOC-R009 | two blocks share `a7k2mq` |
| `odoc-r010-implied-close.html` | ODOC-R010 | `</p>` omitted, closed implicitly by `</main>` |
| `odoc-r011-single-quoted-attr.html` | ODOC-R011 | `data-odoc='a7k2mq'` single-quoted |
| `odoc-r012-inline-style.html` | ODOC-R012 | `style="color: #ff0000"` on a content block |
| `odoc-r013-unescaped-island.html` | ODOC-R013 | manifest string contains a raw `<` (must be `\u003C`) |
| `odoc-r014-void-slash.html` | ODOC-R014 | `<hr … />` written with a self-closing slash |
| `odoc-r015-disallowed-element.html` | ODOC-R015 | a `<div>` in the content zone |
