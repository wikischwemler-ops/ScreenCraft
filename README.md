# ScreenCraft

Schnelle Bildschirmaufnahmen für Windows 11, in Rust: Bereich, Fenster oder Vollbild aufnehmen, im Editor beschriften, sortieren und weitergeben. Eine EXE ohne Installation, keine Netzwerkzugriffe, Oberfläche auf Englisch.

ScreenCraft ist ein Clean-Room-Nachbau aus sichtbarem Verhalten und offizieller Dokumentation eines Referenzprodukts. Es enthält keinen fremden Code und keine fremden Grafiken oder Texte.

## Funktionen

- **Aufnahme:** Bereich ziehen, Fenster oder Bildschirm per Klick, Vollbild, letzter Bereich, verzögerte Aufnahme. Dazu Lupe mit Koordinaten und Farbwert, Mauszeiger ein/aus (M) und Farbwähler (C).
- **Bibliothek:** Galerie nach Tagen gruppiert, Suche, Mehrfachauswahl und schwebende Aktionsleiste. Speichern als PNG, JPEG, BMP, TIFF oder WebP. Außerdem Umbenennen, Papierkorb, Vorschau, QR-Code lesen, Bilder zusammenfügen, HTML-Anleitung erzeugen, Bilder per Drag & Drop oder aus der Zwischenablage übernehmen.
- **Editor:** Pfeil, Linie, Rechteck, Ellipse, Text, Schrittnummern, Markieren, Unkenntlich machen, Freihand und Zuschneiden. Rückgängig/Wiederholen, Zoom, Speichern und Kopieren mit Strg+S. Objekte bleiben beim erneuten Öffnen bearbeitbar.
- **Flüssig:** Start in rund 0,2–0,4 s, vom Tastenkürzel bis zum Auswahlrahmen 61–77 ms. Speichern und Kopieren laufen im Hintergrund. Messwerte: [docs/project/performance.md](docs/project/performance.md).

Nicht enthalten, nach Vorgabe: Social Media, Video, Einstellungsdialog und Quick-Capture-Menü.

## Tastenkürzel

| Aktion | Standard |
|---|---|
| Bereich aufnehmen | Strg+Alt+S |
| Vollbild | Strg+Alt+F |
| Letzter Bereich | Strg+Alt+R |
| Hauptfenster | Strg+Alt+W |

Die Kürzel stehen in `%APPDATA%\ScreenCraft\config.toml`. ScreenCraft legt die Datei beim ersten Start mit Erklärungen an. Dort lassen sich auch Ablageordner, Mauszeiger, automatisches Aufräumen, JPEG-Qualität und Verzögerung einstellen.

## Bauen

Benötigt Rust über [rustup](https://rustup.rs) mit der Toolchain aus `rust-toolchain.toml` (`stable-x86_64-pc-windows-gnu`, siehe ADR-04 und ADR-06 in [docs/project/architecture.md](docs/project/architecture.md)).

```bat
cargo build --release
```

Ergebnis: `target\release\ScreenCraft.exe`.

Prüfungen vor einem Merge:

```bat
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Projektunterlagen

- [docs/project/scope.md](docs/project/scope.md), [feature-inventory.md](docs/project/feature-inventory.md), [open-questions.md](docs/project/open-questions.md): Umfang und Entscheidungen
- [specification.md](docs/project/specification.md), [architecture.md](docs/project/architecture.md), [implementation-plan.md](docs/project/implementation-plan.md): Spezifikation, Architektur, Plan
- [docs/release/](docs/release/): Release-Notizen und Drittanbieter-Lizenzen
- `.claude/skills/`: Skills für die einzelnen Phasen

## Einrichtung für Mitarbeit

Nach dem Klonen einmal die Branch-Prüfung aktivieren:

```bat
tools\git_hooks_einrichten.bat
```

Neue Branches heißen dann zweistufig, z. B. `feat/editor-werkzeuge`. Details: [docs/branch-naming-setup.md](docs/branch-naming-setup.md).

## Lizenz

MIT, siehe [LICENSE](LICENSE). Drittanbieter-Komponenten: [docs/release/third-party.md](docs/release/third-party.md).
