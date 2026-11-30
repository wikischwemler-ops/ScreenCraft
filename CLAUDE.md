# ScreenCraft

Eigenständige Windows-11-Anwendung für Bildschirmaufnahmen, Annotation und Weitergabe von Bildern, in Rust. Referenzprodukt ist Referenzprodukt von the vendor. ScreenCraft ist ein Clean-Room-Nachbau, keine Kopie.

Sprache: Deutsch.

## Regeln

- Verbindlich sind [docs/implementation-rules.md](docs/implementation-rules.md) und der Ablauf in [docs/workflow.md](docs/workflow.md).
- Die Phasen-Skills liegen in `.claude/skills/`. Ergebnisse gehören nach `docs/project/`.
- Neue Branches nur zweistufig, z. B. `feat/editor-werkzeuge`, Änderungen per Pull Request nach `main`. Hook einmal je Klon aktivieren: `tools/git_hooks_einrichten.bat`.

## Clean-Room-Grenzen

- Erlaubte Quellen: sichtbare Oberfläche des Referenzprodukts, offizielle Dokumentation, vom Nutzer freigegebene Beobachtung.
- Vor jeder Beobachtung am laufenden Referenzprodukt den Nutzer fragen.
- Kein Dekompilieren, Disassemblieren oder Entpacken. Kein Umgehen von Lizenzprüfungen.
- Keine Übernahme von Name, Logo, Icons, Stempeln, Texten, Handbuch-Inhalten oder anderen Assets. Dateiformat the reference product's own file format, Namen von Einstellungsschlüsseln und Befehlszeilenoptionen werden nicht übernommen.
- Quellen nur in eigenen Worten wiedergeben. Das Handbuch kommt nicht ins Repository.
- Belege aus der Beobachtung (Bildschirmfotos, Testaufnahmen) bleiben lokal und werden nicht committet, siehe `.gitignore`. Nur die Belegliste in Textform gehört ins Repository.
- Keine persönlichen Daten, Tokens oder Passwörter committen.

## Umfang

Alle Funktionen des Referenzprodukts außer:

- Social-Media-Anbindungen und -Freigaben
- Videofunktionen (Aufnahme, Bearbeitung, Export)
- Einstellungsdialog
- Quick-Capture-Menü

Details, Prioritäten und offene Fragen: [scope.md](docs/project/scope.md), [feature-inventory.md](docs/project/feature-inventory.md), [open-questions.md](docs/project/open-questions.md).
