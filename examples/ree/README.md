# Fixture provenance

`search-app/` is a small synthetic JavaScript application authored for Ghost REE qualification. It is not copied from an upstream product and contains no credentials or private customer data. The workspace MIT license applies.

Expected static observations: two JavaScript source files, a package entry `main.js`, an import from `main.js` to `search.js`, and a `fetch` call whose endpoint expression remains a static candidate. REA inspection must not execute this code. No HTTP service is supplied; the backend behavior is unknown, not recovered.

Do not treat the fixture's easily available source as proof that binary-only reconstruction or hidden differential evaluation is implemented. This is the first static adapter/retention testbed.
