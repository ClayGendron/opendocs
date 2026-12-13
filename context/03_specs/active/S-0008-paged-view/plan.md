# S-0008 implementation

Adapt the Paged.js chunker loop and before/after hooks described in
the runtime viability study. Use block boundaries as break tokens,
grow for an oversize single block, and restore the original nodes on
failure. Test the exact asset embedded in the skeleton. Generate a
font-enabled reader environment independently of the no-script tests.
