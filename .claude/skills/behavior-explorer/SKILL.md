---
name: behavior-explorer
description: Phase 3: Record the observable behavior of a reference application in a repeatable, evidence-backed way. Produces evidence-ledger.md and one behavior description per feature.
---

# Behavior Explorer Skill

## Mission
Create repeatable, evidence-backed descriptions of observable behavior.

## Steps
1. Use only approved test accounts, sample files, and authorized environments.
2. For each workflow, record preconditions, actions, inputs, visible state changes, output files, and error messages.
3. Repeat important scenarios to identify deterministic behavior.
4. Test benign edge cases: empty input, invalid format, boundary values, cancel, undo/redo, save/reopen.
5. Capture evidence references and environment metadata with user consent.
6. Mark inaccessible behavior as unknown; ask for a user-provided observation if necessary.

## Output
`evidence-ledger.md` and one behavior spec per feature.

## Prohibited
No access-control circumvention, credential extraction, private data inspection, intrusive probing, or unapproved automation.
