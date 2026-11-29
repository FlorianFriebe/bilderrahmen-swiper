//! Seitenleiste, Schritt 4 Export: Druckliste und Prüfung, wie Überlappungen gedruckt werden
//! (Ganz, Weiß, Weiß + Schnittlinie, mit den passenden Unteroptionen), Ordner und die echten
//! Druckmaße (Fenster in `side_sizes`).

use super::cmd::Cmd;
use super::*;
use crate::wall::{Cut, LineStyle, SizePreset, Wall};

pub(super) fn show(app: &mut SwiperApp, ui: &mut Ui, w: &mut Wall, cmds: &mut Vec<Cmd>) {
    let sizes = app.sizes().to_vec();
    kit::card(ui, "Druckliste & Qualität", |ui| {
        let list = wl::print_list(w, &sizes);
        if list.is_empty() {
            kit::note(ui, "Noch kein Foto in der Collage.");
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(sp::XS, sp::XS);
                for (name, c) in &list {
                    let s = format!("{} · {c}×", name.replace('x', "×"));
                    let f = font(ts::SMALL, W::Medium);
                    let cw = kit::text_size(ui, &s, f.clone()).x + sp::M * 2.0;
                    let (r, _) = ui.allocate_exact_size(vec2(cw, 26.0), Sense::hover());
                    ui.painter().rect(
                        r,
                        radius::S,
                        ctl(),
                        Stroke::new(1.0, line()),
                        StrokeKind::Inside,
                    );
                    ui.painter()
                        .text(r.center(), Align2::CENTER_CENTER, s, f, text());
                }
            });
        }
        ui.add_space(sp::XS);
        let issues = wl::issues(w, &sizes);
        if issues.is_empty() {
            status(
                ui,
                icons::CHECK,
                keep(),
                "Alles scharf genug und gut zu sehen",
            );
        }
        for (kind, n) in wl::issue_counts(&issues) {
            let first: Vec<usize> = issues
                .iter()
                .filter(|i| i.kind == kind)
                .map(|i| i.idx)
                .collect();
            let at = app
                .wall_ui
                .sel
                .and_then(|s| first.iter().position(|i| *i == s))
                .map_or(0, |k| (k + 1) % first.len());
            if status(ui, icons::WARNING, warn(), &kind.count_label(n))
                .on_hover_text(format!(
                    "{} Klick: Foto zeigen, noch mal: das nächste",
                    kind.hint()
                ))
                .clicked()
            {
                cmds.push(Cmd::Show(first[at]));
            }
        }
    });

    let e = &mut w.export;
    kit::card(ui, "Überlappungs-Druck", |ui| {
        for c in Cut::ALL {
            if kit::radio_row(ui, c.label(), c.hint(), e.cut == c).clicked() {
                e.cut = c;
            }
        }
        // Reserve gilt für beide weißen Arten, die Linie nur mit Schnittlinie
        kit::nested(ui, "cut_white", e.cut.white(), |ui| {
            kit::slider_row(
                ui,
                "Reserve",
                &mut e.reserve_mm,
                0.0..=10.0,
                1.0,
                "mm",
                kit::fmt_int,
                None,
            );
            if e.cut == Cut::WeissLinie {
                kit::row(ui, "Linienstil", |ui| {
                    kit::dropdown(ui, "cut_line", e.line.label(), true, |ui| {
                        for l in LineStyle::ALL {
                            if ui.selectable_label(e.line == l, l.label()).clicked() {
                                e.line = l;
                            }
                        }
                    });
                });
                kit::toggle_row(ui, "Dunkle Schnittlinie", &mut e.dark);
            }
        });
        kit::nested(ui, "cut_full", e.cut == Cut::Ganz, |ui| {
            kit::toggle_row(ui, "Hilfslinie trotzdem drucken", &mut e.line_on_full);
        });
        ui.add_space(sp::XS);
        separator(ui);
        kit::toggle_row(ui, "Nummer auf dem Abzug", &mut e.number);
        kit::note(ui, "Winzig oben links, wie im Aufhängeplan.");
    });

    kit::card(ui, "Ausgabe & Labor", |ui| {
        let dir = app.wall_export_dir();
        caption(ui, "Ordner");
        ui.horizontal(|ui| {
            let bw = ui.available_width() - kit::ROW_H - sp::S;
            value_line(ui, bw, &crate::folders::file_name(&dir));
            let open = dir.is_dir();
            if kit::square_button(ui, icons::FOLDER_OPEN, "Ordner öffnen", open).clicked() && open
            {
                cmds.push(Cmd::OpenExport);
            }
        });
        kit::note(
            ui,
            "Neben deinem Zielordner: Druckdateien, Aufhängeplan und Einkaufsliste.",
        );
        ui.add_space(sp::XS);
        caption(ui, "Druckmaße");
        ui.horizontal(|ui| {
            let btn = 96.0;
            let bw = ui.available_width() - btn - sp::S;
            value_line(ui, bw, SizePreset::of(&sizes).label());
            ui.allocate_ui(vec2(btn, kit::ROW_H), |ui| {
                if kit::wide_button(ui, "", "Anpassen …", false)
                    .on_hover_text("Echte Maße der Abzüge, gelten für alle Collagen")
                    .clicked()
                {
                    app.wall_ui.sizes_draft = Some(sizes.clone());
                }
            });
        });
    });
}

/// Kleine Überschrift über einem Feld.
fn caption(ui: &mut Ui, s: &str) {
    ui.label(
        egui::RichText::new(s)
            .font(font(12.0, W::Regular))
            .color(muted()),
    );
}

/// Feld mit einem Wert zum Lesen (Ordnername, Vorlage), links bündig, zu lang gekürzt.
fn value_line(ui: &mut Ui, w: f32, s: &str) {
    let f = font(ts::SMALL, W::Medium);
    let shown = kit::fit_text(ui, s, f.clone(), w - sp::M);
    let (r, _) = ui.allocate_exact_size(vec2(w, kit::ROW_H), Sense::hover());
    ui.painter().rect(
        r,
        radius::S,
        ctl(),
        Stroke::new(1.0, line()),
        StrokeKind::Inside,
    );
    ui.painter().text(
        pos2(r.left() + sp::S, r.center().y),
        Align2::LEFT_CENTER,
        shown,
        f,
        text(),
    );
}

/// Zeile mit Symbol und Text (grün: in Ordnung, gelb: ansehen). Klickbar.
fn status(ui: &mut Ui, glyph: &str, col: egui::Color32, s: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
    let p = ui.painter();
    kit::icon(p, pos2(r.left() + 8.0, r.center().y), glyph, 16.0, col);
    let f = font(ts::BODY, W::Regular);
    let shown = kit::fit_text(ui, s, f.clone(), r.width() - 24.0);
    p.text(
        pos2(r.left() + 24.0, r.center().y),
        Align2::LEFT_CENTER,
        shown,
        f,
        text(),
    );
    resp
}

/// Feine Trennlinie in einer Karte.
fn separator(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment(
        [r.left_center(), r.right_center()],
        Stroke::new(1.0, line()),
    );
    ui.add_space(sp::XS);
}
