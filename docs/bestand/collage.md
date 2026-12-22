# Bestand Programm 2: Collage

Stand: Version 3.21.0, aufgenommen am 22.12.2026 aus dem Code und der laufenden App.
Beschrieben ist, was heute da ist. Gemeinsames steht in [zuordnung.md](zuordnung.md).
Alle Maße an der Wand sind in cm ab der linken oberen Ecke.

## 1. Ablauf

Deine Collagen → 1 Fläche → 2 Fotos → 3 Layout → 4 Export. Jeder Schritt ist jederzeit anklickbar.

## 2. Funktionen

### Collagen und Fotos

| Nr. | Funktion | So löst man sie aus | Umsetzung |
|---|---|---|---|
| C1 | Übersicht aller Collagen | Startkarte, Menü → „Alle Collagen“ | `ui/walls.rs` |
| C2 | Anlegen, wechseln, umbenennen, entfernen (mit Rückfrage) | Klick auf den Namen, Menü → „Collagen …“ | `app/wall.rs`, `ui/wall/menus.rs` |
| C3 | Schon sortierte Fotos nehmen | Schritt 2 oder „+“ im Band | `wall_use_kept` |
| C4 | Ordner mit fertigen Fotos nehmen | wie C3 | `wall_pick_folder` |
| C5 | Für diese Collage aussuchen, im Format des Abzugs | wie C3; violetter Streifen zeigt den Stand | `app/wall_sort.rs`, `ui/home/banner.rs` |
| C6 | Neue Fotos aus dem Ordner von selbst übernehmen | beim Öffnen | `wall_refresh` |
| C7 | Zuschnitt eines Fotos ändern (nur bei Fotos, die im aktiven Zielordner behalten wurden) | ⋯ am Foto, führt ins Sortieren | `wall_reedit` |

### Fläche

| Nr. | Funktion | So löst man sie aus | Umsetzung |
|---|---|---|---|
| C8 | Breite und Höhe, tauschen | Schritt 1 | `ui/wall/side_wall.rs` |
| C9 | Hindernis zeichnen | Schritt 1 oder Symbolleiste, dann aufziehen | `ui/wall/drag.rs` |
| C10 | Hindernis benennen, in cm setzen, Rand oder „Fotos dahinter“, entfernen | Karte aufklappen; Entf | `side_wall.rs` |

### Anordnen

| Nr. | Funktion | Maus | Taste | Umsetzung |
|---|---|---|---|---|
| C11 | Von selbst anordnen in vier Arten | Kacheln in Schritt 3 | – | `wall/layout.rs`, `collage.rs`, `fill.rs` |
| C12 | Neu mischen | Würfel | – | `seed`, `wall/order.rs` |
| C13 | Neu anordnen | Link unter der Schrittleiste | – | `wall_rearrange` |
| C14 | Foto verschieben; danach „von Hand angeordnet“ | ziehen | Pfeile 1 cm, Umschalt 5 cm, Alt 1 mm | `app/wall_edit.rs` |
| C15 | Ohne Einrasten ziehen | Strg halten | – | `drag.rs` |
| C16 | Zwei Fotos tauschen | auf ein Foto ziehen und 0,6 s halten, oder Alt; Knopf in der Leiste | – | `wall_swap` |
| C17 | Größe ändern | Ecke ziehen (springt auf Druckgrößen), Leiste am Foto | – | `ui/wall/resize.rs` |
| C18 | Quer oder hochkant stellen | Leiste am Foto | – | `wall_reshape` |
| C19 | Nach vorn, nach hinten | Leiste am Foto | Strg+↑/↓, mit Umschalt ganz | `wall_layer` |
| C20 | Bildausschnitt verschieben, wieder mittig | Doppelklick, dann ziehen | Enter: fertig | `wall_set_focus` |
| C21 | Lage in cm eintippen | Leiste am Foto, Rechtsklick | – | `ui/wall/context.rs` |
| C22 | Hauptbild groß in die Mitte | ⋯ am Foto | – | `wall_set_hero` |
| C23 | Festpinnen | erst im Menü einschalten | P | `wall_pin` |
| C24 | Abnehmen | Leiste, ins Band ziehen | Entf | `wall_take_off` |
| C25 | Foto auf die Fläche legen, mehrere zugleich | aus dem Band ziehen, Strg-Klick wählt mehrere | – | `app/wall_hand.rs` |
| C26 | Nächstes Foto genau hierher | Doppelklick auf freie Stelle | – | `wall_place_next` |
| C27 | Mehrere wählen | Umschalt-Klick, Rechteck aufziehen | Strg+A | `app/wall_fine.rs` |
| C28 | Ausrichten (6 Arten), gleichmäßig verteilen (ab 3 Fotos) | Leiste bei mehreren | – | `wall/align.rs` |
| C29 | Größe und Rand übertragen | Rechtsklick | Strg+C, Strg+V | `wall_copy_style` |
| C30 | Eigene Hilfslinien setzen, verschieben, entfernen | aus dem Lineal ziehen, Rechtsklick, Symbolleiste | – | `ui/wall/rulers.rs` |
| C31 | Linien und Abstände beim Ziehen | erscheinen von selbst | – | `ui/wall/guides.rs` |

### Prüfen und ausgeben

| Nr. | Funktion | So löst man sie aus | Umsetzung |
|---|---|---|---|
| C32 | Warnungen: unscharf, fast ganz verdeckt, im Weg | Leiste unten, Schritt 4; Klick springt zum nächsten Foto | `wall/issues.rs` |
| C33 | Druckliste: welche Größe wie oft | Schritt 4, Leiste unten | `wall::print_list` |
| C34 | Druckdateien, Aufhängeplan und Einkaufsliste speichern | „Druckdateien speichern“ | `app/wall_export.rs`, `imaging/print.rs` |
| C35 | Ausgabeordner öffnen | Schritt 4 | `ui/wall/side_export.rs` |

### Ansicht

| Nr. | Funktion | Maus | Taste | Umsetzung |
|---|---|---|---|---|
| C36 | Zoomen | Strg+Mausrad, zwei Finger, Knöpfe unten rechts | Strg + / − | `ui/wall/zoom.rs` |
| C37 | Alles zeigen | Klick auf die Prozentzahl | Strg+0 | wie C36 |
| C38 | Auf die Auswahl zoomen | Symbolleiste | Z | wie C36 |
| C39 | Ansicht verschieben | Leertaste oder mittlere Maustaste und ziehen, Mausrad | – | wie C36 |
| C40 | Rückgängig, Wiederholen (60 Schritte) | Symbolleiste | Strg+Z, Strg+Y | `app/wall.rs` |
| C41 | Seitenleiste einklappen | Pfeil oben | Tab | `ui/wall/side.rs` |
| C42 | Obere Leiste lösen oder anheften | Nadel oben rechts | – | `wall_bar_pinned` |
| C43 | Auswahl, Menü oder Modus aufheben | daneben klicken | Esc | `close_one` |

Der Rechtsklick zeigt je nach Stelle alle passenden Aktionen: Foto, mehrere Fotos, freie Stelle, Hindernis.

## 3. Einstellungen

### Je Collage

| Name | Auswahl | Voreinstellung | Gilt bei | Feld |
|---|---|---|---|---|
| Name | Text | „Meine Collage“, dann „Collage 2“ … | immer | `name` |
| Breite, Höhe | 20 bis 2000, 20 bis 1000 cm | 200 × 120 | immer | `w`, `h` |
| Art | Raster, Reihen, Locker, Lückenlos | Raster | immer | `arrange` |
| Format | 9x13, 10x15, 13x18, 15x20, 20x30, 10x10, 15x15 | 10x15 | immer | `size` |
| Weitere Formate mit Anteil | zusammen 100 %, je mindestens 5 % | 70 % 10x15, 25 % 13x18, 5 % 20x30 | Locker, Lückenlos | `fill.shares` |
| Ausrichtung | Automatisch, Querformat, Hochformat | Automatisch | nicht bei nur quadratischen Formaten | `facing` |
| Bildabstand | −6 bis 10 cm, unter 0 überlappt | 3 cm | nicht bei Lückenlos | `gap` |
| Muster | Dachziegel, Mauerwerk, Schachbrett | Dachziegel | Raster und Reihen mit Überlappung | `pattern` |
| Rand zur Wand | 0 bis 50 cm | 5 cm | immer | `margin` |
| Sortierung | Gewählt, Datum, Gemischt | Gewählt | immer | `sequence` |
| Weißer Rand | 0 bis 3 cm | 0 | immer, je Foto änderbar | `border` |
| Format des Hauptbilds | wie Format | 20x30 | mit Hauptbild | `hero_size` |
| Fotos festpinnen | an, aus | aus | Menü | `pins` |

### Nur bei Lückenlos

| Name | Auswahl | Voreinstellung | Feld |
|---|---|---|---|
| Überlappung von–bis | 0 bis 8 cm | 0,5 bis 2,5 cm | `fill.over_min`, `over_max` |
| Streuung | geordnet, locker, organisch (stufenlos) | 40 %, „locker“ | `fill.wild` |
| Obenauf | Zufall, Kleine Fotos, Neue Fotos | Zufall | `fill.stack` |
| Sichtbar | 30 bis 90 % | 60 % | `fill.min_visible` |
| Außenkanten | Bündig, Ganze Fotos | Bündig | `fill.trim` |

### Hindernis

Name, Links, Oben, Breite, Höhe; „Rand lassen“ (0 bis 50 cm, Voreinstellung 2 cm) oder „Fotos dahinter“.

### Druck

| Name | Auswahl | Voreinstellung | Feld |
|---|---|---|---|
| Überlappungs-Druck | Ganz drucken, Verdecktes weiß, Weiß + Schnittlinie | Weiß + Schnittlinie | `export.cut` |
| Reserve | 0 bis 10 mm | 3 mm | `export.reserve_mm` |
| Linienstil | gestrichelt, durchgehend | gestrichelt | `export.line` |
| Dunkle Schnittlinie | an, aus | aus | `export.dark` |
| Hilfslinie trotzdem drucken (bei „Ganz“) | an, aus | aus | `export.line_on_full` |
| Nummer auf dem Abzug | an, aus | an | `export.number` |

### Für alle Collagen

| Name | Auswahl | Voreinstellung | Feld |
|---|---|---|---|
| Echte Druckmaße | Standard-Fotolabor, exakte Nennmaße, eigene | Standard-Fotolabor | `print_sizes` |
| Obere Leiste angeheftet | an, aus | an | `wall_bar_pinned` |

Maße „Standard-Fotolabor“ in cm: 9x13 = 8,9 × 12,7 · 10x15 = 10,2 × 15,2 · 13x18 = 12,7 × 17,8 ·
15x20 = 15,2 × 20,3 · 20x30 = 20,3 × 30,5 · 10x10 = 10,2 × 10,2 · 15x15 = 15,2 × 15,2.

Fest eingebaut: Druck mit 300 dpi, Warnung „unscharf“ unter 200 dpi, „verdeckt“ ab 50 % (bei Lückenlos
abhängig von „Sichtbar“).

## 4. Anordnung

**Deine Collagen** (`ui/walls.rs`): Pille oben, Überschrift, Kacheln mit Miniatur, Maßen, belegten Plätzen und
Schritt; zuletzt „Neue Collage“.

**Arbeitsansicht** (`ui/wall/mod.rs`):
- **Oben:** links Menü und Name der Collage, Mitte Schrittleiste, rechts Nadel. Darunter eine Zeile, was gerade gilt, z. B. „Von Hand angeordnet · Neu anordnen“.
- **Links:** Symbolleiste, 48 breit: Rückgängig, Wiederholen | Hindernis | Alles zeigen, Zoom auf Auswahl, Hilfslinien entfernen
- **Mitte:** die Fläche maßstabsgetreu mit Lineal oben und links. Über dem gewählten Foto schwebt die Leiste am Foto.
- **Rechts:** Seitenleiste, 320 breit: Titel, Karten des Schritts, unten der violette Knopf zum nächsten Schritt. Eingeklappt 48 breit.
- **Unten:** Ergebnis und Warnungen · Maße und Druckliste · Zoom
- **Ganz unten, nur Schritt 2 und 3:** Band mit freien Fotos, vorn „+“

**Karten der Seitenleiste:**

| Schritt | Karten |
|---|---|
| 1 Fläche | Wandfläche · Hindernisse |
| 2 Fotos | Fotos in der Collage |
| 3 Layout | vier Arten · Format & Ausrichtung · Abstände & Anordnung · Sortierung · Mehr Einstellungen (Abzug, Hauptbild, Lückenlos, Pins lösen) |
| 4 Export | Druckliste & Qualität · Überlappungs-Druck · Ausgabe & Labor |

**Leiste am Foto:** Größe · Lage · drehen · vor · zurück · Ausschnitt · tauschen · (Pin) · abnehmen · ⋯

## 5. Umsetzung

- **Rechnen und Zeichnen sind getrennt:** `src/wall/` rechnet ohne Oberfläche und hat eigene Tests.
- **Plätze entstehen immer neu** aus Einstellungen und Fotos. Nur Gepinntes bleibt stehen.
- **Von Hand angeordnet** (`frozen`): Nach dem ersten Schieben bleibt alles stehen, bis man neu anordnet oder eine Einstellung der Anordnung ändert.
- **Lückenlos:** Die Fläche wird von oben her gefüllt; für jedes Foto werden mehrere Lagen verglichen. Gleiche Einstellungen und gleicher Zufallswert ergeben dieselbe Collage.
- **Speicherort:** Alle Collagen liegen in den Einstellungen des Programms, nicht in eigenen Dateien. Fotos werden nur über ihren Pfad gemerkt.
- **Aussuchen für die Collage:** Jede Collage bekommt ein normales Format mit eigenem Zielordner (`Wall::target`). Ziel und Zuschnitt folgen der Collage.
- **Export** im Hintergrund nach `Collage – <Name>` neben dem Zielordner: `Druck/NN_Größe_Name.jpg`, `Aufhängeplan.png`, `Einkaufsliste.txt`. Ein früherer Stand wandert in `.papierkorb`.
- **Nummern:** mit Überlappung in Klebe-Reihenfolge (1 liegt ganz unten), sonst Reihe für Reihe.

## 6. Auffälligkeiten

Gefunden bei 1280 × 800 mit 11 Testfotos. Mit * nur im Code gesehen.

**Ablauf und Aussagen**
- Mit 200 × 120 cm als Start sitzen wenige Fotos in der Ecke, daneben 49 leere Plätze.
- Grün „11 Bilder in der Collage“, obwohl die lückenlose Fläche großteils leer ist.
- „Fotos holen“ in der Seitenleiste und „Fotos wählen“ im Band tun dasselbe.
- „Überlappungs-Druck“ erscheint auch ohne Überlappung.
- Die Übersicht zeigt die vier Schritte, obwohl keine Collage offen ist.
- „Collage entfernen“ lässt sich nicht rückgängig machen, es gibt nur die Rückfrage.*
- Verschobene Fotodateien werden nicht von selbst wiedergefunden.*

**Darstellung**
- Regler haben fast keine sichtbare Schiene.
- Das Lineal schneidet Zahlen ab.
- Zwischen Schritt 3 und 4 fehlt der Pfeil.
- Collage und Sortieren sehen wie zwei verschiedene Programme aus (Studio und Glas).
- Weiße Schrift auf Violett liegt knapp unter dem üblichen Mindestkontrast (4,35 statt 4,5).
