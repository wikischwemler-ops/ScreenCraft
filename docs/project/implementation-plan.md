# Umsetzungsplan ScreenCraft 0.1.0

Stand: 2026-11-30. Phase 6 (`implementation-planner`). Grundlage: [specification.md](specification.md), [architecture.md](architecture.md).

Alle Pakete setzt eine Person nacheinander um, Integrationsverantwortung liegt beim Bearbeiter. Jedes Paket hat eigene Dateien und eigene Abnahmetests.

| Paket | Inhalt | Dateien | Anforderungen | Abnahme |
|---|---|---|---|---|
| WP-01 | Workspace, Toolchain, Lint-Einstellungen | `Cargo.toml`, `rust-toolchain.toml` | — | `cargo build` erfolgreich |
| WP-02 | Konfiguration | `crates/sc-core/src/config.rs` | REQ-02, REQ-03 | Tests: Standardwerte, Parsen, ungültige Werte, Tastenkürzel-Syntax |
| WP-03 | Geometrie, Namen | `geometry.rs`, `naming.rs` | REQ-04, REQ-10 | Tests: Normalisieren, Begrenzen, Namensschema, Kollision |
| WP-04 | Dokumentmodell, Verlauf, Zuschneiden, Bearbeitungsstand | `document.rs`, `history.rs` | REQ-19, REQ-20, REQ-21 | Tests: Rückgängig/Wiederholen, Zuschneiden verschiebt Objekte, JSON-Rundlauf |
| WP-05 | Renderer | `render.rs` | REQ-18 | Tests: jede Form verändert Pixel, Weichzeichnen zerstört Details, Text wird gezeichnet |
| WP-06 | Export, Ablage, Aufräumen, Import | `export.rs`, `workspace.rs` | REQ-12 bis REQ-14, REQ-22 | Tests: Formate rundlaufend, Sortierung, Filter, Aufräumen nur eigene Dateien, Umbenennen ohne Überschreiben |
| WP-07 | Aneinanderfügen, QR, HTML-Dokument | `stitch.rs`, `qr.rs`, `htmldoc.rs` | REQ-15 bis REQ-17 | Tests: Maße, QR mit erzeugtem Code, HTML enthält alle Bilder |
| WP-08 | Windows-Plattform | `crates/sc-platform/src/*` | REQ-01, REQ-04 bis REQ-07, REQ-09 | Test: Aufnahme des Hauptbildschirms hat dessen Maße |
| WP-09 | App-Gerüst: Infobereich, Kürzel, Einzelinstanz | `apps/screencraft/src/{main,app,tray,hotkeys}.rs` | REQ-01, REQ-02 | manuell T-01, T-02 |
| WP-10 | Aufnahmemodus | `overlay.rs` | REQ-04 bis REQ-11 | manuell T-03 bis T-07 |
| WP-11 | Hauptfenster | `workspace_ui.rs` | REQ-12 bis REQ-17 | manuell T-08 |
| WP-12 | Editor | `editor_ui.rs` | REQ-18 bis REQ-22 | manuell T-09 |
| WP-13 | Prüfung und Release | `docs/release/*`, `docs/project/compatibility-matrix.md` | alle | `cargo fmt`, `clippy -D warnings`, `cargo test`, Release-Build, Rauchtest |

Reihenfolge: WP-01 bis WP-08 ohne Oberfläche und testgetrieben, danach WP-09 bis WP-12, zuletzt WP-13.

## Manuelle Tests

| Test | Ablauf |
|---|---|
| T-01 | Programm starten, Symbol im Infobereich links und rechts anklicken, Hauptfenster schließen, zweite Instanz starten |
| T-02 | Jedes Standardkürzel aus einem anderen Programm heraus drücken |
| T-03 | Bereich ziehen, M umschalten, Esc testen; Datei, Zwischenablage und Hauptfenster prüfen |
| T-04 | Fenster per Klick, Desktop per Klick |
| T-05 | Vollbild per Kürzel |
| T-06 | Letzter Bereich vor und nach einer Bereichsaufnahme |
| T-07 | Verzögerte Aufnahme |
| T-08 | Hauptfenster: Filter, Umbenennen, Löschen, Speichern unter, Einfügen, Aneinanderfügen, QR, Dokument |
| T-09 | Editor: jedes Werkzeug, Auswahl, Löschen, Rückgängig, Zuschneiden, Speichern, erneut öffnen |
