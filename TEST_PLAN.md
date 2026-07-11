# Test Plan — autonomous_qa_laboratory

## Current state

- **Test framework present:** None.
- **Existing tests:** 0.
- **Test commands:** None can run. `cargo test` fails ("could not find
  Cargo.toml"); there is no `package.json` for a JS test runner.

## Why no tests were added

The master prompt (§11) requires tests that "meaningfully exercise the
implementation." There is no implementation to exercise. Adding tests against
absent code would produce false-positive or meaningless tests — explicitly
forbidden by §11 ("Do not add tests that pass without meaningfully exercising
the implementation") and §2 ("No fake completion").

## Planned test strategy (once an application exists)

When a real target is supplied, the following regression targets (master_prompt
§11) should be covered, scoped to whatever the application actually does:

1. Build & type-check gates pass (`cargo build`, `cargo fmt --check`,
   `cargo clippy`, `cargo test` — or the JS equivalents).
2. Entry point / main flow executes without panic.
3. Input validation on any user-facing inputs (adversarial cases from §12:
   empty, whitespace, very long, Unicode, emoji, HTML, negatives, zero, huge,
   invalid dates, leap days).
4. Persistence / state correctness if the app stores anything.
5. Error and empty states render/return correctly.
6. Authorization boundaries if auth exists.
7. Reload/recovery behavior.
8. Duplicate-action idempotency.
9. Network-interruption / malformed-response handling for any I/O.

## Adversarial inputs to seed (§12)

Empty · whitespace-only · very long strings · Unicode · emoji · HTML ·
script-like text · malformed emails · duplicates · negatives · zero · huge ·
invalid dates · leap-day · expired sessions · slow/failed network · repeated
clicks · rapid navigation · refresh during mutation · back-button · multiple
tabs · missing env vars · malformed API responses · unauthorized IDs · deleted
resources · stale resources.

## Gating

No test can be marked passing until a target application exists and the test
actually runs. This plan is intentionally a forward-looking specification, not
a claim of coverage.
