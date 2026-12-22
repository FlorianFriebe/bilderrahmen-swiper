---
paths:
  - "src/wall/**"
  - "src/app/wall*.rs"
  - "src/ui/wall/**"
  - "src/ui/walls.rs"
---

# Fotowand (in der App „Collage“)

Gerechnet wird nur in `src/wall/`, der Bedienzustand liegt in `ui::wall::WallUi`. Maße sind in cm.

## Daten und Plätze

- `cfg.walls` hält die Wände mit Plätzen, Hindernissen und Fotoliste.
- Plätze entstehen immer neu aus `wall::arrange()`; nach jeder Änderung `wall_relayout()` aufrufen.
  Dabei bleiben nur festgepinnte Plätze (`Piece::pinned`) stehen. Festpinnen gibt es nur mit `Wall::pins`.
- Werte je Foto (Ausschnitt `focus`, eigener Rand `border`, Pixel `px`, abgenommen `off`) gehören deshalb
  in `WallPhoto`. In `Piece` gingen sie beim nächsten Neuordnen verloren.
- Von Hand verschoben setzt `Wall::frozen` (`wall_freeze()`): Dann lässt `wall_relayout()` alle Plätze
  stehen. Erst `wall_rearrange()` ordnet neu (Einstellungen der Anordnung, „Neu anordnen“).
- Formate mit Anteilen und die Migration alter Wände (`Wall::upgrade`, `rev`) stehen in `wall/formats.rs`.

## Rückgängig und Dateien

- Eigener Stapel, nicht `history`: vor jeder Änderung `wall_checkpoint()`, dann `wall_undo()` und `wall_redo()`.
- Dateien entstehen nur beim Export, in einem eigenen Ordner. Alte Dateien gehen über `history::trash_file`.

## Sortieren für eine Wand

Eine Wand bekommt dafür ein normales Profil: `Wall::target` ist dessen Zielordner, `sync_wall_profiles()`
hält Ziel und Zuschnitt gleich, `sorting_wall()` sagt, ob es aktiv ist.

## Oberfläche (`src/ui/wall/`)

```
mod.rs          vier Schritte (Step: Wand = „Fläche“, Fotos, Layout, Export; arranges() = Fotos oder
                Layout), lösbare Leiste oben (cfg.wall_bar_pinned), WallUi, Mehrfachauswahl (multi)
side.rs         Seitenleiste: Kopf, Karten, violetter Knopf unten, eingeklappt rail
side_*.rs       Inhalt je Schritt: side_wall, side_photos, side_layout (+ side_formats), side_export;
                side_sizes = Fenster „Echte Druckmaße“
cmd.rs          Befehle als Cmd
keys.rs         Tasten
canvas.rs piece.rs drag.rs resize.rs guides.rs   Zeichnen, Ziehen, Größe, Linien beim Ziehen
photo_bar.rs    Leiste am Foto
tools.rs        Symbolleiste links
context.rs      Rechtsklick, Lage in cm
menus.rs        Menü und Popups (Popup)
bottom.rs zoom.rs   Ergebnis, Zoom
strip.rs        Band mit „+“
rulers.rs       eigene Hilfslinien (Wall::guides), Logik in wall/hand.rs und app/wall_hand.rs
```

Formular-Bausteine der Seitenleiste kommen aus `kit/form.rs` (card, nested, row, num, slider_row, dropdown, more).
