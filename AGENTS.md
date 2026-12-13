# Working with opendocs

For engineering, read CLAUDE.md and context/README.md. Keep project
memory in the repository. Use the format spec and active decisions.

For authoring, follow [the opendocs skill](skills/opendocs/SKILL.md).
Get ids from outline, write by id and never patch a runtime.
Validation passing is NOT delivery. Run `opendocs validate FILE` then
`opendocs render FILE --out review.png` with a fresh path and inspect
the screenshot. With no renderer check the outline and explicitly
report **not visually verified**.
