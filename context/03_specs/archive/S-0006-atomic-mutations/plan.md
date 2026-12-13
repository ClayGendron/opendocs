# S-0006 implementation

Use D-0003 and its Unix CLI and lol-html studies. The scanner owns
spans and preflight. Rewrite through lol_html and verify output via
the scanner. Limit the operation count per batch. Keep a persistent
sibling lock across the read and atomic replacement because renaming
a locked document changes its inode. Acquire both paths in lexical
order for output aside. Never unlink the lock under waiters.
