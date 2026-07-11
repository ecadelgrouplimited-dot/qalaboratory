# Defect Register — autonomous_qa_laboratory

Each defect is grounded in a reproducible command. No defect is recorded for
code that does not exist (per the master prompt's "Evidence before claims"
principle).

---

## D-001 — No application exists to audit

| Field                | Value                                                                 |
|----------------------|-----------------------------------------------------------------------|
| ID                   | D-001                                                                 |
| Severity             | Critical                                                              |
| Confidence           | Certain                                                               |
| Affected area        | Entire project                                                        |
| Requirement violated | R5 (master_prompt: QA cycle on "an existing software project")        |
| Reproduction         | `dir /s /b` in project root; `search "fn "`                           |
| Expected result      | A repository containing application source to audit                   |
| Actual result        | Only `.gitignore`, `kestrel.toml`, `README.md`, `src/docs/master_prompt.md` exist; no source files |
| Root cause           | Application source was never added (or was not committed)             |
| Proposed fix         | Supply the real application source, or scaffold the intended crate    |
| Regression risk      | N/A (nothing to regress)                                              |
| Verification method  | Re-run file inventory; confirm source files present                   |
| Status               | Unresolved                                                            |

## D-002 — Scaffold contradicts itself: Rust ignores present, no manifest

| Field                | Value                                                                 |
|----------------------|-----------------------------------------------------------------------|
| ID                   | D-002                                                                 |
| Severity             | High                                                                  |
| Confidence           | Certain                                                               |
| Affected area        | Build configuration                                                   |
| Requirement violated | R2 (`.gitignore` ignores `/target`, implying a Rust project)          |
| Reproduction         | `read_file .gitignore` (contains `/target`); `dir Cargo.toml` (absent)|
| Expected result      | If `/target` is ignored, a `Cargo.toml` should exist                  |
| Actual result        | No `Cargo.toml`; `cargo build` → "could not find Cargo.toml"          |
| Root cause           | `.gitignore` carried over from a Rust template; crate never created   |
| Proposed fix         | Add `Cargo.toml` + `src/main.rs`, or remove the Rust-specific ignores |
| Regression risk      | None                                                                  |
| Verification method  | `cargo build` exits 0                                                 |
| Status               | Unresolved                                                            |

## D-003 — Intended verification ladder is non-functional

| Field                | Value                                                                 |
|----------------------|-----------------------------------------------------------------------|
| ID                   | D-003                                                                 |
| Severity             | High                                                                  |
| Confidence           | Certain                                                               |
| Affected area        | CI / quality gates                                                    |
| Requirement violated | R3 (`kestrel.toml` `[verify]` section)                                |
| Reproduction         | `read_file kestrel.toml` (steps commented out); `cargo fmt --all -- --check` (fails); `verify()` ("no ladder found") |
| Expected result      | A runnable verify ladder (`cargo fmt --check`, `cargo test`)          |
| Actual result        | Steps are commented out; even if enabled they fail with no manifest   |
| Root cause           | Ladder never configured; no manifest to run against                   |
| Proposed fix         | After adding a manifest, uncomment + populate `[verify].steps`        |
| Regression risk      | None                                                                  |
| Verification method  | `verify()` detects and passes the ladder                              |
| Status               | Unresolved                                                            |

## D-004 — No product requirements source besides the process document

| Field                | Value                                                                 |
|----------------------|-----------------------------------------------------------------------|
| ID                   | D-004                                                                 |
| Severity             | Medium                                                                |
| Confidence           | High                                                                  |
| Affected area        | Requirements / scope                                                  |
| Requirement violated | master_prompt §4 (locate all sources of requirements)                 |
| Reproduction         | `read_file README.md` (generic scaffold text); no specs/issues/AC     |
| Expected result      | A product brief or acceptance criteria defining intended behavior     |
| Actual result        | README only says "A new project scaffolded by Kestrel"                |
| Root cause           | Product scope never documented                                        |
| Proposed fix         | Provide a product brief / acceptance criteria                         |
| Regression risk      | None                                                                  |
| Verification method  | Requirements register can be populated from a real source             |
| Status               | Unresolved                                                            |

## D-005 — README references a "Settings" UI not present in the repository

| Field                | Value                                                                 |
|----------------------|-----------------------------------------------------------------------|
| ID                   | D-005                                                                 |
| Severity             | Informational                                                         |
| Confidence           | High                                                                  |
| Affected area        | Documentation                                                         |
| Requirement violated | R4 (README: "configure a model provider in Settings")                 |
| Reproduction         | `read_file README.md`                                                 |
| Expected result      | Either the Settings UI exists in-repo, or the README clarifies it is external (the Kestrel host app) |
| Actual result        | No Settings UI or config artifact in the repository                   |
| Root cause           | README is a generic template not tailored to this repo                |
| Proposed fix         | Clarify in README whether "Settings" is the Kestrel app or in-repo    |
| Regression risk      | None                                                                  |
| Verification method  | README reviewed                                                       |
| Status               | Unresolved                                                            |
