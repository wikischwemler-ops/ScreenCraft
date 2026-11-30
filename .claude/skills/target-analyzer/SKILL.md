---
name: target-analyzer
description: Phase 1-2: Umfang eines eigenständigen Desktop-Nachbaus festlegen. Erstellt scope.md, feature-inventory.md und open-questions.md aus erlaubt zugänglichen Informationen. Nutzen, wenn ein neues Referenzprodukt analysiert wird.
---

# Target Analyzer Skill

## Mission
Define the scope of an independent desktop alternative using authorized information.

## Inputs
Reference product, user goals, permitted access, supported OS targets, supplied documentation/sample files.

## Steps
1. Identify user personas and top desktop workflows.
2. Record access mode: user-visible UI, official docs/API, source-available, or mixed.
3. Inventory menus, panels, commands, keyboard shortcuts, import/export formats, plugins, and settings that are visibly available.
4. Rank features: P0 essential, P1 important, P2 later, excluded.
5. Record platform-specific behavior separately.
6. Create scope, feature inventory, risk list, and open questions.

## Output
`scope.md`, `feature-inventory.md`, `open-questions.md`.

## Acceptance
Every feature has a user goal, priority, platform, evidence reference, and confidence. No hidden internals are asserted without evidence.
