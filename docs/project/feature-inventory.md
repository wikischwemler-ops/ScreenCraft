# Feature Inventory

Stand: 2026-11-30. Umfang vom Nutzer präzisiert: Social Media, Video, Einstellungsdialog und Quick-Capture-Menü sind ausgeschlossen (X), alles andere gehört dazu. Prioritäten legen nur die Reihenfolge fest und sind ein Vorschlag (OQ-03). Alle Angaben sind in eigenen Worten wiedergegeben.

Alle Einträge sind **dokumentiert, nicht beobachtet**. Ein erster Beobachtungsversuch am 2026-11-04 wurde abgebrochen, seine Ansätze sind noch nicht als Belege erfasst. Menüs sind deshalb nur so weit erfasst, wie die Quellen sie beschreiben.

## Quellen

Abgerufen am 2026-11-04.

| Kürzel | Quelle |
|---|---|
| H§n | Offizielles Handbuch, Stand 2026, 76 Seiten, Abschnitt n: <https://www.screenpresso.com/docs/ScreenpressoHelp.pdf> |
| F | Funktionsseite: <https://www.screenpresso.com/features/> |
| P | Preisseite: <https://www.screenpresso.com/pricing/> |
| R240 | Release 2.4.0.0: <https://www.screenpresso.com/releases/screenpresso-2-4-0-0/> |
| R238 | Release 2.3.8.0: <https://www.screenpresso.com/releases/screenpresso-2-3-8-0/> |
| R228 | Release 2.2.8: <https://www.screenpresso.com/releases/screenpresso-2-2-8/> |
| RL | Release-Liste: <https://www.screenpresso.com/releases/> |
| L | Lizenz: <https://www.screenpresso.com/software-license-agreement/> |

## Legende

- **Priorität:** P0 unverzichtbar, P1 wichtig, P2 später, X ausgeschlossen
- **Plattform:** W11 = Windows 11; Zusätze nennen weitere Voraussetzungen
- **Sicherheit:** Hoch = mehrere oder aktuelle offizielle Quellen; Mittel = eine Quelle oder möglicherweise veraltet; Niedrig = widersprüchlich oder unvollständig
- **PRO:** laut Hersteller nur in der Bezahlversion (nur Angabe zum Referenzprodukt, keine Abstufung im Nachbau)

## Grundbetrieb

| ID | Funktion | Nutzerziel | Prio | Plattform | Beleg | Sicherheit |
|---|---|---|---|---|---|---|
| B-01 | Läuft im Hintergrund, Symbol im Infobereich, Linksklick öffnet Hauptfenster, Rechtsklick zeigt Aktionen; Abgrenzung zum Quick-Capture-Menü offen (OQ-19) | jederzeit bereit | P0 | W11 | H§6.1, F | Hoch |
| B-02 | Globale Tastenkürzel; ob änderbar, klärt OQ-18 | Aufnahme ohne Umweg | P0 | W11 | H§6.5, H§16 | Hoch |
| B-03 | Autostart mit Windows | sofort verfügbar | P1 | W11 | H§6.1 | Mittel |
| B-04 | Keine Administratorrechte nötig | Nutzung auf verwalteten PCs | P0 | W11 | H§3 | Mittel |
| B-05 | Automatische Dateiablage mit Dateiname aus Datum und Uhrzeit; ob Ordner und Name änderbar sind, klärt OQ-18 | kein Nachdenken über Speicherort | P0 | W11 | H§6.2, H§7.5 | Hoch |
| B-06 | Befehlszeile für Bildaufnahme mit Bereich und Zieldatei (Videoteile ausgeschlossen) | Automatisierung | P2 | W11 | H§4.2 | Mittel |
| B-07 | Mehrsprachige Oberfläche (Hersteller: 22 Sprachen) | Nutzung in der eigenen Sprache | P2 | W11 | F | Mittel |
| B-08 | Einstellungen exportieren und vorgeben | Einrichtung übertragen | X | W11 | H§4.4.2 | Mittel |
| B-09 | Betrieb ohne Installation | Nutzung ohne Setup | P2 | W11 | F, RL, R240 | Niedrig |
| B-10 | Richtlinien für Administratoren zum Abschalten von Funktionen; ob vom Einstellungs-Ausschluss erfasst, klärt OQ-18 | zentrale Vorgaben | P2 | W11 | H§4.4.3, P (PRO) | Mittel |

## Bildaufnahme

| ID | Funktion | Nutzerziel | Prio | Plattform | Beleg | Sicherheit |
|---|---|---|---|---|---|---|
| C-01 | Ein Aufnahmemodus für Bereich, Fenster, Fensterteil und Vollbild; Bildschirm wird eingefroren, erkannte Flächen werden hervorgehoben | ein Kürzel für alles | P0 | W11 | H§7.1, F | Hoch |
| C-02 | Lupe mit Maßangabe, Feinjustierung per Pfeiltasten, Zoom per Mausrad | pixelgenaue Auswahl | P0 | W11 | H§7.1, F | Hoch |
| C-03 | Vollbild direkt aufnehmen | schnelle Gesamtaufnahme | P0 | W11 | H§7.2 | Hoch |
| C-04 | Letzten Bereich wiederholen | gleiche Bildgrenzen | P0 | W11 | H§7.3 | Hoch |
| C-05 | Mauszeiger ein- und ausblenden | Zeiger zeigen oder verbergen | P0 | W11 | H§7.1, H§16, F | Hoch |
| C-06 | Verzögerte Aufnahme | Kontextmenüs erfassen | P1 | W11 | F | Mittel |
| C-07 | Scroll-Aufnahme mit Live-Vorschau, in jede Richtung, Abschluss oder Neustart | lange Inhalte in einem Bild | P1 | W11 | R240, H§7.4 (älter) | Hoch |
| C-08 | Ablauf nach der Aufnahme: optional skalieren, Effekte, Wasserzeichen; danach Ablage und Zwischenablage | gleichbleibende Ergebnisse | P1 | W11 | H§7.5 | Mittel |
| C-09 | Herkunft mitspeichern, etwa die URL der aufgenommenen Webseite; standardmäßig aus | Kontext bewahren | P2 | W11 | H§7.5, H§16 | Mittel |
| C-10 | Farbwähler, Wert in die Zwischenablage (PRO) | Farbe übernehmen | P1 | W11 | H§7.6, P | Hoch |
| C-11 | Text aus Bildschirmbereich per OCR, Sprache wählbar, Ergebnis bearbeiten und kopieren (PRO) | Text übernehmen | P1 | W11 | H§7.7, P, F | Hoch |
| C-12 | Übersetzung des OCR-Ergebnisses über Online-Dienst | fremde Texte verstehen | P2 | W11 + Internet | H§7.7 | Mittel |
| C-13 | QR- und Barcode lesen; URL öffnen oder Text kopieren (PRO) | Code ohne Handy lesen | P1 | W11 | H§7.8, F | Mittel |
| C-14 | Browser-Erweiterung für ganze Webseiten | Webseite vollständig erfassen | P2 | W11 + Chrome | H§7.4.1, F | Mittel |
| C-15 | Unterstützung für HDR-Bildschirme (PRO) | korrekte Farben | P2 | W11 | P, RL | Mittel |
| C-16 | Aufnahme nur des Bildschirms unter dem Mauszeiger, sonst über mehrere Bildschirme | Mehrschirmbetrieb | P1 | W11 | H§16 | Mittel |
| C-17 | Automatischer Druck nach Aufnahme, nur Zwischenablage ohne Datei | Sonderabläufe | P2 | W11 | H§16 | Mittel |

## Videoaufnahme und Video-Bearbeitung

Gesamter Abschnitt ausgeschlossen (Nutzervorgabe 2026-11-30, X-08). Die Einträge bleiben zur Nachverfolgung stehen.

| ID | Funktion | Nutzerziel | Prio | Plattform | Beleg | Sicherheit |
|---|---|---|---|---|---|---|
| V-01 | Bereich wählen, Größe ändern, Rest abdunkeln, Werkzeugleiste zeigen | Aufnahme vorbereiten | X | W11 | H§8.1, H§8.2 | Hoch |
| V-02 | Start, Pause, Stopp per Taste, Knopf oder Menü | Aufnahme steuern | X | W11 | H§8.6 | Hoch |
| V-03 | Aufnahme als MP4 | kleine, verbreitete Dateien | X | W11 | R238, F, P | Hoch |
| V-04 | Mikrofon und Systemton mit getrennter Lautstärke, Pegelanzeige | Ton mitnehmen | X | W11 | H§8.3, R238, R240 | Hoch |
| V-05 | Vorschau nach der Aufnahme, Kürzen am Anfang und Ende, Einzelbild exportieren | Ergebnis prüfen | X | W11 | H§8.8, H§13.1, F | Hoch |
| V-06 | Formate und Größen wählen: MP4, MKV (AV1), GIF, APNG, animiertes WebP, WMV, OGV, WEBM | Ausgabe passend wählen | X | W11 | H§8.8 | Mittel |
| V-07 | Original bleibt erhalten, Mehrfachkonvertierung ohne Qualitätsverlust | keine Verluste | X | W11 | H§8.9 | Mittel |
| V-08 | Stumm schalten, Geschwindigkeit ändern | Nachbearbeitung | X | W11 | F | Mittel |
| V-09 | Webcam-Einblendung, Hintergrund weichzeichnen oder ersetzen | Sprecher zeigen | X | W11 + Webcam | H§8.4, R238, R240 | Mittel |
| V-10 | Zoom um den Mauszeiger während der Aufnahme | Details zeigen | X | W11 | H§8.5 | Mittel |
| V-11 | Klickeffekte während der Aufnahme | Bedienung sichtbar machen | X | W11 | H§8.2 | Mittel |
| V-12 | Videos zusammenfügen, gleiche Auflösung und gleicher Codec (PRO) | ein Ergebnis | X | W11 | H§8.10, P | Hoch |
| V-13 | Untertitel und Transkript erzeugen, Text und Zeiten bearbeiten, Speicherung im MP4 und als Datei (PRO) | Video zugänglich machen | X | W11 | R238, H§8.11 (älter), P | Hoch |
| V-14 | 4K mit 60 Bildern pro Sekunde, HEVC (PRO) | hohe Qualität | X | W11 | P, R228 | Hoch |
| V-15 | Automatisches Weichzeichnen sensibler Daten im Video (PRO) | Datenschutz | X | W11 | F, P | Mittel |
| V-16 | Aufnahme nach Abbruch wiederherstellen | kein Datenverlust | X | W11 | R238 | Mittel |
| V-17 | Ton normalisieren | gleichmäßige Lautstärke | X | W11 | R240 | Hoch |
| V-18 | Ausgabe als HTML-Seite mit eingebettetem Video | Veröffentlichung im Web | X | W11 | H§8.9 | Niedrig |

## Hauptfenster und Dateiverwaltung

| ID | Funktion | Nutzerziel | Prio | Plattform | Beleg | Sicherheit |
|---|---|---|---|---|---|---|
| W-01 | Vorschaubilder aller Aufnahmen, Aktionsknöpfe | Überblick | P0 | W11 | H§10.1, F | Hoch |
| W-02 | Filter per Eingabe | Aufnahme finden | P0 | W11 | H§10.2 | Mittel |
| W-03 | Drag & Drop heraus und hinein, Einfügen aus der Zwischenablage | Weitergabe in andere Programme | P0 | W11 | H§10.3, H§11.1, F | Hoch |
| W-04 | Aktionen: Löschen in den Papierkorb, Umbenennen, Kopieren, Drucken, Ordner öffnen, Öffnen mit | Dateien verwalten | P0 | W11 | H§11.1, H§11.1.1–3, F | Hoch |
| W-05 | Speichern unter in anderen Formaten (siehe Tabelle Formate) | Format wählen | P0 | W11 | H§11.1, H§15.1 | Hoch |
| W-06 | Automatisches Aufräumen alter Dateien oder alles behalten | Speicherplatz | P1 | W11 | H§10.4 | Mittel |
| W-07 | Mehrere Ablagen, eigener Name und Symbol, vorhandenen Ordner per Drag & Drop einbinden (PRO) | Aufnahmen trennen | P1 | W11 | H§10.5, P, F | Hoch |
| W-08 | Medien zwischen Ablagen verschieben | Aufnahmen umsortieren | P1 | W11 | H§11.1.3 | Mittel |
| W-09 | Schnellansicht ohne Rahmen | kurz prüfen | P1 | W11 | H§11.1 | Mittel |
| W-10 | Bilder gleicher Größe aneinanderfügen | Vergleiche und Abläufe | P1 | W11 | H§11.1 | Mittel |
| W-11 | Stapelverarbeitung: Nachkomprimieren, fortlaufend umbenennen, Größe und Effekte | viele Dateien auf einmal | P2 | W11 | H§11.1 | Mittel |
| W-12 | Dateiendung beim Umbenennen wandelt das Format um | schneller Formatwechsel | P2 | W11 | H§11.1.2 | Mittel |
| W-13 | Abgleich einer Ablage mit Cloud-Ordner (Hersteller: Dropbox, Google Drive, OneDrive) | Zusammenarbeit | P2 | W11 + Konto | H§10.6 | Mittel |

## Bildeditor

| ID | Funktion | Nutzerziel | Prio | Plattform | Beleg | Sicherheit |
|---|---|---|---|---|---|---|
| E-01 | Vektorbasiertes Bearbeiten, Objekte bleiben änderbar, Rückgängig und Wiederholen | Annotation später anpassen | P0 | W11 | H§12, H§12.1, F | Hoch |
| E-02 | Werkzeuge Pfeil, Rechteck, Ellipse, Text | Stellen markieren | P0 | W11 | H§12.2, F | Hoch |
| E-03 | Nummerierte Schritte mit automatischem Hochzählen und optionalem Verbinder | Abläufe erklären | P0 | W11 | H§12.2, F | Hoch |
| E-04 | Weichzeichnen in Stufen | Daten verbergen | P0 | W11 | H§12.2 | Hoch |
| E-05 | Hervorheben | Aufmerksamkeit lenken | P0 | W11 | H§12.2, F | Mittel |
| E-06 | Zuschneiden und Drehen | Ausschnitt anpassen | P0 | W11 | H§12.1 | Hoch |
| E-07 | Speichern und Kopieren mit einer Aktion | schneller Abschluss | P0 | W11 | H§12.1, H§7.5 | Hoch |
| E-08 | Objekte auswählen, verschieben, skalieren, kopieren, löschen | normale Bearbeitung | P0 | W11 | H§12.2, H§12.1 | Hoch |
| E-09 | Sprechblase und Textfeld mit Füllung | Erklärungen im Bild | P1 | W11 | H§12.2, F | Hoch |
| E-10 | Polygon, Freihand, Klammern | freie Markierung | P1 | W11 | H§12.2 | Mittel |
| E-11 | Lupe mit Zoomfaktor | Detail hervorheben | P1 | W11 | H§12.2 | Mittel |
| E-12 | Stempel und eigene Bilder einfügen; eigene Grafiken im Nachbau nötig | Symbole ergänzen | P1 | W11 | H§12.2, RL | Hoch |
| E-13 | Bereich herausschneiden, Teile zusammenrücken | lange Bilder kürzen | P1 | W11 | H§12.1 | Mittel |
| E-14 | Größe ändern, Arbeitsfläche fest oder automatisch | Maße anpassen | P1 | W11 | H§12.1 | Mittel |
| E-15 | Effekte: Rahmen, Rundung, Risskante, Spiegelung, Schatten, Graustufen, Drehung (Teile PRO) | Bilder aufwerten | P1 | W11 | H§12.1, F, P | Hoch |
| E-16 | Wasserzeichen (PRO) | Kennzeichnung | P2 | W11 | H§7.5, P | Mittel |
| E-17 | Eigene Vorlagen für Werkzeugeigenschaften | einheitlicher Stil | P1 | W11 | H§12.2 | Mittel |
| E-18 | Vorheriges und nächstes Bild, Vollbild, andere Bilder öffnen | zügig durcharbeiten | P1 | W11 | H§12.1, H§12.5, H§12.7 | Mittel |
| E-19 | Drucken, Metadaten bearbeiten | Ausgabe und Pflege | P2 | W11 | H§12.1 | Mittel |
| E-20 | Hauptbild tauschen, Annotationen behalten (PRO) | gleiche Erklärung für neue Version | P2 | W11 | H§12.3 | Mittel |
| E-21 | Sensible Daten erkennen und weichzeichnen, zum Beispiel E-Mail-Adressen, Kartennummern, IP-Adressen, API-Schlüssel (PRO) | Daten schützen | P2 | W11 | H§12.4, P, R228 | Hoch |
| E-22 | Automatische Ausrichtung und Einrasten | saubere Anordnung | P1 | W11 | H§16 | Mittel |
| E-23 | Automatisches Speichern | Datenverlust vermeiden | P1 | W11 | H§16, R240 | Mittel |
| E-24 | Hintergrund entfernen ohne Zusatzdownload | Motiv freistellen | P2 | W11 | R240 | Hoch |
| E-25 | Bild per Cloud-KI verändern (PRO) | Bild per Anweisung ändern | P2 | W11 + Internet | H§12.1, F, P | Mittel |

## Dokumente und Weitergabe

| ID | Funktion | Nutzerziel | Prio | Plattform | Beleg | Sicherheit |
|---|---|---|---|---|---|---|
| D-01 | Dokument aus ausgewählten Bildern mit Titel und Beschreibung, Reihenfolge änderbar, Ausgabe PDF, DOCX, HTML, GIF (PRO) | Anleitung schnell erzeugen | P1 | W11 | H§14, F, P | Hoch |
| D-02 | Vorlage, Querformat, Seitenumbruch | Layout steuern | P2 | W11 | H§14, H§14.2 | Mittel |
| S-01 | Lokal speichern oder ziehen | ohne Dienst weitergeben | P0 | W11 | H§15.1 | Hoch |
| S-02 | Als E-Mail-Anhang senden | direkt teilen | P1 | W11 + Mailprogramm | F, H§6.3 | Mittel |
| S-03 | FTP, SFTP, Dateikopie, eigenes Skript | eigene Infrastruktur | P1 | W11 | F, H§4.4.3 | Mittel |
| S-04 | Cloud-Speicher: Google Drive, OneDrive, OneNote, Dropbox, Amazon S3, Cloudinary, Evernote | vorhandene Konten | P2 | W11 + Konto | F, H§4.4.3, H§6.3 | Mittel |
| S-05 | Linear | Fehler an Aufgaben hängen | P2 | W11 + Konto | F, H§4.4.3 | Mittel |
| S-06 | Verlauf der Freigaben mit URL | Link wiederfinden | P2 | W11 | H§15.2.2 | Mittel |
| S-07 | Fortschritt und URL in der Zwischenablage nach Upload | Link sofort einfügen | P2 | W11 | H§15.2 | Mittel |

## Android

| ID | Funktion | Nutzerziel | Prio | Plattform | Beleg | Sicherheit |
|---|---|---|---|---|---|---|
| A-01 | Bild von per USB verbundenem Android-Gerät, mehrere Geräte, Debug-Modus nötig (PRO); Video ausgeschlossen | mobile Apps dokumentieren | P2 | W11 + Android 4.4 oder neuer | H§9, F, P | Hoch |

## Formate

| Art | Formate | Standard | Beleg | Sicherheit |
|---|---|---|---|---|
| Bild | PNG, JPEG, GIF, TIFF, BMP, WebP, JPEG XL | PNG | H§6.4, H§11.1 | Hoch |
| Dokument | PDF, DOCX, HTML, animiertes GIF | PDF | H§6.4, H§14 | Hoch |
| Video | ausgeschlossen (X-08); dokumentiert waren MP4, MKV (AV1), GIF, APNG, animiertes WebP, WMV, OGV, WEBM | – | H§6.4, H§8.8 | Mittel |
| Untertitel | ausgeschlossen (X-08); dokumentiert war SRT | – | H§8.11 | Hoch |
| Bearbeitungsstand | eigenes offenes Format; `.presso` wird nicht unterstützt | – | H§10.3, Produktentscheidung | Hoch |

Nur P0: PNG und JPEG als Export, das eigene Format als Bearbeitungsstand.

## Tastenkürzel

Dokumentierte Standardbelegung. Ob der Nachbau sie übernimmt, wird in Phase 4 entschieden. Ob Kürzel änderbar sind, klärt OQ-18. Videokürzel sind ausgeschlossen.

| Aktion | Kürzel | Beleg |
|---|---|---|
| Bildaufnahme | Druck | H§6.5.1 |
| Video mit letztem Bereich (X) | Strg+Druck | H§6.5.1 |
| Hauptfenster öffnen | Win+Druck | H§6.5.1 |
| Letzter Bereich | Umschalt+Druck | H§6.5.2 |
| Vollbild | Strg+Alt+Umschalt+Druck | H§6.5.2 |
| Scroll-Aufnahme von Hand | Win+Umschalt+Druck | H§6.5.2 |
| Video mit neuem Bereich (X) | Strg+Umschalt+Druck | H§6.5.2 |
| Webcam ein/aus (X) | Win+F7 | H§8.4 |
| Video-Zoom ein/aus (X) | Win+F8 | H§8.5 |

Im Aufnahmemodus sowie in Editor und Hauptfenster gibt es weitere Kürzel (H§7.1, H§10.2, H§10.5, H§11.1, H§12.1, H§12.5).

## Einstellungen

Der Einstellungsdialog des Referenzprodukts ist ausgeschlossen (X-09). H§16 beschreibt erweiterte Einstellungen zu Audio, Scroll-Aufnahme, GPU-Nutzung, Editor, Hauptfenster, Video, Zwischenablage, Druck und Android. Daraus ergeben sich nur Grundwerte, die der Nachbau trotzdem braucht, etwa Tastenkürzel, Speicherordner, Dateiname und automatisches Aufräumen. Wie sie festgelegt werden, klärt OQ-18. Schlüsselnamen werden nicht übernommen.

## Ausgeschlossen

| ID | Funktion | Grund | Beleg |
|---|---|---|---|
| X-01 | Alle Social-Media-Anbindungen, zum Beispiel Facebook und Instagram | Nutzervorgabe | Nutzerauftrag; beide Dienste sind in den ausgewerteten Quellen nicht als Freigabeziel genannt |
| X-02 | YouTube und Imgur | YouTube entfällt mit Video (X-08); Imgur vorläufig, Einstufung offen (OQ-05) | F, H§4.4.3 |
| X-03 | Screenpresso Cloud | Dienst des Herstellers | H§15.2.1 |
| X-04 | Lizenzaktivierung, FREE/PRO, Branding | Nicht nötig, keine Nachbildung von Lizenzprüfungen | H§5, P |
| X-05 | Zwangsupdates, Nutzungsstatistik an den Hersteller | Nicht Teil des Nutzerziels | L II, Datenschutzerklärung: <https://www.screenpresso.com/privacy-policy/> |
| X-06 | Name, Logo, Icons, Stempel, Texte | Nutzervorgabe | L V |
| X-07 | Dateiformat `.presso` | Nicht dokumentiert (OQ-07) | H§10.3 |
| X-08 | Alle Videofunktionen: V-01 bis V-18, Videoteile von A-01 und B-06, Videoformate und -kürzel | Nutzervorgabe 2026-11-30 | Nutzerauftrag |
| X-09 | Einstellungsdialog und Einstellungsexport (B-08); Grundwerte siehe OQ-18 | Nutzervorgabe 2026-11-30 | Nutzerauftrag |
| X-10 | Quick-Capture-Menü; genaue Abgrenzung offen (OQ-19) | Nutzervorgabe 2026-11-30 | Nutzerauftrag |
