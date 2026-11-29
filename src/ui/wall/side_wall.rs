//! Seitenleiste, Schritt 1 Fläche: Breite × Höhe der Wand und die Hindernisse. Ein Hindernis ist
//! eine aufklappbare Karte in der Liste (Name, Lage und Größe, Rand oder Fotos dahinter).

use super::cmd::Cmd;
use super::*;
use crate::wall::Wall;

pub(super) fn show(app: &SwiperApp, ui: &mut Ui, w: &mut Wall, cmds: &mut Vec<Cmd>) {
    kit::card(ui, "Wandfläche", |ui| {
        ui.horizontal(|ui| {
            let fw = (ui.available_width() - kit::ROW_H - 20.0 - sp::S * 3.0) / 2.0;
            kit::num(
                ui,
                fw,
                &mut w.w,
                20.0..=2000.0,
                1.0,
                "cm",
                kit::fmt_short,
                None,
            )
            .on_hover_text("Breite");
            ui.label(egui::RichText::new("×").color(dim()));
            kit::num(
                ui,
                fw,
                &mut w.h,
                20.0..=1000.0,
                1.0,
                "cm",
                kit::fmt_short,
                None,
            )
            .on_hover_text("Höhe");
            if kit::square_button(ui, icons::SWAP, "Breite und Höhe tauschen", true).clicked() {
                std::mem::swap(&mut w.w, &mut w.h);
            }
        });
    });

    kit::card(ui, "Hindernisse", |ui| {
        if w.obstacles.is_empty() {
            kit::note(
                ui,
                "Lichtschalter, Steckdose oder Sofa? Zeichne Hindernisse ein, damit diese \
                 Bereiche frei bleiben.",
            );
            ui.add_space(sp::XS);
        }
        let sel = app.wall_ui.sel_obstacle;
        for i in 0..w.obstacles.len() {
            obstacle(ui, w, i, sel == Some(i), cmds);
        }
        let drawing = app.wall_ui.draw;
        let label = if drawing {
            "Fläche in der Collage aufziehen …"
        } else {
            "Hindernis zeichnen"
        };
        if kit::wide_button(ui, icons::PLUS, label, drawing)
            .on_hover_text("Zieh in der Collage eine Fläche auf, die frei bleiben soll")
            .clicked()
        {
            cmds.push(Cmd::Draw);
        }
    });
}

/// Ein Hindernis: zugeklappt eine Zeile, aufgeklappt mit allen Werten.
fn obstacle(ui: &mut Ui, w: &mut Wall, i: usize, open: bool, cmds: &mut Vec<Cmd>) {
    let (ww, wh) = (w.w, w.h);
    let o = &mut w.obstacles[i];
    let name = if o.label.is_empty() {
        format!("Hindernis {}", i + 1)
    } else {
        o.label.clone()
    };
    let sub = if o.behind {
        "Fotos dahinter".to_string()
    } else {
        format!("{} cm Rand", fmt_cm(o.margin))
    };
    egui::Frame::new()
        .fill(if open {
            card_inner()
        } else {
            egui::Color32::TRANSPARENT
        })
        .stroke(Stroke::new(1.0, line()))
        .corner_radius(radius::S)
        .inner_margin(egui::Margin::same(sp::S as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Kopfzeile: Name · Rand, rechts Löschen (offen) und Pfeil
            let (r, resp) =
                ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            let p = ui.painter();
            let f = font(ts::BODY, W::Medium);
            let nw = kit::text_size(ui, &name, f.clone()).x.min(r.width() - 90.0);
            let shown = kit::fit_text(ui, &name, f.clone(), nw);
            p.text(
                pos2(r.left() + sp::XS, r.center().y),
                Align2::LEFT_CENTER,
                shown,
                f,
                text(),
            );
            p.text(
                pos2(r.left() + sp::XS + nw + sp::S, r.center().y),
                Align2::LEFT_CENTER,
                format!("· {sub}"),
                font(ts::SMALL, W::Regular),
                dim(),
            );
            kit::icon(
                p,
                pos2(r.right() - 10.0, r.center().y),
                if open {
                    icons::CARET_UP
                } else {
                    icons::CARET_DOWN
                },
                14.0,
                muted(),
            );
            if open {
                let tr =
                    Rect::from_center_size(pos2(r.right() - 40.0, r.center().y), vec2(28.0, 28.0));
                let d = ui
                    .interact(tr, ui.make_persistent_id(("obst_del", i)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Hindernis entfernen (Entf)");
                let t = kit::anim(ui, d.id, d.hovered());
                if t > 0.0 {
                    ui.painter()
                        .rect_filled(tr, radius::S, ctl_hover().gamma_multiply(t));
                }
                kit::icon(ui.painter(), tr.center(), icons::TRASH, 16.0, muted());
                if d.clicked() {
                    cmds.push(Cmd::RemoveObstacle(i));
                    return;
                }
            }
            if resp.clicked() {
                cmds.push(Cmd::SelectObstacle((!open).then_some(i)));
            }
            if !open {
                return;
            }
            ui.add_space(sp::XS);
            kit::row(ui, "Name", |ui| {
                ui.add_sized(
                    [ui.available_width(), kit::ROW_H],
                    egui::TextEdit::singleline(&mut o.label)
                        .hint_text("z. B. Sofa")
                        .align(egui::Align2::LEFT_CENTER),
                );
            });
            let half = (ui.available_width() - sp::S) / 2.0;
            let pair = |ui: &mut Ui, a: (&str, &mut f32, f32), b: (&str, &mut f32, f32)| {
                ui.horizontal(|ui| {
                    for (label, v, max) in [a, b] {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(
                                egui::RichText::new(label)
                                    .font(font(12.0, W::Regular))
                                    .color(muted()),
                            );
                            kit::num(ui, half, v, 0.0..=max, 0.2, "cm", kit::fmt_1, None);
                        });
                    }
                });
            };
            pair(
                ui,
                ("Links", &mut o.area.x, ww),
                ("Oben", &mut o.area.y, wh),
            );
            pair(
                ui,
                ("Breite", &mut o.area.w, ww),
                ("Höhe", &mut o.area.h, wh),
            );
            o.area.w = o.area.w.max(1.0);
            o.area.h = o.area.h.max(1.0);
            ui.add_space(sp::XS);
            if let Some(k) = kit::seg(
                ui,
                None,
                &["Rand lassen", "Fotos dahinter"],
                usize::from(o.behind),
            ) {
                o.behind = k == 1;
            }
            let behind = o.behind;
            kit::nested(ui, &format!("obst_margin{i}"), !behind, |ui| {
                kit::slider_row(
                    ui,
                    "Rand",
                    &mut o.margin,
                    0.0..=50.0,
                    0.5,
                    "cm",
                    kit::fmt_short,
                    None,
                );
            });
        });
}
