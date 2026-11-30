# Evidence Ledger

Stand: 2026-11-30. Phase 3 (`behavior-explorer`).

Diese Liste führt alle Belege, auf die sich Spezifikation und Tests stützen. Bildschirmfotos und Testaufnahmen bleiben lokal und kommen nicht ins Repository (siehe `.gitignore`).

## Umgebung

| Angabe | Wert |
|---|---|
| Referenzprodukt | Referenzprodukt 2.2.13.0 (installiert, Edition FREE oder PRO unbekannt, OQ-10) |
| Betriebssystem | Windows 11 Pro 10.0.26200, x64 |
| Bildschirme | 2 × 1920 × 1200, Skalierung 100 % |
| Testinhalt | Notepad-Fenster mit 21 Zeilen Platzhaltertext, keine privaten Daten |

## Dokumentierte Belege

Abgerufen am 2026-11-04. Kürzel wie in [feature-inventory.md](feature-inventory.md).

| ID | Quelle | Inhalt (eigene Worte) |
|---|---|---|
| DOC-H | Handbuch, Abschnitte 3–16 | Systemvoraussetzungen, Abläufe für Aufnahme, Hauptfenster, Editor, Dokumentgenerator, Weitergabe |
| DOC-F | Funktionsseite | Funktionsüberblick, Freigabeziele, Sprachen |
| DOC-P | Preisseite | Abgrenzung FREE/PRO, Systemvoraussetzungen |
| DOC-R | Release-Liste und Release-Seiten 2.2.8, 2.3.8.0, 2.4.0.0 | Neuere Funktionen und Änderungen |
| DOC-L | Lizenzvertrag | Nutzungsrechte und Verbote, Grundlage für OQ-01 |

## Beobachtungen

Am 2026-11-04 mit Freigabe des Nutzers (OQ-01). Die Sitzung wurde nach den ersten Schritten auf Wunsch des Nutzers beendet. Eine weitere Beobachtung fand nicht statt, weil der Nutzer am 2026-11-30 einen Abschluss ohne weitere Rückfragen verlangt hat. Alle übrigen Anforderungen stützen sich deshalb auf die Dokumentation.

| ID | Schritt | Sichtbares Ergebnis | Bezug |
|---|---|---|---|
| OBS-01 | Testfenster fokussieren, Aufnahmetaste drücken | Der Bildschirm unter dem Mauszeiger wird abgedunkelt eingefroren. Ein Fadenkreuz über die ganze Breite und Höhe folgt der Maus. Ein Hilfefeld oben rechts nennt Abbrechen, Hilfe ein/aus, Mauszeiger ein/aus und Zoom per Mausrad. Eine runde Lupe unten rechts zeigt Raster und Maße. | C-01, C-02, C-05, C-16 |
| OBS-02 | Rahmen von links oben nach rechts unten ziehen, loslassen | Der Aufnahmemodus endet sofort. Es erscheint kein Bestätigungsschritt. | C-01 |
| OBS-03 | Ablageordner prüfen | Eine PNG-Datei mit Datum und Uhrzeit im Namen liegt im Ablageordner, dazu ein verkleinertes Vorschaubild in einem Unterordner. Das Bild ist 414 × 193 Pixel groß, passend zur Auswahl, mit 96 DPI. | B-05, C-01 |
| OBS-04 | Zwischenablage prüfen | Die Zwischenablage enthält ein Bild. | C-08 |
| OBS-05 | Hauptfenster per Tastenkürzel öffnen | Das Fenster erscheint rechts unten über dem Infobereich und schließt sich wieder, sobald es den Fokus verliert. Weitere Details konnten nicht erfasst werden. | W-01 |
| OBS-06 | Testbild im Editor öffnen | Der Editor zeigt oben eine Leiste mit Aktionen (Speichern und Schließen, Speichern unter, Drucken, Eigenschaften, Kopieren, Rückgängig, Zuschneiden, Ausschneiden, Größe, Arbeitsfläche, Rahmen, KI, Weitergabe), links eine senkrechte Werkzeugleiste mit 13 Werkzeugen, unten Bildmaße und Zoomregler. | E-01, E-02, E-06, E-07 |
| OBS-07 | Pfeilwerkzeug wählen | Es öffnet sich eine Auswahl mit 8 Pfeilvorlagen in verschiedenen Farben und Formen. | E-02, E-17 |

## Nicht beobachtet

Alle übrigen Funktionen, insbesondere Fensterauswahl per Klick, Kontextmenüs, Filter, Dateiaktionen, Werkzeugoptionen, Rückgängig, Zuschneiden, Dokumentgenerator, OCR, QR-Code und Farbwähler. Für diese gilt nur der dokumentierte Stand mit der Sicherheit aus dem Funktionsinventar.
