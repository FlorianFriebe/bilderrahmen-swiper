//! Fenster „Echte Druckmaße“: Vorlage (Standard-Fotolabor, exakte Nennmaße, eigene) und eine
//! Tabelle mit kurzer und langer Seite je Format. Gilt für alle Collagen; „Übernehmen“ ordnet
//! die offene Collage neu, mit einem Rückgängig-Schritt.

use super::*;
use crate::wall::{default_sizes, exact_sizes, SizePreset};

pub(super) fn show(app: &mut SwiperApp, ui: &mut Ui) {
    let Some(mut draft) = app.wall_ui.sizes_draft.take() else {
        return;
    };
    let mut done: Option<bool> = None;
    let modal = egui::Modal::new(ui.make_persistent_id("wall_sizes_modal")).show(ui.ctx(), |ui| {
        ui.set_width(360.0);
        kit::form_visuals(ui);
        ui.label(
            egui::RichText::new("Echte Druckmaße")
                .font(font(ts::TITLE, W::Semibold))
                .color(text()),
        );
        kit::note(
            ui,
            "Abzüge sind oft etwas anders als ihr Name. Miss nach, wenn du es genau willst. \
             Gilt für alle Collagen.",
        );
        ui.add_space(sp::S);
        let cur = SizePreset::of(&draft);
        kit::row(ui, "Vorlage", |ui| {
            kit::dropdown(ui, "sizes_preset", cur.label(), true, |ui| {
                for p in SizePreset::ALL {
                    let r = ui.add_enabled(
                        p != SizePreset::Eigene || cur == SizePreset::Eigene,
                        egui::Button::selectable(cur == p, p.label()),
                    );
                    if r.clicked() {
                        match p {
                            SizePreset::Labor => draft = default_sizes(),
                            SizePreset::Nenn => draft = exact_sizes(),
                            SizePreset::Eigene => {}
                        }
                    }
                }
            });
        });
        ui.add_space(sp::XS);
        let col_w = (ui.available_width() - kit::LABEL_W - sp::S * 2.0) / 2.0;
        ui.horizontal(|ui| {
            ui.add_space(kit::LABEL_W + sp::S);
            for h in ["kurz", "lang"] {
                ui.add_sized(
                    [col_w, 16.0],
                    egui::Label::new(
                        egui::RichText::new(h)
                            .font(font(12.0, W::Regular))
                            .color(muted()),
                    ),
                );
            }
        });
        for s in draft.iter_mut() {
            let square = (s.short - s.long).abs() < 0.01;
            kit::row(ui, &s.name.replace('x', " × "), |ui| {
                let changed = kit::num(
                    ui,
                    col_w,
                    &mut s.short,
                    3.0..=100.0,
                    0.1,
                    "cm",
                    kit::fmt_1,
                    None,
                )
                .changed();
                if square {
                    if changed {
                        s.long = s.short;
                    }
                    ui.add_enabled_ui(false, |ui| {
                        let mut l = s.long;
                        kit::num(ui, col_w, &mut l, 3.0..=150.0, 0.1, "cm", kit::fmt_1, None);
                    });
                } else {
                    kit::num(
                        ui,
                        col_w,
                        &mut s.long,
                        3.0..=150.0,
                        0.1,
                        "cm",
                        kit::fmt_1,
                        None,
                    );
                }
            });
        }
        ui.add_space(sp::M);
        ui.horizontal(|ui| {
            let bw = (ui.available_width() - sp::S * 2.0) / 3.0;
            ui.allocate_ui(vec2(bw, kit::ROW_H), |ui| {
                if kit::wide_button(ui, icons::UNDO, "Zurücksetzen", false)
                    .on_hover_text("Übliche Maße im Fotolabor")
                    .clicked()
                {
                    draft = default_sizes();
                }
            });
            ui.allocate_ui(vec2(bw, kit::ROW_H), |ui| {
                if kit::wide_button(ui, "", "Abbrechen", false).clicked() {
                    done = Some(false);
                }
            });
            ui.allocate_ui(vec2(bw, kit::ROW_H), |ui| {
                if kit::wide_button(ui, icons::CHECK, "Übernehmen", true).clicked() {
                    done = Some(true);
                }
            });
        });
    });
    if modal.should_close() && done.is_none() {
        done = Some(false);
    }
    match done {
        Some(true) => {
            for s in &mut draft {
                if s.long < s.short {
                    std::mem::swap(&mut s.short, &mut s.long);
                }
            }
            if draft != app.cfg.print_sizes {
                app.wall_checkpoint();
                app.cfg.print_sizes = draft;
                app.wall_rearrange();
            }
        }
        Some(false) => {}
        None => app.wall_ui.sizes_draft = Some(draft),
    }
}
