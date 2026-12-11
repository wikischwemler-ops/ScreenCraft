# Leistungsziele und Messwerte

Stand: 2026-12-11. Ziel des Nutzers: ScreenCraft soll sich flüssiger anfühlen als das Referenzprodukt. Verglichen wird gegen feste Zielwerte. Das Referenzprodukt wurde nicht vergleichend gemessen, weil eine erneute Beobachtung nicht freigegeben war.

## Messverfahren

- Release-Build (`cargo build --release`), Windows 11 Pro x64, drei Bildschirme mit 1920 × 1200 bei 100 %.
- ScreenCraft schreibt Messpunkte in eine Datei, wenn `SCREENCRAFT_MEASURE` gesetzt ist (`apps/screencraft/src/measure.rs`).
- Tastenkürzel wurden per `keybd_event` ausgelöst. Bereich, Editor und Speichern wurden über echte Mauseingaben bedient.
- Alle Werte sind gemessen, nicht geschätzt.

## Zielwerte und Ergebnis

| Messpunkt | Ziel | Gemessen | Bewertung |
|---|---|---|---|
| Start bis Hauptfenster sichtbar (`start_bis_hauptfenster_ms`) | ≤ 400 ms | 194–367 ms (7 Starts), zuletzt 210 und 212 ms | erfüllt |
| Tastenkürzel bis Auswahlrahmen, Hauptfenster verborgen (`kuerzel_bis_auswahlrahmen_ms`) | ≤ 100 ms | 61–77 ms (15 Läufe) | erfüllt |
| Tastenkürzel bis Auswahlrahmen, Hauptfenster offen | ≤ 350 ms | 252–323 ms (enthält 180 ms Wartezeit, bis das Hauptfenster verschwunden ist) | erfüllt |
| Bildschirm aufnehmen, 1920 × 1200 mit und ohne Mauszeiger (`bildschirm_aufnehmen_ms`) | ≤ 80 ms | 48–71 ms, einmal 128 ms | überwiegend erfüllt |
| UI-Rechenzeit je Frame beim Zeichnen im Editor (`editor_zeichnen_ui_cpu_*`) | ≤ 4 ms | Mittel 0,28–0,35 ms, Spitze 0,52 ms | erfüllt |
| Bildabstand beim Zeichnen (`editor_zeichnen_bildintervall_ms`) | ≤ 25 ms | 19,9–22,7 ms | erfüllt; begrenzt durch die Rate der Mausereignisse, nicht durch Rechenzeit |
| Fertiges Bild rendern, Hintergrund-Thread (`editor_rendern_ms`) | ≤ 16 ms | 5,6–9,5 ms bei 1037 × 693 | erfüllt |
| Speichern und Kopieren nach Aufnahme, Hintergrund (`speichern_und_kopieren_ms`) | nicht im UI-Thread | 3–35 ms im Hintergrund | erfüllt |
| Speichern und Kopieren im Editor, Hintergrund (`editor_speichern_kopieren_ms`) | nicht im UI-Thread | 89 ms im Hintergrund | erfüllt |

## Maßnahmen

- Das Auswahlfenster wird nach dem Start einmal vorbereitet und bleibt außerhalb des Bildschirms bereit. Ein neues Fenster samt Grafikkontext je Aufnahme kostete 350–450 ms.
- Der Bildschirm wird nur einmal gelesen. Die Fassung mit Mauszeiger entsteht durch Einzeichnen in eine Kopie, statt durch eine zweite Aufnahme.
- Das Hauptfenster wird nur verborgen, nie zerstört, und öffnet dadurch ohne Verzögerung.
- Speichern, Kopieren, Aufräumen, Vorschaubilder und das Rendern im Editor laufen in Hintergrund-Threads. Der UI-Thread zeichnet während eines Vorgangs nur eine leichte Vorschau.

## Nicht gemessen

- Verhalten bei 150 % oder gemischter Skalierung.
- Bilder über 4K im Editor.
- Vergleich mit dem Referenzprodukt.
