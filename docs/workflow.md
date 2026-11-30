# End-to-end workflow

1. Intake: identify target, intended replacement, platforms, user priorities, and authorized materials.
2. Discovery: inventory visible capabilities and workflows.
3. Behavior analysis: record reproducible inputs, actions, outputs, state changes, and errors.
4. Specification: write Given/When/Then acceptance criteria with evidence links.
5. Architecture: select Rust modules, UI, storage, and adapters based on requirements.
6. Planning: build dependency-aware task packets and assign file ownership.
7. Implementation: parallelize independent modules; integrate continuously.
8. Verification: run unit, integration, end-to-end, accessibility, performance, and reference comparison tests as applicable.
9. Release: package, document known gaps, check licenses and security, and publish reproducible build information.

At every gate, unresolved facts remain explicitly unknown. The orchestrator may not silently convert guesses into requirements.
