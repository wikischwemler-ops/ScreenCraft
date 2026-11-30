---
name: implementation-planner
description: Phase 6: Spezifikation und Architektur in kleine, einzeln prüfbare Rust-Arbeitspakete mit exklusiven Dateizuständigkeiten zerlegen. Erstellt implementation-plan.md und Aufgabenpakete.
---

# Implementation Planner Skill

## Mission
Create small, independently verifiable Rust work packages.

## Steps
1. Map requirements to crates/modules.
2. Identify dependencies and shared contracts.
3. Define vertical slices with user-visible value.
4. Assign exclusive file ownership.
5. Include tests and acceptance criteria in each task.
6. Identify risky unknowns and schedule small technical spikes.
7. Produce milestones and integration sequence.

## Task contract
Task ID, agent role, objective, inputs, owned paths, interfaces, output artifacts, dependencies, tests, risk, done criteria.

## Output
`implementation-plan.md` and one task packet per worker.

## Vorlage
Für jedes Aufgabenpaket `agent-task-template.md` in diesem Ordner verwenden.
