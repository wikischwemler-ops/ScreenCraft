# ScreenCraft

Eigenständige Windows-11-Anwendung für Bildschirmaufnahmen in Rust: Bereich, Fenster oder Vollbild aufnehmen, im Editor annotieren, verwalten und weitergeben.

ScreenCraft entsteht als Clean-Room-Nachbau aus sichtbarem Verhalten und offizieller Dokumentation eines Referenzprodukts. Es enthält keinen fremden Code und keine fremden Assets.

**Stand:** Analysephase. Es gibt noch keinen lauffähigen Code.

## Inhalt

- [docs/project/scope.md](docs/project/scope.md): Umfang, Ausschlüsse, Risiken
- [docs/project/feature-inventory.md](docs/project/feature-inventory.md): Funktionen mit Priorität und Beleg
- [docs/project/open-questions.md](docs/project/open-questions.md): offene Entscheidungen
- [docs/workflow.md](docs/workflow.md) und [docs/implementation-rules.md](docs/implementation-rules.md): Ablauf und Regeln
- `.claude/skills/`: Skills für die einzelnen Phasen

## Einrichtung

Nach dem Klonen einmal die Branch-Prüfung aktivieren:

```bat
tools\git_hooks_einrichten.bat
```

Neue Branches heißen dann zweistufig, z. B. `feat/editor-werkzeuge`. Details: [docs/branch-naming-setup.md](docs/branch-naming-setup.md).
