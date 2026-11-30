# Implementation Rules

## Language and workspace
1. Rust stable is the default for product code.
2. Use Cargo workspaces and keep crates narrowly scoped.
3. Prefer safe Rust; `unsafe` requires a documented safety justification and review.
4. Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` before merging.

## Architecture
5. Domain types must not depend on UI, LLM providers, browser automation, or persistence implementations.
6. Integrations must be behind traits in `utr-adapters`.
7. Use async traits only at I/O boundaries; keep pure domain logic synchronous.
8. Prefer a modular monolith before microservices.
9. Avoid adding dependencies without documenting why and checking license, maintenance, and security posture.

## Multi-agent collaboration
10. Every agent task must have one owner, explicit file ownership, immutable inputs, output artifacts, and acceptance tests.
11. Agents must not edit files owned by another task.
12. One integration owner controls shared contracts and merges.
13. Agents report tests actually run; never fabricate successful test results.
14. Parallelize independent modules only after interfaces are agreed.

## Evidence and compatibility
15. Distinguish observed, officially documented, inferred, and unknown facts.
16. Every behavior requirement links to evidence or is marked as a deliberate product decision.
17. Compare only authorized and reproducible user-visible behavior.
18. Do not claim compatibility beyond tested scope; report gaps and tolerances.

## Security, privacy, and IP
19. Do not bypass authentication, DRM, license checks, paywalls, rate limits, or access controls.
20. Do not collect secrets, private user data, or unrelated files.
21. Do not copy proprietary source, confidential implementation details, protected assets, or branding.
22. Use test data and accounts controlled by the project owner.
23. Respect licenses and terms; obtain legal review when uncertain.

## Code quality
24. Prefer explicit error types and contextual errors.
25. Avoid panics in application paths; use `Result`.
26. Add tests with each feature; test edge cases and failure paths.
27. Keep functions focused and public APIs documented.
28. Use structured logs; never log credentials or sensitive payloads.
