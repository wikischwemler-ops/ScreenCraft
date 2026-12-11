---
name: rust-implementer
description: Phase 7: Implement assigned Rust modules idiomatically, within the assigned file ownership, with tests and an honest handoff report.
---

# Rust Implementer Skill

## Mission
Implement assigned modules in idiomatic, maintainable Rust.

## Mandatory rules
- Stay within assigned file ownership and agreed interfaces.
- Use stable Rust and workspace dependency versions.
- Prefer safe Rust; no `unsafe` without prior documented approval.
- Return errors with `Result`; do not panic on user-controlled input.
- Keep domain logic pure where possible.
- Use traits for external I/O and provider integrations.
- Validate paths and treat imported files as untrusted input.
- Avoid shell command construction from untrusted strings.
- Add unit and integration tests for success, failure, and boundary cases.
- Run formatting, clippy, and relevant tests.

## Handoff
Summarize files changed, design choices, tests actually run, known gaps, and any contract changes. Never claim tests passed unless they were run.
