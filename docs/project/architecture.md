# Architektur ScreenCraft 0.1.0

Stand: 2026-11-30. Phase 5 (`architecture-mapper`). Grundlage ist [specification.md](specification.md).

## Anforderungen an die Architektur

| Bereich | Anforderung |
|---|---|
| Plattform | Windows 11 x64, eine EXE ohne Installation, keine Administratorrechte |
| Leistung | Aufnahmemodus innerhalb von 0,5 s sichtbar; Editor bleibt bei Bildern bis 4K flüssig |
| Offline | Keine Netzwerkzugriffe. Keine Telemetrie, keine Update-Prüfung |
| Datenschutz | Bilder verlassen den Rechner nur durch Aktionen des Nutzers (Kopieren, Speichern) |
| Zuverlässigkeit | Keine Panics in normalen Abläufen; Fehler erscheinen als Meldung im Hauptfenster |
| Daten | Dateien in der Ablage gehören dem Nutzer. Löschen nur in den Papierkorb |

## Module

```text
ScreenCraft/
├── crates/sc-core      Domäne, unabhängig von UI und Windows-API
│   ├── config          Konfiguration lesen, prüfen, Standarddatei schreiben
│   ├── geometry        Rechtecke, Normalisieren, Begrenzen
│   ├── naming          Dateinamen nach Schema, Kollisionen
│   ├── document        Annotationen, Bearbeitungsstand, Zuschneiden
│   ├── history         Rückgängig und Wiederholen
│   ├── render          Annotationen in ein Bild rastern (tiny-skia, ab_glyph)
│   ├── export          Formate schreiben
│   ├── workspace       Ablage lesen, Aufräumen, Import
│   ├── stitch          Bilder aneinanderfügen
│   ├── qr              QR-Code lesen
│   └── htmldoc         HTML-Dokument aus Bildern
├── crates/sc-platform  Windows-spezifisch (windows-Crate)
│   ├── capture         Bildschirme auflisten, Rechteck aufnehmen, Mauszeiger
│   ├── windows_list    sichtbare Fenster in Z-Reihenfolge
│   └── instance        Einzelinstanz und Signal an die erste Instanz
└── apps/screencraft    Oberfläche (eframe/egui)
    ├── main            Start, Einzelinstanz, Fenster
    ├── app             Zustand, Ereignisschleife, Aktionen
    ├── tray, hotkeys   Infobereich und Tastenkürzel
    ├── overlay         Aufnahmemodus
    ├── workspace_ui    Hauptfenster
    └── editor_ui       Editor
```

Abhängigkeiten zeigen nur nach unten: `apps/screencraft` → `sc-platform`, `sc-core`. `sc-core` kennt weder egui noch die Windows-API und ist damit vollständig per Unit-Test prüfbar.

## Datenfluss einer Aufnahme

1. Tastenkürzel oder Schaltfläche löst eine Aktion aus (`app`).
2. `sc-platform::capture` nimmt den Bildschirm unter dem Mauszeiger auf, `windows_list` liefert die Fensterrahmen.
3. `overlay` zeigt das Bild, der Nutzer wählt ein Rechteck.
4. `sc-core::geometry` begrenzt das Rechteck, das Teilbild wird ausgeschnitten.
5. `sc-core::naming` vergibt den Namen, `export` schreibt PNG, `workspace` räumt auf.
6. `arboard` legt das Bild in die Zwischenablage, das Hauptfenster zeigt es.

## Datenhaltung

- Konfiguration: `%APPDATA%\ScreenCraft\config.toml`.
- Aufnahmen: Ablageordner, normale Bilddateien.
- Bearbeitungsstand: `<Ablage>\.screencraft\<Name>.orig.png` und `<Name>.json` (Version, Bildmaße, Objektliste). Eigenes, offenes Format, nicht kompatibel mit dem Referenzprodukt.
- Keine Datenbank. Für 0.1.0 reicht das Dateisystem; SQLite wäre erst bei Suche über Metadaten nötig.

## Abhängigkeiten

| Crate | Zweck | Lizenz |
|---|---|---|
| eframe / egui | Oberfläche | MIT OR Apache-2.0 |
| windows | Windows-API für Aufnahme, Fenster, Einzelinstanz | MIT OR Apache-2.0 |
| tray-icon | Symbol im Infobereich | MIT OR Apache-2.0 |
| global-hotkey | Tastenkürzel | MIT OR Apache-2.0 |
| arboard | Zwischenablage | MIT OR Apache-2.0 |
| image | Bildformate | MIT OR Apache-2.0 |
| tiny-skia | Rastern von Formen | BSD-3-Clause |
| ab_glyph | Text rastern mit Systemschrift | Apache-2.0 |
| rqrr | QR-Code lesen | MIT OR Apache-2.0 |
| serde, serde_json, toml | Konfiguration, Bearbeitungsstand | MIT OR Apache-2.0 |
| trash | Papierkorb | MIT |
| rfd | Dateidialog | MIT |
| chrono | Zeitstempel | MIT OR Apache-2.0 |
| dirs, open | Standardordner, Öffnen mit Standardprogramm | MIT OR Apache-2.0 / MIT |

Die endgültige Liste mit allen transitiven Abhängigkeiten erzeugt Phase 9 aus `cargo metadata` (siehe `docs/release/`). Schriften werden nicht mitgeliefert: der Editor nutzt die Windows-Systemschrift Segoe UI zur Laufzeit.

## Bedrohungsmodell

| Risiko | Maßnahme |
|---|---|
| Sensible Bildschirminhalte in Aufnahmen | Nur lokal, kein Netzwerk; Weichzeichnen im Editor |
| Versehentliches Löschen | Nur Papierkorb, Aufräumen standardmäßig aus, nur eigene Dateien nach Namensschema |
| Überschreiben beim Umbenennen | Zieldatei darf nicht existieren |
| Manipulierte `config.toml` | Nur Werte, keine Befehle; ungültige Werte fallen auf Standard zurück |
| QR-Inhalt mit Link | Öffnen nur nach Bestätigung, nur http und https |

## Entscheidungen

### ADR-01 egui/eframe als Oberfläche
Reines Rust, ein Binärprogramm, Viewports für Hauptfenster, Editor und Aufnahmemodus. Nachteil: kein natives Windows-Aussehen. Ausreichend für 0.1.0.

### ADR-02 Aufnahme über GDI statt eines Aufnahme-Crates
`BitBlt` mit `CAPTUREBLT` über die windows-Crate ist stabil, braucht keine weiteren Abhängigkeiten und liefert physische Pixel. HDR und geschützte Inhalte werden damit nicht korrekt erfasst; das ist für 0.1.0 akzeptiert (C-15 nicht im Umfang).

### ADR-03 Ein Renderer für Anzeige und Export
`sc-core::render` erzeugt das fertige Bild. Der Editor zeigt dieses Bild als Textur und zeichnet nur Auswahlrahmen selbst. So sehen Anzeige und gespeicherte Datei gleich aus.

### ADR-04 GNU-Toolchain
Auf dem Build-Rechner fehlen die MSVC-C++-Werkzeuge. Die Toolchain `stable-x86_64-pc-windows-gnu` bringt einen eigenen Linker mit. Festgelegt in `rust-toolchain.toml`.

### ADR-05 Aufnahmemodus nur auf dem Bildschirm unter dem Mauszeiger
Ein Overlay je Aufnahme auf genau einem Bildschirm vermeidet Probleme mit gemischten Skalierungen. Bereichsauswahl über Bildschirmgrenzen folgt später.

### ADR-06 Ersatz-Crates für `windows-link` und `webbrowser`
`windows-link` und `webbrowser` binden Windows-Bibliotheken per `raw-dylib`. Auf der GNU-Toolchain braucht das `dlltool` samt Assembler, der auf dem Build-Rechner fehlt. Eine MinGW-Installation wurde nicht vorgenommen. `vendor/windows-link` bindet stattdessen gegen die fertige Importbibliothek aus `windows_x86_64_gnu 0.52.6`. `vendor/webbrowser` öffnet http(s)-Adressen über den Explorer. Eingebunden über `[patch.crates-io]`. Fallen beide Gründe weg (MSVC-Toolchain oder vollständiges MinGW), können die Ersatz-Crates entfallen.

### ADR-07 Fenster bleiben bestehen
Hauptfenster und Auswahlfenster werden einmal angelegt und danach nur verborgen bzw. aus dem Bildschirm geschoben. Ein neues Fenster samt Grafikkontext kostete 350–450 ms je Aufnahme. Außerdem zeichnete egui ein Fenster nicht, das im selben Ablauf neu eingeblendet wurde. Messwerte: [performance.md](performance.md).

### ADR-08 Eigenes Designsystem
Dunkles Thema mit Indigo-Cyan-Akzent, Windows-Systemschrift Segoe UI zur Laufzeit, eigene Vektorsymbole im Code (`apps/screencraft/src/icons.rs`), dunkle Windows-11-Titelleiste über DWM. Keine Grafiken oder Texte des Referenzprodukts.
