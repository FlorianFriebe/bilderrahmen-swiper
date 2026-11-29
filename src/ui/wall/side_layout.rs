//! Seitenleiste, Schritt 3 Layout, nach Wichtigkeit: oben die Art als vier Kacheln (Raster,
//! Reihen, Locker, Lückenlos), dann Karten für Format und Ausrichtung, Abstände, Sortierung
//! und unten „Mehr Einstellungen“. Jede Karte zeigt nur, was bei der gewählten Art wirkt.

use super::cmd::Cmd;
use super::*;
use crate::wall::{Arrange, Facing, Pattern, PrintSize, Sequence, Stack, Wall};

pub(super) fn show(app: &SwiperApp, ui: &mut Ui, w: &mut Wall, cmds: &mut Vec<Cmd>) {
    let sizes = app.sizes();
    arts(ui, w);
    ui.add_space(kit::CARD_GAP - kit::ROW_GAP);
    kit::card(ui, "Format & Ausrichtung", |ui| {
        super::side_formats::show(ui, w, sizes);
        ui.add_space(sp::XS);
        facing(ui, w, sizes);
    });
    kit::card(ui, "Abstände & Anordnung", |ui| spacing(ui, w));
    kit::card(ui, "Sortierung", |ui| sorting(ui, w, cmds));
    kit::more(ui, "wall_layout", |ui| {
        ui.add_space(sp::XS);
        extras(ui, w, sizes, cmds);
    });
}

/// Die vier Arten als gleich breite Kacheln mit kleinem Bild.
fn arts(ui: &mut Ui, w: &mut Wall) {
    const ARTS: [(Arrange, &str, &str); 4] = [
        (
            Arrange::Raster,
            "Raster",
            "Gleich große Felder in Spalten und Zeilen",
        ),
        (
            Arrange::Reihen,
            "Reihen",
            "Reihe für Reihe, quer und hochkant gemischt",
        ),
        (
            Arrange::Collage,
            "Locker",
            "Dicht gepackt mit kleinen Lücken, danach von Hand schieben",
        ),
        (
            Arrange::Lueckenlos,
            "Lückenlos",
            "Die ganze Fläche voller Fotos, die sich überlappen",
        ),
    ];
    let gap = sp::S;
    let tw = (ui.available_width() - gap * 3.0) / 4.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (a, label, tip) in ARTS {
            let (r, resp) = ui.allocate_exact_size(vec2(tw, 64.0), Sense::click());
            let resp = resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(tip);
            let on = w.arrange == a;
            let t = kit::anim(ui, resp.id, resp.hovered() && !on);
            let p = ui.painter();
            if on {
                kit::active_fill(p, r);
            } else {
                p.rect(
                    r,
                    radius::S,
                    kit::mix(ctl(), ctl_hover(), t),
                    Stroke::new(1.0, line()),
                    StrokeKind::Inside,
                );
            }
            let col = if on { text() } else { muted() };
            pictogram(
                p,
                Rect::from_center_size(pos2(r.center().x, r.top() + 24.0), vec2(30.0, 22.0)),
                a,
                col,
            );
            p.text(
                pos2(r.center().x, r.bottom() - 13.0),
                Align2::CENTER_CENTER,
                label,
                font(12.0, if on { W::Semibold } else { W::Medium }),
                col,
            );
            if resp.clicked() {
                w.arrange = a;
            }
        }
    });
}

/// Kleines Bild der Anordnung (30 × 22).
fn pictogram(p: &egui::Painter, r: Rect, a: Arrange, col: egui::Color32) {
    let rr = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(r.min + vec2(x, y), vec2(w, h));
    let boxes: &[(f32, f32, f32, f32)] = match a {
        Arrange::Raster => &[
            (0.0, 0.0, 8.0, 10.0),
            (11.0, 0.0, 8.0, 10.0),
            (22.0, 0.0, 8.0, 10.0),
            (0.0, 12.0, 8.0, 10.0),
            (11.0, 12.0, 8.0, 10.0),
            (22.0, 12.0, 8.0, 10.0),
        ],
        Arrange::Reihen => &[
            (0.0, 0.0, 12.0, 10.0),
            (14.0, 0.0, 6.0, 10.0),
            (22.0, 0.0, 8.0, 10.0),
            (0.0, 12.0, 6.0, 10.0),
            (8.0, 12.0, 12.0, 10.0),
            (22.0, 12.0, 8.0, 10.0),
        ],
        Arrange::Collage => &[
            (0.0, 1.0, 10.0, 8.0),
            (12.0, 0.0, 6.0, 11.0),
            (20.0, 3.0, 9.0, 7.0),
            (2.0, 12.0, 7.0, 9.0),
            (11.0, 14.0, 10.0, 7.0),
            (23.0, 12.0, 6.0, 9.0),
        ],
        Arrange::Lueckenlos => &[
            (0.0, 0.0, 12.0, 11.0),
            (10.0, 0.0, 10.0, 12.0),
            (18.0, 0.0, 12.0, 10.0),
            (0.0, 10.0, 9.0, 12.0),
            (8.0, 11.0, 12.0, 11.0),
            (18.0, 9.0, 12.0, 13.0),
        ],
    };
    let filled = a == Arrange::Lueckenlos;
    for (x, y, w, h) in boxes {
        let b = rr(*x, *y, *w, *h);
        if filled {
            p.rect(
                b,
                1,
                col.gamma_multiply(0.55),
                Stroke::new(1.0, card_bg()),
                StrokeKind::Inside,
            );
        } else {
            p.rect_filled(b, 1, col.gamma_multiply(0.8));
        }
    }
}

/// Ausrichtung als Auswahlliste; bei nur quadratischen Formaten ausgegraut.
fn facing(ui: &mut Ui, w: &mut Wall, sizes: &[PrintSize]) {
    let square = w.formats().iter().all(|(n, _)| {
        sizes
            .iter()
            .find(|s| s.name == *n)
            .is_some_and(|s| (s.short - s.long).abs() < 0.01)
    });
    kit::row(ui, "Ausrichtung", |ui| {
        kit::dropdown(ui, "wall_facing", w.facing.label(), !square, |ui| {
            for f in Facing::ALL {
                ui.selectable_value(&mut w.facing, f, f.label());
            }
        });
    });
    if square {
        kit::note(ui, "Bei quadratischen Formaten nicht relevant.");
    }
}

/// Abstände: Raster/Reihen/Locker mit Bildabstand, Lückenlos mit Überlappung von–bis.
fn spacing(ui: &mut Ui, w: &mut Wall) {
    if w.arrange == Arrange::Lueckenlos {
        let f = &mut w.fill;
        kit::row(ui, "Überlappung", |ui| {
            let vw = kit::VALUE_W + sp::M;
            let sw = ui.available_width() - vw - sp::S;
            kit::range_slider(
                ui,
                sw,
                &mut f.over_min,
                &mut f.over_max,
                0.0..=8.0,
                0.5,
                Some(warn()),
            )
            .on_hover_text("So weit liegen Fotos übereinander: mindestens bis höchstens");
            kit::value_box(
                ui,
                vw,
                &format!("{}–{} cm", fmt_cm(f.over_min), fmt_cm(f.over_max)),
            );
        });
    } else {
        let over = w.gap < -0.04;
        let tone = over.then(warn);
        kit::slider_row(
            ui,
            "Bildabstand",
            &mut w.gap,
            -6.0..=10.0,
            0.5,
            "cm",
            kit::fmt_short,
            tone,
        );
        // Muster nur, wenn Raster oder Reihen überlappen
        let pattern = over && w.arrange != Arrange::Collage;
        kit::nested(ui, "wall_pattern", pattern, |ui| {
            kit::row(ui, "Muster", |ui| {
                kit::dropdown(ui, "wall_pattern", w.pattern.label(), true, |ui| {
                    for p in Pattern::ALL {
                        ui.selectable_value(&mut w.pattern, p, p.label())
                            .on_hover_text(p.hint());
                    }
                });
            });
        });
    }
    kit::slider_row(
        ui,
        "Rand zur Wand",
        &mut w.margin,
        0.0..=50.0,
        0.5,
        "cm",
        kit::fmt_short,
        None,
    );
    if w.arrange == Arrange::Lueckenlos {
        let f = &mut w.fill;
        kit::row(ui, "Streuung", |ui| {
            let sw = ui.available_width() - kit::VALUE_W - sp::S;
            kit::slider(ui, sw, &mut f.wild, 0.0..=1.0, 0.05, None)
                .on_hover_text("Geordnet: fast in Reihen. Organisch: kreuz und quer.");
            let s = if f.wild < 0.3 {
                "geordnet"
            } else if f.wild < 0.7 {
                "locker"
            } else {
                "organisch"
            };
            kit::value_box(ui, kit::VALUE_W, s);
        });
    }
}

/// Reihenfolge (mit Würfel, wenn gemischt) und bei Lückenlos, was obenauf liegt.
fn sorting(ui: &mut Ui, w: &mut Wall, cmds: &mut Vec<Cmd>) {
    let random = w.sequence == Sequence::Gemischt || w.arrange == Arrange::Lueckenlos;
    ui.horizontal(|ui| {
        let sw = ui.available_width() - if random { kit::ROW_H + sp::S } else { 0.0 };
        let cur = Sequence::ALL
            .iter()
            .position(|s| *s == w.sequence)
            .unwrap_or(0);
        if let Some(i) = kit::seg(ui, Some(sw), &["Gewählt", "Datum", "Gemischt"], cur) {
            w.sequence = Sequence::ALL[i];
        }
        if random && kit::square_button(ui, icons::DICE, "Neu mischen", true).clicked() {
            cmds.push(Cmd::Shuffle);
        }
    });
    kit::note(ui, w.sequence.hint());
    if w.arrange == Arrange::Lueckenlos {
        ui.add_space(sp::XS);
        let f = &mut w.fill;
        kit::row(ui, "Obenauf", |ui| {
            kit::dropdown(ui, "wall_stack", f.stack.label(), true, |ui| {
                for s in Stack::ALL {
                    ui.selectable_value(&mut f.stack, s, s.label());
                }
            });
        });
    }
}

/// „Mehr Einstellungen“: weißer Rand, Hauptbild, bei Lückenlos Sichtbarkeit und Außenkanten.
fn extras(ui: &mut Ui, w: &mut Wall, sizes: &[PrintSize], cmds: &mut Vec<Cmd>) {
    kit::card(ui, "Abzug", |ui| {
        kit::slider_row(
            ui,
            "Weißer Rand",
            &mut w.border,
            0.0..=3.0,
            0.1,
            "cm",
            kit::fmt_short,
            None,
        );
        kit::note(
            ui,
            "Wie bei einem Sofortbild. Einzelne Fotos: in der Leiste am Foto.",
        );
    });
    kit::card(ui, "Hauptbild", |ui| match w.hero.clone() {
        Some(f) => {
            kit::row(ui, "Foto", |ui| {
                let name = crate::folders::file_name(&f);
                let f = font(ts::BODY, W::Medium);
                let bw = ui.available_width() - kit::ROW_H - sp::S;
                let shown = kit::fit_text(ui, &name, f.clone(), bw);
                ui.add_sized(
                    [bw, kit::ROW_H],
                    egui::Label::new(egui::RichText::new(shown).font(f)),
                );
                if kit::square_button(ui, icons::X, "Hauptbild lösen", true).clicked() {
                    cmds.push(Cmd::Hero(None));
                }
            });
            kit::row(ui, "Format", |ui| {
                kit::dropdown(ui, "wall_hero", &w.hero_size.clone(), true, |ui| {
                    for s in sizes {
                        ui.selectable_value(&mut w.hero_size, s.name.clone(), &s.name);
                    }
                });
            });
        }
        None => kit::note(
            ui,
            "Ein Lieblingsfoto groß in die Mitte: in der Leiste am Foto unter „Mehr“ wählen.",
        ),
    });
    if w.arrange == Arrange::Lueckenlos {
        kit::card(ui, "Lückenlos", |ui| {
            let f = &mut w.fill;
            let mut pct = f.min_visible * 100.0;
            if kit::slider_row(
                ui,
                "Sichtbar",
                &mut pct,
                30.0..=90.0,
                5.0,
                "%",
                kit::fmt_int,
                None,
            ) {
                f.min_visible = pct / 100.0;
            }
            kit::note(ui, "Von jedem Foto bleibt mindestens so viel zu sehen.");
            ui.add_space(sp::XS);
            kit::row(ui, "Außenkanten", |ui| {
                if let Some(k) =
                    kit::seg(ui, None, &["Bündig", "Ganze Fotos"], usize::from(!f.trim))
                {
                    f.trim = k == 0;
                }
            });
        });
    }
    let pins = w.pieces.iter().filter(|p| p.pinned).count();
    if pins > 0 {
        let label = if pins == 1 {
            "1 Pin lösen".to_string()
        } else {
            format!("Alle {pins} Pins lösen")
        };
        if kit::wide_button(ui, icons::PIN, &label, false).clicked() {
            cmds.push(Cmd::UnpinAll);
        }
    }
}
