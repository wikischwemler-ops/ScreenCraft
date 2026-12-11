---
name: architecture-mapper
description: Phase 5: Design an independent Rust architecture for the approved feature set, with module boundaries, dependency and license review, and decision records.
---

# Architecture Mapper Skill

## Mission
Design an independent Rust architecture for the approved feature set.

## Default principles
- Rust stable, Cargo workspace, modular monolith.
- `egui/eframe` for an all-Rust native control center unless UX requirements justify another shell.
- Keep domain logic UI-independent.
- Put model providers, observation tools, persistence, and test runners behind traits.
- Prefer SQLite for local-first project state; consider PostgreSQL only for a justified shared service.
- Use Tokio for asynchronous I/O, not as a blanket requirement for pure logic.

## Steps
1. Derive performance, privacy, offline, accessibility, reliability, and portability requirements.
2. Define domain entities and module boundaries.
3. Document API contracts and data ownership.
4. Evaluate crates, platform support, maintenance, and licenses.
5. Threat-model data flows and permissions.
6. Record architecture decision records.

## Output
Architecture diagrams, module contracts, dependency/license register, decision records.
