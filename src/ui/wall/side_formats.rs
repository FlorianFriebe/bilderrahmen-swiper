//! Formate im Layout als Zeilen: meist eins (eine Auswahlliste), bei Locker und Lückenlos
//! auch gemischt, dann je Format eine Zeile mit Anteil-Regler, Prozent und Entfernen.
//! Die Anteile ergeben immer zusammen 100 % (Rechnung in `wall::share_*`).

use super::*;
use crate::wall::{share_add, share_remove, share_set, Arrange, PrintSize, Wall};

pub(super) fn show(ui: &mut Ui, w: &mut Wall, sizes: &[PrintSize]) {
    let mixable = matches!(w.arrange, Arrange::Collage | Arrange::Lueckenlos);
    let mut v = w.formats();
    let before = v.clone();
    let label = |name: &str| {
        sizes
            .iter()
            .find(|s| s.name == name)
            .map(|s| format!("{} cm", s.name.replace('x', " × ")))
            .unwrap_or_else(|| name.to_string())
    };
    if v.len() < 2 {
        kit::row(ui, "Format", |ui| {
            let cur = v[0].0.clone();
            kit::dropdown(ui, "wall_format", &label(&cur), true, |ui| {
                for s in sizes {
                    let sub = format!("{} × {} cm", fmt_cm(s.short), fmt_cm(s.long));
                    if ui
                        .selectable_label(cur == s.name, label(&s.name))
                        .on_hover_text(format!("Echte Maße: {sub}"))
                        .clicked()
                    {
                        v[0].0 = s.name.clone();
                    }
                }
            });
        });
    } else {
        let mut remove = None;
        for i in 0..v.len() {
            ui.horizontal(|ui| {
                ui.set_min_height(kit::ROW_H);
                let cur = v[i].0.clone();
                ui.allocate_ui(vec2(78.0, kit::ROW_H), |ui| {
                    kit::dropdown(
                        ui,
                        ("wall_fmt_row", i),
                        &cur.replace('x', "×"),
                        true,
                        |ui| {
                            for s in sizes {
                                let used = v.iter().any(|(n, _)| *n == s.name) && s.name != cur;
                                let r = ui.add_enabled(
                                    !used,
                                    egui::Button::selectable(cur == s.name, label(&s.name)),
                                );
                                if r.clicked() {
                                    v[i].0 = s.name.clone();
                                }
                            }
                        },
                    );
                });
                let pw = 64.0;
                let sw = ui.available_width() - pw - kit::ROW_H - sp::S * 2.0;
                let mut pct = v[i].1;
                let mut moved = kit::slider(ui, sw, &mut pct, 0.0..=100.0, 1.0, None).changed();
                moved |=
                    kit::num(ui, pw, &mut pct, 0.0..=100.0, 0.5, "%", kit::fmt_int, None).changed();
                if moved {
                    share_set(&mut v, i, pct);
                }
                if kit::square_button(ui, icons::X, "Format entfernen", true).clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            share_remove(&mut v, i);
        }
    }
    if mixable {
        let free: Vec<&PrintSize> = sizes
            .iter()
            .filter(|s| !v.iter().any(|(n, _)| *n == s.name))
            .collect();
        if let Some(first) = free.first() {
            let text = if v.len() < 2 {
                "Weiteres Format mischen"
            } else {
                "Weiteres Format"
            };
            if kit::ghost_button(ui, icons::PLUS, text)
                .on_hover_text("Fotos in mehreren Größen, mit Anteil je Format")
                .clicked()
            {
                share_add(&mut v, &first.name);
            }
        }
    }
    if v != before {
        w.set_formats(v);
    }
}
