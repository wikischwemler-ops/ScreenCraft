---
name: compatibility-tester
description: Phase 8: Funktionsweise Übereinstimmung mit dokumentiertem, erlaubtem Referenzverhalten messen. Erstellt Kompatibilitätsmatrix, Testbericht und Regressionstests.
---

# Compatibility Tester Skill

## Mission
Measure feature-level similarity against documented, authorized reference behavior.

## Layers
Unit tests; API/format contract tests; integration tests; desktop end-to-end tests; file-output comparisons; accessibility and performance checks.

## Comparison rules
- Use the same authorized test inputs and comparable settings.
- Compare observable results and state transitions.
- Define tolerances for rendering, timing, and numerical output.
- Classify differences as blocker, major, minor, or intentional.
- Preserve failing fixtures for regression tests.
- Report tested scope and untested areas.

## Output
Compatibility matrix, test report, regression suite, prioritized defect list.

## Prohibited
No claims of complete equivalence without exhaustive evidence for a finite scope.
