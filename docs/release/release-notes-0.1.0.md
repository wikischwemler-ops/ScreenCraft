# ScreenCraft 0.1.0

Erste Version. Windows 11, x64, eine EXE ohne Installation. Oberfläche auf Englisch.

## Enthalten

- **Aufnahme:** Bereich ziehen, Fenster oder Bildschirm per Klick, Vollbild, letzter Bereich, verzögerte Aufnahme. Im Aufnahmemodus gibt es Lupe mit Koordinaten und Farbwert, Mauszeiger ein/aus (M) und Farbwähler (C).
- **Nach der Aufnahme:** PNG in der Ablage, Bild in der Zwischenablage, Hauptfenster mit der neuen Aufnahme.
- **Hauptfenster:** Galerie nach Tagen gruppiert, Suche, Kartengröße, Mehrfachauswahl, schwebende Aktionsleiste, Kontextmenü, Drag & Drop hinein, Einfügen aus der Zwischenablage. Aktionen: Bearbeiten, Kopieren, Speichern unter (PNG, JPEG, BMP, TIFF, WebP), Umbenennen, Löschen in den Papierkorb, Vorschau, Öffnen mit, QR-Code lesen, untereinander oder nebeneinander zusammenfügen, HTML-Dokument erzeugen.
- **Editor:** Auswahl, Pfeil, Linie, Rechteck, Ellipse, Text, Schrittnummern, Markieren, Unkenntlich machen, Freihand, Zuschneiden. Dazu Farben und Stärke, Rückgängig/Wiederholen, Zoom, Speichern und Kopieren. Objekte bleiben beim erneuten Öffnen bearbeitbar.
- **Bedienung:** Symbol im Infobereich (Hauptfenster, Beenden), globale Tastenkürzel, Einzelinstanz, Konfiguration über `%APPDATA%\ScreenCraft\config.toml`.

## Bewusst nicht enthalten

Social-Media-Anbindungen, Videofunktionen, Einstellungsdialog und Quick-Capture-Menü (Vorgabe des Nutzers).

## Bekannte Lücken

- Scroll-Aufnahme, OCR, Druck, Cloud- und E-Mail-Weitergabe, mehrere Ablagen, PDF/DOCX-Dokumente, Android, Befehlszeile und weitere Sprachen folgen später, siehe `docs/project/specification.md`.
- Bereichsauswahl über mehrere Bildschirme hinweg ist nicht möglich.
- Herausziehen per Drag & Drop aus der Galerie fehlt; stattdessen gibt es Kopieren und Ordner öffnen.
- Gemischte Bildschirmskalierung ist nicht getestet.
- Die EXE ist nicht signiert. Windows SmartScreen kann beim ersten Start warnen.

## Messwerte

Siehe `docs/project/performance.md`: Start 194–367 ms, Tastenkürzel bis Auswahlrahmen 61–77 ms, UI-Rechenzeit beim Zeichnen unter 0,6 ms je Frame.

## Prüfung

- `cargo fmt --all -- --check`: ohne Abweichung
- `cargo clippy --workspace --all-targets -- -D warnings`: ohne Befund
- `cargo test --workspace`: 45 Tests bestanden
- Manuell im Release-Build: Bereich, Fenster/Bildschirm per Klick, Vollbild, letzter Bereich, Editor mit Pfeil, Rechteck, Schrittnummern, Unkenntlich, Speichern und Kopieren

## Build

Toolchain `stable-x86_64-pc-windows-gnu` (siehe `rust-toolchain.toml`), dann `cargo build --release`. Ergebnis: `target/release/ScreenCraft.exe`, etwa 8 MB.

## Lizenzen

ScreenCraft steht unter der MIT-Lizenz (`LICENSE`). Drittanbieter-Komponenten siehe `docs/release/third-party.md`. Alle sind freizügig lizenziert, eine steht unter MPL-2.0 und wird unverändert genutzt. Die eingebauten egui-Standardschriften stehen unter OFL-1.1 bzw. der Ubuntu-Font-Lizenz. Name, Logo, Symbole und Texte des Referenzprodukts werden nicht verwendet.
