# ScreenCraft

Standalone Windows 11 application for screen captures, annotation and sharing of images, written in Rust. The reference product is a commercial Windows capture tool (its name is deliberately not mentioned). ScreenCraft is a clean-room rebuild, not a copy.

Language: German.

## Rules

- [docs/implementation-rules.md](docs/implementation-rules.md) and the process in [docs/workflow.md](docs/workflow.md) are binding.
- The phase skills live in `.claude/skills/`. Results belong in `docs/project/`.
- New branches use two-level names only, e.g. `feat/editor-tools`; changes go to `main` via pull request. Enable the hook once per clone: `tools/setup_git_hooks.bat`.

## Clean-room boundaries

- Permitted sources: the visible user interface of the reference product, official documentation, observation approved by the user.
- Ask the user before every observation of the running reference product.
- No decompiling, disassembling or unpacking. No circumventing of license checks.
- Do not reuse the name, logo, icons, stamps, texts, manual content or other assets. The reference product's own file format, the names of its settings keys and its command-line options are not reused.
- Reproduce sources only in your own words. The manual does not go into the repository.
- Evidence from observation (screenshots, test captures) stays local and is not committed, see `.gitignore`. Only the text-based evidence list belongs in the repository.
- Do not commit personal data, tokens or passwords.

## Scope

All features of the reference product except:

- Social media integrations and sharing
- Video features (recording, editing, export)
- Settings dialog
- Quick-capture menu

Details, priorities and open questions: [scope.md](docs/project/scope.md), [feature-inventory.md](docs/project/feature-inventory.md), [open-questions.md](docs/project/open-questions.md).
