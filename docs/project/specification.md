# Spezifikation ScreenCraft 0.1.0

Stand: 2026-11-30. Phase 4 (`specification-builder`).

Jede Anforderung verweist auf Funktionen aus [feature-inventory.md](feature-inventory.md), auf Belege aus [evidence-ledger.md](evidence-ledger.md) oder auf eine Produktentscheidung aus [open-questions.md](open-questions.md). **Sicherheit** sagt, wie gut das Referenzverhalten belegt ist: beobachtet, dokumentiert oder Produktentscheidung (PE). Wo ScreenCraft bewusst abweicht, steht das unter **Abweichung**.

## Begriffe

- **Ablage:** Ordner, in dem ScreenCraft Aufnahmen speichert. Standard `Bilder\ScreenCraft`.
- **Aufnahmemodus:** Vollbild-Ebene über dem eingefrorenen Bildschirm, in der Bereich, Fenster oder Bildschirm gewählt werden.
- **Bearbeitungsstand:** Datei mit Originalbild und Annotationen, damit diese später änderbar bleiben.

## Grundbetrieb

### REQ-01 Hintergrundbetrieb mit Symbol im Infobereich
- Bezug: B-01, B-04, OQ-19. Sicherheit: dokumentiert.
- Abweichung: Das Menü enthält keine Aufnahmearten (Quick-Capture-Menü ausgeschlossen).
- Given ScreenCraft läuft
  When der Nutzer links auf das Symbol im Infobereich klickt
  Then öffnet sich das Hauptfenster.
- Given ScreenCraft läuft
  When der Nutzer rechts auf das Symbol klickt
  Then erscheint ein Menü mit genau „Hauptfenster öffnen“ und „Beenden“.
- Given das Hauptfenster ist offen
  When der Nutzer es schließt
  Then läuft ScreenCraft im Hintergrund weiter und die Tastenkürzel bleiben aktiv.
- Given ScreenCraft läuft schon
  When es ein zweites Mal gestartet wird
  Then beendet sich die zweite Instanz und die erste zeigt ihr Hauptfenster.
- ScreenCraft braucht keine Administratorrechte.

### REQ-02 Globale Tastenkürzel
- Bezug: B-02, OQ-14, OQ-18. Sicherheit: dokumentiert; Belegung ist PE.
- Standard: Strg+Alt+S Bereich, Strg+Alt+F Vollbild, Strg+Alt+R letzter Bereich, Strg+Alt+W Hauptfenster.
- Given ScreenCraft läuft und ein beliebiges Programm hat den Fokus
  When der Nutzer ein konfiguriertes Kürzel drückt
  Then startet die zugehörige Aktion.
- Given ein Kürzel ist schon von einem anderen Programm belegt
  When ScreenCraft startet
  Then meldet das Hauptfenster das betroffene Kürzel, und die übrigen Kürzel funktionieren.

### REQ-03 Konfigurationsdatei statt Einstellungsdialog
- Bezug: OQ-18, X-09. Sicherheit: PE.
- Given es gibt keine `config.toml`
  When ScreenCraft startet
  Then legt es `%APPDATA%\ScreenCraft\config.toml` mit allen Standardwerten und erklärenden Kommentaren an.
- Given die Datei enthält einen ungültigen Wert
  When ScreenCraft startet
  Then nutzt es für diesen Wert den Standard und zeigt im Hauptfenster einen Hinweis mit dem Fehler.
- Einstellbar: Ablageordner, Tastenkürzel, Mauszeiger in Aufnahmen, Hauptfenster nach Aufnahme zeigen, Anzahl zu behaltender Aufnahmen, JPEG-Qualität, Verzögerung in Sekunden.

## Aufnahme

### REQ-04 Bereich aufnehmen
- Bezug: C-01, C-02, C-16, OBS-01, OBS-02. Sicherheit: beobachtet.
- Given der Nutzer startet eine Bereichsaufnahme
  When der Aufnahmemodus erscheint
  Then zeigt er den eingefrorenen, abgedunkelten Bildschirm unter dem Mauszeiger, ein Fadenkreuz, eine Lupe mit Koordinaten und Maßen und einen kurzen Hilfetext.
- Given der Aufnahmemodus ist aktiv
  When der Nutzer einen Rahmen zieht und loslässt
  Then wird genau dieser Bereich in physischen Pixeln aufgenommen, und der Modus endet.
- Given der Aufnahmemodus ist aktiv
  When der Nutzer Esc drückt oder rechts klickt
  Then endet der Modus ohne Aufnahme.
- Given ein Rahmen ist kleiner als 2 × 2 Pixel
  When der Nutzer loslässt
  Then gilt das als Klick (REQ-05).
- Abweichung: Aufnahmen über mehrere Bildschirme hinweg gibt es in 0.1.0 nicht.

### REQ-05 Fenster oder Bildschirm per Klick
- Bezug: C-01. Sicherheit: dokumentiert.
- Given der Aufnahmemodus ist aktiv
  When der Mauszeiger über einem sichtbaren Fenster steht
  Then wird dessen Rahmen hervorgehoben.
- Given ein Fenster ist hervorgehoben
  When der Nutzer klickt
  Then wird der sichtbare Teil dieses Fensters aufgenommen.
- Given unter dem Mauszeiger liegt kein Fenster, nur der Desktop
  When der Nutzer klickt
  Then wird der ganze Bildschirm aufgenommen.

### REQ-06 Vollbild
- Bezug: C-03. Sicherheit: dokumentiert.
- Given ScreenCraft läuft
  When der Nutzer die Vollbildaufnahme auslöst
  Then wird ohne Aufnahmemodus der ganze Bildschirm unter dem Mauszeiger aufgenommen.

### REQ-07 Letzten Bereich wiederholen
- Bezug: C-04. Sicherheit: dokumentiert.
- Given es gab in dieser Sitzung schon eine Bereichs- oder Fensteraufnahme
  When der Nutzer „letzter Bereich“ auslöst
  Then wird dasselbe Rechteck in Bildschirmkoordinaten ohne Aufnahmemodus erneut aufgenommen.
- Given es gab noch keine
  When der Nutzer „letzter Bereich“ auslöst
  Then startet stattdessen eine normale Bereichsaufnahme.

### REQ-08 Verzögerte Aufnahme
- Bezug: C-06. Sicherheit: dokumentiert.
- Given das Hauptfenster ist offen
  When der Nutzer „Bereich mit Verzögerung“ wählt
  Then schließt sich das Hauptfenster, und nach der konfigurierten Zeit (Standard 3 s) startet die Bereichsaufnahme.

### REQ-09 Mauszeiger in der Aufnahme
- Bezug: C-05, OBS-01. Sicherheit: beobachtet.
- Given der Aufnahmemodus ist aktiv
  When der Nutzer M drückt
  Then wird umgeschaltet, ob der Mauszeiger mit aufgenommen wird. Der Startwert kommt aus der Konfiguration (Standard: aus).

### REQ-10 Nach der Aufnahme
- Bezug: B-05, C-08, OBS-03, OBS-04. Sicherheit: beobachtet.
- Abweichung: eigenes Namensschema `ScreenCraft_JJJJ-MM-TT_hh-mm-ss.png`, bei Gleichstand mit Zähler.
- Given eine Aufnahme ist abgeschlossen
  Then liegt sie als PNG in der Ablage, das Bild ist in der Zwischenablage, und das Hauptfenster erscheint mit der neuen Aufnahme ausgewählt (abschaltbar).

### REQ-11 Farbwähler
- Bezug: C-10. Sicherheit: dokumentiert.
- Given der Aufnahmemodus ist aktiv
  When der Nutzer C drückt
  Then kommt die Farbe des Pixels unter dem Mauszeiger als `#RRGGBB` in die Zwischenablage, und der Modus endet ohne Bildaufnahme.

## Hauptfenster

### REQ-12 Aufnahmen anzeigen und verwalten
- Bezug: W-01, W-02, W-04, W-05, W-09. Sicherheit: dokumentiert.
- Given die Ablage enthält Bilder
  When das Hauptfenster offen ist
  Then zeigt es Vorschaubilder mit Dateinamen, neueste zuerst.
- Given der Nutzer tippt in das Filterfeld
  Then werden nur Aufnahmen angezeigt, deren Name den Text enthält, ohne Rücksicht auf Groß- und Kleinschreibung.
- Für die ausgewählten Aufnahmen gibt es: Bearbeiten (auch Doppelklick), Kopieren, Löschen in den Papierkorb (Entf), Umbenennen (F2), Speichern unter, Ordner öffnen, Öffnen mit Standardprogramm und Großansicht.
- Given der Nutzer benennt eine Datei auf einen vorhandenen Namen um
  Then wird nichts überschrieben, und es erscheint eine Fehlermeldung.

### REQ-13 Bilder hineinbringen
- Bezug: W-03. Sicherheit: dokumentiert.
- Abweichung: Herausziehen per Drag & Drop folgt in einer späteren Version. Bis dahin gibt es Kopieren und Ordner öffnen.
- Given die Zwischenablage enthält ein Bild
  When der Nutzer im Hauptfenster Strg+V drückt
  Then wird es als neue Aufnahme gespeichert.
- Given der Nutzer zieht Bilddateien in das Hauptfenster
  Then werden sie in die Ablage kopiert.

### REQ-14 Automatisches Aufräumen
- Bezug: W-06. Sicherheit: dokumentiert.
- Abweichung: Standard ist „alles behalten“ (Wert 0), damit nichts unerwartet gelöscht wird.
- Given `keep_last` ist größer als 0
  When eine neue Aufnahme gespeichert wird
  Then werden die ältesten ScreenCraft-Aufnahmen über dieser Anzahl in den Papierkorb verschoben. Andere Dateien bleiben unberührt.

### REQ-15 Bilder aneinanderfügen
- Bezug: W-10. Sicherheit: dokumentiert.
- Abweichung: Bilder unterschiedlicher Größe sind erlaubt und werden links oder oben bündig auf weißem Grund angeordnet.
- Given mindestens zwei Bilder sind ausgewählt
  When der Nutzer „Untereinander“ oder „Nebeneinander“ wählt
  Then entsteht ein neues Bild in der Ablage, die Quellen bleiben unverändert.

### REQ-16 QR-Code lesen
- Bezug: C-13. Sicherheit: dokumentiert.
- Abweichung: Gelesen wird aus einer ausgewählten Aufnahme, nicht in einem eigenen Aufnahmemodus.
- Given eine Aufnahme enthält einen QR-Code
  When der Nutzer „QR-Code lesen“ wählt
  Then wird der Inhalt angezeigt und in die Zwischenablage kopiert. Ist es eine http- oder https-Adresse, bietet ScreenCraft an, sie zu öffnen.
- Given kein QR-Code wird gefunden
  Then erscheint ein Hinweis.

### REQ-17 Dokument aus Bildern
- Bezug: D-01. Sicherheit: dokumentiert.
- Abweichung: 0.1.0 erzeugt nur HTML. PDF und DOCX folgen später.
- Given mehrere Bilder sind ausgewählt
  When der Nutzer „Dokument erzeugen“ wählt und einen Titel eingibt
  Then entsteht in der Ablage ein Ordner mit `index.html` und Kopien der Bilder in der gewählten Reihenfolge, je mit Dateiname als Überschrift.

## Editor

### REQ-18 Annotationswerkzeuge
- Bezug: E-02, E-03, E-04, E-05, E-09, E-10, OBS-06, OBS-07. Sicherheit: dokumentiert, teils beobachtet.
- Abweichung: eigene Gestaltung, keine Vorlagen-Auswahl, eigene Symbole.
- Werkzeuge: Auswahl, Pfeil, Linie, Rechteck, Ellipse, Text, Schrittnummer, Markierung, Weichzeichnen, Freihand.
- Given ein Zeichenwerkzeug ist gewählt
  When der Nutzer auf dem Bild zieht
  Then entsteht ein Objekt mit aktueller Farbe und Strichstärke.
- Given das Werkzeug Schrittnummer ist gewählt
  When der Nutzer mehrmals klickt
  Then entstehen Kreise mit fortlaufenden Nummern, beginnend bei 1 bzw. der nächsten freien Zahl.
- Given das Werkzeug Weichzeichnen ist gewählt
  When der Nutzer einen Bereich zieht
  Then wird dieser Bereich so stark verpixelt, dass Text darin unlesbar ist.
- Given das Werkzeug Text ist gewählt
  When der Nutzer klickt und tippt
  Then erscheint der Text an der Stelle, optional mit Hintergrundfläche.

### REQ-19 Objekte bearbeiten
- Bezug: E-01, E-08. Sicherheit: dokumentiert.
- Given das Auswahlwerkzeug ist aktiv
  When der Nutzer auf ein Objekt klickt
  Then ist es ausgewählt, lässt sich verschieben, mit Entf löschen und in Farbe und Strichstärke ändern.
- Given der Nutzer hat Änderungen gemacht
  When er Strg+Z bzw. Strg+Y drückt
  Then werden Änderungen schrittweise zurückgenommen bzw. wiederhergestellt.

### REQ-20 Zuschneiden
- Bezug: E-06. Sicherheit: dokumentiert.
- Given das Zuschneidewerkzeug ist gewählt
  When der Nutzer einen Rahmen zieht und bestätigt
  Then wird das Bild auf diesen Rahmen beschnitten, Objekte bleiben an ihrer Bildposition. Das ist rückgängig machbar.

### REQ-21 Speichern
- Bezug: E-07, E-01, X-07. Sicherheit: dokumentiert; Format ist PE.
- Given der Nutzer wählt „Speichern und kopieren“
  Then wird das Bild mit allen Objekten in die Originaldatei geschrieben, in die Zwischenablage kopiert, und der Editor schließt sich.
- Given ein Bild wurde mit ScreenCraft bearbeitet
  When es erneut im Editor geöffnet wird
  Then sind alle Objekte einzeln änderbar. Dazu liegen Originalbild und Objekte im Unterordner `.screencraft` der Ablage, als PNG und JSON.

### REQ-22 Speichern unter in anderen Formaten
- Bezug: W-05. Sicherheit: dokumentiert.
- Formate: PNG, JPEG, BMP, TIFF, WebP (verlustfrei). GIF, JPEG XL, PDF und DOCX folgen später.
- Given der Nutzer wählt „Speichern unter“ und ein Format
  Then wird eine Datei in diesem Format geschrieben, die sich wieder öffnen lässt und dieselben Maße hat.

## Nicht in 0.1.0

Scroll-Aufnahme (C-07), OCR (C-11, C-12), Browser-Erweiterung (C-14), HDR (C-15), Druck (C-17, E-19), Herausziehen per Drag & Drop, mehrere Ablagen (W-07, W-08), Stapelverarbeitung (W-11, W-12), Cloud-Abgleich (W-13), Lupe, Klammern, Stempel, Effekte, Wasserzeichen, Größe ändern, Ausschneiden (E-11 bis E-16, E-20 bis E-25), PDF- und DOCX-Dokumente (D-01, D-02), E-Mail und Dateiübertragung (S-02 bis S-07), Android (A-01), Befehlszeile (B-06), Mehrsprachigkeit (B-07), Autostart (B-03).

## Rückverfolgbarkeit

| Anforderung | Funktionen | Belege / Entscheidung | Test |
|---|---|---|---|
| REQ-01 | B-01, B-04 | DOC-H §6.1, OQ-19 | manuell T-01 |
| REQ-02 | B-02 | DOC-H §6.5, OQ-14 | `config` Unit-Tests, manuell T-02 |
| REQ-03 | — | OQ-18 | `config` Unit-Tests |
| REQ-04 | C-01, C-02, C-16 | OBS-01, OBS-02 | `geometry` Unit-Tests, manuell T-03 |
| REQ-05 | C-01 | DOC-H §7.1 | manuell T-04 |
| REQ-06 | C-03 | DOC-H §7.2 | manuell T-05 |
| REQ-07 | C-04 | DOC-H §7.3 | manuell T-06 |
| REQ-08 | C-06 | DOC-F | manuell T-07 |
| REQ-09 | C-05 | OBS-01, DOC-H §7.1 | manuell T-03 |
| REQ-10 | B-05, C-08 | OBS-03, OBS-04 | `naming` Unit-Tests, manuell T-03 |
| REQ-11 | C-10 | DOC-H §7.6 | `color` Unit-Test |
| REQ-12 | W-01, W-02, W-04, W-05, W-09 | DOC-H §10, §11 | `workspace` Unit-Tests |
| REQ-13 | W-03 | DOC-H §10.3, §11.1 | `workspace` Unit-Tests |
| REQ-14 | W-06 | DOC-H §10.4 | `workspace` Unit-Tests |
| REQ-15 | W-10 | DOC-H §11.1 | `stitch` Unit-Tests |
| REQ-16 | C-13 | DOC-H §7.8 | `qr` Unit-Test |
| REQ-17 | D-01 | DOC-H §14 | `document` Unit-Tests |
| REQ-18 | E-02 bis E-05, E-09, E-10 | DOC-H §12.2, OBS-06, OBS-07 | `render` Unit-Tests |
| REQ-19 | E-01, E-08 | DOC-H §12.1, §12.2 | `history` Unit-Tests |
| REQ-20 | E-06 | DOC-H §12.1 | `document` Unit-Tests |
| REQ-21 | E-07, E-01 | DOC-H §12.1, OQ-07 | `project` Unit-Tests |
| REQ-22 | W-05 | DOC-H §11.1 | `export` Unit-Tests |
