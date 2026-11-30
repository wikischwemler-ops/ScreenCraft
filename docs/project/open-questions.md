# Open Questions

Stand: 2026-11-30. Unbekanntes bleibt hier offen und wird nicht als Anforderung übernommen.

## Vor Phase 3 zu entscheiden

### OQ-01: Ist die Beobachtung am Programm von der Lizenz gedeckt? (entschieden)

- **Beleg:** Lizenz IV.A verbietet ohne schriftliche Erlaubnis von the vendor Disassemblieren und Dekompilieren, aber auch den Versuch „in any manner“, Quellcode oder „underlying algorithms“ zu rekonstruieren oder zu entdecken. Ein ausdrückliches Verbot, ein ähnliches Produkt zu bauen oder das Programm zu beobachten, enthält der Text nicht. Lizenz VI beendet die Lizenz bei einem Verstoß sofort und verlangt die Vernichtung der Software. Es gilt französisches Recht (X), Gerichtsstand ist Toulouse (XI).
- **Ungeklärt:** Ob normales Bedienen und Dokumentieren des sichtbaren Verhaltens mit dem Ziel eines Nachbaus darunterfällt.
- **Hinweis, keine Rechtsberatung:** EU-Softwarerichtlinie 2009/24/EG Art. 5 Abs. 3 und Art. 8 erlauben rechtmäßigen Nutzern nach meinem Verständnis, die Funktion eines Programms im Rahmen der erlaubten Nutzung zu beobachten und zu testen, und gegenteilige Vertragsklauseln sind unwirksam. Das ist nicht für diesen Fall geprüft.
- **Entscheidung des Nutzers (2026-11-04):** Beobachtung freigegeben. Die rechtliche Frage selbst bleibt ungeprüft. Es gilt nur Bedienen und Dokumentieren des sichtbaren Verhaltens, ohne Eingriff in das Programm.

### OQ-02: Wird der Nachbau veröffentlicht oder nur privat genutzt?

- **Warum wichtig:** Rechtliches Risiko, Lizenzwahl, Codec-Fragen und Tiefe von Phase 9 hängen davon ab. Bei Veröffentlichung ist eine rechtliche Prüfung nach Regel 23 sinnvoll.

### OQ-03: Ist der P0-Umfang als erster Durchlauf freigegeben?

- **Vorschlag:** Bildaufnahme, Hauptfenster, Editor-Kernwerkzeuge, PNG und JPEG. OCR und Scroll-Aufnahme folgen in späteren Durchläufen.
- **Vorgabe (2026-11-30):** Alle Funktionen außer Social Media, Video, Einstellungsdialog und Quick-Capture-Menü. Damit steht das Gesamtziel fest, die Reihenfolge noch nicht.

### OQ-04: Wie soll der Nachbau heißen?

- **Bedingung:** Der Name muss klar eigenständig sein. Eine Markenprüfung steht vor einer Veröffentlichung noch aus.
- **Entscheidung des Nutzers (2026-11-30):** ScreenCraft.
- **Offen:** Marken- und Namensprüfung vor einer Veröffentlichung, etwa bei DPMA und EUIPO sowie per Websuche. Bisher ungeprüft.

### OQ-05: Gilt Imgur als Social Media?

- **Stand:** Vorläufig ausgeschlossen. YouTube entfällt bereits mit dem Video-Ausschluss. Imgur steht in den Herstellerangaben als Freigabeziel für Bilder und hat Community-Funktionen.

### OQ-06: Welche Konten und Testdaten stehen zur Verfügung?

- **Warum wichtig:** Für S-02 bis S-05 braucht es eigene Testkonten. Beobachtung darf nur mit unkritischen Testinhalten stattfinden, nicht mit privaten Dateien.

## Fachliche Fragen

### OQ-07: Sollen vorhandene the reference product's own file format-Dateien lesbar sein?

- **Stand:** Ausgeschlossen. Das Format ist nicht dokumentiert, und Lizenz IV.A könnte auch dessen Analyse berühren. Wer alte Aufnahmen behalten will, nutzt die exportierten Bilder.

### OQ-08: Nur x64 oder auch ARM64?

- **Stand:** Das Referenzprodukt unterstützt beides (H§3). Vorschlag: x64 zuerst, weil der Testrechner laut `PROCESSOR_ARCHITECTURE` AMD64 ist.

### OQ-09: Welche Version ist die Referenz?

- **Beleg:** Installiert ist 2.2.13.0, aktuell 2.4.0.0. Das Handbuch nennt 2026, beschreibt aber teils älteres Verhalten: Aufnahme über AVI (seit 2.3.8.0 MP4), Scroll-Aufnahme (in 2.4.0.0 ersetzt), Untertitel (in 2.3.8.0 geändert).
- **Vorschlag:** Beobachtbare Referenz bleibt die installierte Version, damit kein Update nötig wird. Neuere Funktionen gelten als dokumentiert, nicht beobachtet.

### OQ-10: Ist die lokale Installation FREE oder PRO?

- **Warum wichtig:** PRO-Funktionen können ohne Lizenz nur aus der Dokumentation beschrieben werden. Die Sperre wird nicht umgangen.

### OQ-11: Welche der 143 Freigabeziele gibt es?

- **Stand:** Die Funktionsseite nennt 143 Dienste, öffentlich benannt sind nur rund ein Dutzend. Die Liste kann erst an der Einstellungsseite des Programms geprüft werden (nach OQ-01). Falls dort Social-Media-Ziele auftauchen, bleiben sie ausgeschlossen.

### OQ-12: Wird Betrieb ohne Installation gebraucht?

- **Widerspruch:** Die Funktionsseite bietet ihn an. Release 2.3.0.0 sagt, der portable Modus entfalle. Release 2.4.0.0 nennt wieder eigenständige EXE-, ZIP- und MSI-Ausgaben.

### OQ-13: Wie gehen wir mit Online-KI und Übersetzung um?

- **Stand:** C-12 und E-25 senden Bilder oder Text an fremde Dienste. Vorschlag: nur nach ausdrücklicher Einwilligung im Programm und erst ab P2; Anbieter noch offen.

### OQ-14: Standardbelegung der Tasten übernehmen?

- **Stand:** Ob `Druck` wie im Referenzprodukt Standard wird, entscheidet Phase 4. Beide Programme könnten sonst gleichzeitig um dieselbe Taste konkurrieren. Ob Kürzel änderbar sind, hängt von OQ-18 ab.

### OQ-18: Wie werden Grundwerte ohne Einstellungsdialog festgelegt?

- **Hintergrund:** Der Einstellungsdialog des Referenzprodukts ist ausgeschlossen (X-09). Einige Grundwerte braucht der Nachbau trotzdem: Tastenkürzel (B-02), Speicherordner und Dateiname (B-05), automatisches Aufräumen (W-06), Mauszeiger in der Aufnahme (C-05).
- **Möglichkeiten:**
  1. Feste Standardwerte, nicht änderbar.
  2. Eine eigene minimale Konfiguration, zum Beispiel eine Textdatei oder ein sehr kleiner eigener Dialog, nicht nach dem Vorbild des Referenzprodukts.
  3. Gar nicht einstellbar, und Funktionen, die nur über Einstellungen wirken, entfallen.
- **Mitzuklären:** Ob Administratorrichtlinien (B-10) unter den Einstellungs-Ausschluss fallen.
- **Entscheidung:** offen, der Nutzer wird gefragt.

### OQ-19: Was genau ist das Quick-Capture-Menü?

- **Stand:** Der Begriff kommt in den ausgewerteten Quellen nicht vor. Mögliche Bedeutungen: das Kontextmenü im Infobereich (B-01), die Auswahlliste neben der Aufnahmeschaltfläche im Hauptfenster, oder ein Schnellmenü, das neuere Versionen nach einer Aufnahme zeigen.
- **Vorläufig:** Ausgeschlossen ist nur ein eigenes Menü zur schnellen Wahl der Aufnahmeart. Aufnahme per Tastenkürzel (C-01 bis C-04) bleibt im Umfang. Das Infobereich-Symbol (B-01) bleibt, bis der Nutzer anders entscheidet.

## Nachrangig

- **OQ-15:** Windows-Besonderheiten (Fenster mit erhöhten Rechten, Bildschirmskalierung, mehrere Monitore) sind kaum dokumentiert und brauchen Beobachtung oder eigene Tests.
- **OQ-16:** Die FREE/PRO-Vergleichsseite des Herstellers wurde nicht gefunden. PRO-Angaben stammen aus Preisseite und Handbuch.
- **OQ-17:** Die normale Einstellungsoberfläche und die Menüs sind nur teilweise dokumentiert. Die Abbildungen des Handbuchs wurden nicht ausgewertet.

## Entscheidungen vom 2026-11-30

Der Nutzer hat am 2026-11-30 verlangt, ohne weitere Rückfragen bis zum fertigen Release weiterzuarbeiten. Die folgenden Punkte wurden deshalb im Rahmen dieser Vorgabe entschieden. Sie lassen sich in späteren Versionen ändern.

| Frage | Entscheidung | Begründung |
|---|---|---|
| OQ-02 | Vorerst privat. Das GitHub-Repository bleibt privat. | Veröffentlichung nur auf ausdrücklichen Wunsch |
| OQ-03 | Version 0.1.0 umfasst P0 und ausgewählte P1-Funktionen, siehe [specification.md](specification.md). Alles Weitere folgt in späteren Versionen. | Lieferbar in einem Durchgang |
| OQ-05 | Imgur bleibt ausgeschlossen. | Plattform mit Community-Funktionen, Nähe zu Social Media |
| OQ-06 | Keine Cloud-Ziele in 0.1.0, also keine Testkonten nötig. | — |
| OQ-08 | Nur x64. | Testrechner ist x64 |
| OQ-09 | Referenz ist die installierte Version 2.2.13.0 plus Dokumentation. | Kein Update nötig |
| OQ-12 | Auslieferung als einzelne EXE in einem ZIP, ohne Installation. | Einfachste Verteilung |
| OQ-13 | Keine Online-KI und keine Übersetzung in 0.1.0. | Datenschutz, kein Anbieter gewählt |
| OQ-14 | Eigene Standardkürzel mit Strg+Alt statt der Druck-Taste, damit ScreenCraft neben dem Referenzprodukt läuft. | Kein Konflikt |
| OQ-18 | Eigene minimale Konfiguration als Textdatei `%APPDATA%\ScreenCraft\config.toml`, ohne Dialog. Fehlt sie, gelten Standardwerte, und ScreenCraft legt sie mit Kommentaren an. Administratorrichtlinien entfallen. | Einstellungsdialog ist ausgeschlossen, Grundwerte bleiben trotzdem anpassbar |
| OQ-19 | Das Menü im Infobereich enthält nur „Hauptfenster öffnen“ und „Beenden“, keine Aufnahmearten. Aufnahmen laufen über Tastenkürzel und die Schaltflächen im Hauptfenster. | Quick-Capture-Menü ist ausgeschlossen |
