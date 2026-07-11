# Requirements Traceability Matrix — autonomous_qa_laboratory

Requirements were inferred from the only available sources: `README.md`,
`.gitignore`, `kestrel.toml`, and `src/docs/master_prompt.md`. There is no
product brief, issue tracker, or acceptance-criteria document in the repo.

Status legend: Verified · Partially implemented · Implemented but unverified ·
Missing · Contradictory · Broken · Not testable in current environment.

| ID  | Description                                                                  | Source                       | Type           | Priority | Verification method                | Status        | Evidence / gaps                                              |
|-----|------------------------------------------------------------------------------|------------------------------|----------------|----------|------------------------------------|---------------|--------------------------------------------------------------|
| R1  | The repository is a Kestrel-scaffolded project                               | README.md                    | Functional     | Medium   | File inventory                     | Verified      | `.gitignore`, `kestrel.toml`, `README.md` present            |
| R2  | The project is a Rust project (build output under `/target` is ignored)      | `.gitignore` (`/target`)     | Deployment     | High     | `cargo build`                      | Missing       | No `Cargo.toml`; build fails                                 |
| R3  | The project has a verification ladder (fmt + test)                           | `kestrel.toml` `[verify]`    | Maintainability| High     | `verify()` / `cargo fmt --check`   | Broken        | Steps commented out; no manifest                             |
| R4  | A model provider can be configured via "Settings"                            | README.md                    | Usability      | Low      | Inspect Settings UI/config         | Not testable  | No Settings UI or config artifact in repo                    |
| R5  | An existing software application exists to be audited                        | master_prompt.md §1, §20     | Functional     | Critical | Source file inventory              | Contradictory | master_prompt assumes an app; repo contains none             |

### Contradictions

- **R5 vs. repository state:** The master prompt opens by addressing "an
  existing software project" and instructs the agent not to redesign or replace
  it. The repository, however, contains no software. This is the root
  contradiction blocking the entire QA cycle. Safest interpretation: the QA
  agent must **not** fabricate a new application (that would violate §2
  "Preserve working behavior" / "not ... replace it with a new project"); it
  must instead report the absence and request the real target.
- **R2 vs. R1:** The `.gitignore` implies Rust, but no Rust manifest exists.
  Safest interpretation: the ignores are template residue; do not assume a
  hidden Rust crate exists.
