# Project Scope

Stand: 2026-11-30. Phase 1–2 (`target-analyzer`). Umfang vom Nutzer am 2026-11-30 präzisiert. Die Prioritäten legen nur die Reihenfolge fest und sind ein Vorschlag (OQ-03).

- Reference product: Referenzprodukt von the vendor, lokal installiert in Version 2.2.13.0; aktuell laut Hersteller 2.4.0.0 (2026-11-03)
- Independent replacement name: ScreenCraft, vom Nutzer gewählt am 2026-11-30; Marken- und Namensprüfung offen (OQ-04). Name, Logo, Icons, Texte und Assets des Referenzprodukts werden nicht übernommen.
- Target OS: Windows 11. Andere Plattformen sind nicht verlangt. Prozessorarchitektur offen (OQ-08).
- Authorized reference materials: sichtbare Oberfläche, offizielle Dokumentation, vom Nutzer erlaubte Beobachtung
- Test accounts/data ownership: nur eigene Testdaten des Projekts; Cloud-Konten noch nicht festgelegt (OQ-06)
- Intended users: siehe unten

## Zugriffsart

Gemischt: offizielle Dokumentation plus sichtbare Oberfläche (Clean Room). Die Beobachtung hat der Nutzer am 2026-11-04 freigegeben (OQ-01). Ein erster Versuch wurde auf Wunsch des Nutzers abgebrochen. Seine Ansätze sind noch nicht als Belege erfasst, das Inventar beruht deshalb weiter auf der Dokumentation.

Am Installationsordner wurden nur die Dateiliste und die Versionsangabe von `Referenzprodukt.exe` gelesen. Die Dateiliste fließt nicht in Anforderungen ein. Dekompilieren, Disassemblieren, Entpacken und das Umgehen von Lizenzprüfungen sind ausgeschlossen.

## Nutzergruppen und Hauptabläufe

| Gruppe | Ziel |
|---|---|
| Einzelne Nutzer im Büro | Bildschirmausschnitt aufnehmen, markieren, einfügen |
| Technische Redaktion und Schulung | Bildfolgen zu Anleitungen zusammenstellen |
| Support und Entwicklung | Fehler mit Bildern nachvollziehbar melden |
| Administration (später) | Funktionen zentral vorgeben, sofern OQ-18 das zulässt |

Hauptabläufe:

1. Aufnahme per Taste, Datei landet automatisch in der Ablage und in der Zwischenablage.
2. Aufnahme im Editor öffnen, annotieren, speichern und kopieren.
3. Mehrere Aufnahmen zu einem Dokument zusammenstellen.
4. Aufnahme lokal speichern, per Drag & Drop weitergeben oder an ein Ziel senden.

## In scope

Vorgabe des Nutzers (2026-11-30): alle Funktionen von Referenzprodukt außer Social-Media-Anbindungen, Videofunktionen, dem Einstellungsdialog und dem Quick-Capture-Menü, auf legalem Weg nachgebaut. Alle Einträge in [feature-inventory.md](feature-inventory.md) ohne Priorität X gehören zum Umfang. Die Prioritäten legen nur die Reihenfolge fest.

Vorschlag für den ersten Durchlauf (P0, Freigabe offen: OQ-03):

- [ ] Immer verfügbar im Infobereich, mit globalen Tastenkürzeln / schnelle Aufnahme / P0 / H§6.1, H§6.5
- [ ] Aufnahme von Bereich, Fenster, Vollbild und letztem Bereich / genaues Bild ohne Nacharbeit / P0 / H§7.1–7.3, F
- [ ] Automatische Ablage und Zwischenablage / kein Dateiname nötig / P0 / H§6.2, H§7.5
- [ ] Hauptfenster mit Aufnahmeverlauf, Filter, Datei-Aktionen und Drag & Drop / Aufnahmen wiederfinden und weitergeben / P0 / H§10, H§11
- [ ] Vektor-Editor mit den Kernwerkzeugen / Aufnahmen erklären und Daten verbergen / P0 / H§12, F
- [ ] Bildexport PNG und JPEG / Ergebnis weiterverwenden / P0 / H§6.4, H§11.1
- [ ] Eigenes, offen dokumentiertes Projektformat für editierbare Bilder / Annotationen später ändern / P0, bewusste Produktentscheidung

Danach P1: Scroll-Aufnahme, mehrere Ablagen, Dokumentgenerator, OCR, QR-Code, Farbwähler, E-Mail und Dateiübertragung.
Danach P2: Android-Bildaufnahme, Cloud-Speicher, KI-Funktionen, Befehlszeile, Mehrsprachigkeit.

Wie Grundwerte wie Tastenkürzel und Speicherordner ohne Einstellungsdialog festgelegt werden, ist offen (OQ-18).

## Out of scope

- Alle Social-Media-Anbindungen und -Freigaben, zum Beispiel Facebook und Instagram. Einstufung von Imgur: OQ-05.
- Alle Videofunktionen: Bildschirmvideo, Ton und Webcam, Videobearbeitung, Videoexport, Untertitel, Videos von Android-Geräten. YouTube entfällt damit ebenfalls.
- Der Einstellungsdialog von Referenzprodukt samt Einstellungsexport. Ob Administratorrichtlinien darunterfallen, klärt OQ-18.
- Das Quick-Capture-Menü. Welches Oberflächenelement genau gemeint ist, klärt OQ-19.
- Name, Logo, Icons, Stempel, Handbuch- und Oberflächentexte des Referenzprodukts
- Dienste des Herstellers (Referenzprodukt Cloud, Lizenzaktivierung, automatische Updates, Nutzungsstatistik an den Hersteller)
- Freischaltlogik wie FREE/PRO, Branding in Exporten
- Lesen oder Schreiben des Dateiformats the reference product's own file format; das Innenleben ist nicht dokumentiert (OQ-07)
- Übernahme der Namen von Befehlszeilenoptionen, Einstellungsschlüsseln und Registry-Werten; eigene Benennung
- Plattformen außer Windows 11

## Constraints

- Regeln aus [implementation-rules.md](../implementation-rules.md), besonders 15–23.
- Nur beschriebene Funktion wird nachgebaut, nicht Text oder Gestaltung. Quellen werden in diesen Dokumenten nur in eigenen Worten wiedergegeben.
- Das Handbuch darf laut Lizenz V nicht vervielfältigt werden. Es kommt nicht ins Repository.
- `cargo` und `rustc` fehlen. Die Installation ist erst für die Umsetzung nötig und bleibt Entscheidung des Nutzers.
- Bibliotheken werden erst in Phase 5 gewählt und auf Lizenz geprüft. Die Herstellerliste ist dafür keine Vorgabe.

## Risks and open questions

| ID | Risiko | Auswirkung | Umgang |
|---|---|---|---|
| R-01 | Lizenz IV.A verbietet ohne schriftliche Erlaubnis jeden Versuch, Quellcode oder „underlying algorithms“ zu rekonstruieren oder zu entdecken. Ob reine Beobachtung darunterfällt, ist ungeklärt. | Bei Verstoß endet die Lizenz sofort (VI), es gilt französisches Recht, Gerichtsstand Toulouse. | OQ-01: Beobachtung vom Nutzer freigegeben, rechtlich ungeprüft |
| R-02 | Oberfläche und Abläufe können urheber- oder markenrechtlich relevant sein, wenn sie zu nah am Original liegen. | Rechtliches Risiko bei Veröffentlichung | eigene Gestaltung, OQ-02 |
| R-03 | Installierte Version ist älter als die aktuelle, und das Handbuch beschreibt teils ältere Stände. | Falsche Anforderungen | OQ-09, Quellen je Funktion angegeben |
| R-04 | PRO-Funktionen lassen sich ohne PRO-Lizenz nicht beobachten. | Nur dokumentierter Stand, geringere Sicherheit | OQ-10 |
| R-05 | Scroll-Aufnahme, automatisches Weichzeichnen und Windows-Aufnahme mit HDR sind technisch aufwendig. | Verzögerung | P1/P2, in Phase 5 prüfen |
| R-06 | 143 Freigabeziele sind genannt, aber nicht öffentlich aufgelistet. | Inventar unvollständig | OQ-11 |
| R-07 | Ohne Einstellungsdialog fehlen Wege, Grundwerte anzupassen. | Kollision von Tastenkürzeln, unpassender Speicherort | OQ-18, OQ-14 |

Offene Fragen stehen vollständig in [open-questions.md](open-questions.md).
