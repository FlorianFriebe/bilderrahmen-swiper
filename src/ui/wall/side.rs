//! Seitenleiste der Collage in drei Zonen: oben fest der Titel des Schritts mit dem Knopf zum
//! Einklappen, in der Mitte die Karten des Schritts (Fläche in `side_wall`, Fotos in
//! `side_photos`, Layout in `side_layout`, Export in `side_export`), unten fest der Hauptknopf.
//! Eingeklappt bleibt eine schmale Leiste mit den Schritten. Jede Änderung wirkt sofort, mit
//! einem Rückgängig-Schritt pro Änderung. Dazu kleine Bausteine für Popups an Fotos.

use super::cmd::{run, Cmd};
use super::*;
use crate::wall::Wall;

/// Höhe des Kopfs mit dem Titel.
const HEAD_H: f32 = 48.0;
/// Höhe des Hauptknopfs unten.
const NEXT_H: f32 = 44.0;

/// Fläche der Leiste: ruhig und deckend, mit feinem Rand.
fn frame(p: &egui::Painter, r: Rect) {
    p.rect(
        r,
        radius::L,
        surface(),
        Stroke::new(1.0, line()),
        StrokeKind::Inside,
    );
}

/// Eingeklappt: schmale Leiste mit dem Knopf zum Aufklappen und den vier Schritten.
pub(super) fn rail(app: &mut SwiperApp, ui: &mut Ui, r: Rect) {
    let p = ui.painter().clone();
    frame(&p, r);
    let b = Rect::from_center_size(
        pos2(r.center().x, r.top() + HEAD_H / 2.0),
        vec2(kit::ROW_H, kit::ROW_H),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(b));
    if kit::square_button(
        &mut child,
        icons::CARET_LEFT,
        "Einstellungen zeigen (Tab)",
        true,
    )
    .clicked()
    {
        app.wall_ui.side_hidden = false;
    }
    let mut y = r.top() + HEAD_H + sp::S;
    let cur = app.wall_ui.step;
    for s in Step::ALL {
        let c = pos2(r.center().x, y + 16.0);
        let hit = Rect::from_center_size(c, vec2(36.0, 36.0));
        let resp = ui
            .interact(
                hit,
                ui.make_persistent_id(("wall_rail", s.index())),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(s.label());
        let on = s == cur;
        let t = kit::anim(ui, resp.id, resp.hovered());
        if on {
            kit::active_fill(&p, hit);
        } else if t > 0.0 {
            p.rect_filled(hit, radius::S, ctl_hover().gamma_multiply(t));
        }
        p.text(
            c,
            Align2::CENTER_CENTER,
            (s.index() + 1).to_string(),
            font(ts::BODY, W::Semibold),
            if on { text() } else { muted() },
        );
        if resp.clicked() {
            app.wall_ui.go(s);
        }
        y += 40.0;
    }
}

pub(super) fn show(app: &mut SwiperApp, ui: &mut Ui, r: Rect) {
    let p = ui.painter().clone();
    frame(&p, r);
    let step = app.wall_ui.step;
    let head = Rect::from_min_size(r.min, vec2(r.width(), HEAD_H));
    head_row(app, ui, head);
    p.line_segment(
        [head.left_bottom(), head.right_bottom()],
        Stroke::new(1.0, line()),
    );
    let next_r = Rect::from_min_max(
        pos2(r.left() + sp::S, r.bottom() - NEXT_H - sp::S),
        pos2(r.right() - sp::S, r.bottom() - sp::S),
    );
    p.line_segment(
        [
            pos2(r.left(), next_r.top() - sp::S),
            pos2(r.right(), next_r.top() - sp::S),
        ],
        Stroke::new(1.0, line()),
    );
    let body = Rect::from_min_max(
        pos2(r.left() + sp::S, head.bottom() + 1.0),
        pos2(r.right() - sp::XS, next_r.top() - sp::S - 1.0),
    );
    let before = app.wall().clone();
    let mut w = before.clone();
    let mut cmds: Vec<Cmd> = vec![];
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
    kit::form_visuals(&mut child);
    egui::ScrollArea::vertical()
        .id_salt(("wall_side", step as u8))
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.add_space(sp::S);
            ui.set_width(body.width() - sp::S);
            match step {
                Step::Wand => super::side_wall::show(app, ui, &mut w, &mut cmds),
                Step::Fotos => super::side_photos::show(app, ui, &mut w, &mut cmds),
                Step::Layout => super::side_layout::show(app, ui, &mut w, &mut cmds),
                Step::Export => super::side_export::show(app, ui, &mut w, &mut cmds),
            }
            ui.add_space(sp::XS);
        });
    next_button(app, ui, next_r, &mut cmds);

    // Änderungen übernehmen: ein Rückgängig-Schritt, solange am selben Regler gezogen wird
    if w != before {
        if !app.wall_ui.editing {
            app.wall_checkpoint();
            app.wall_ui.editing = true;
        }
        let layout = layout_changed(&before, &w);
        *app.wall_mut() = w;
        if layout && before.frozen {
            app.wall_rearrange();
            app.toast_with_undo("Neu angeordnet. Rückgängig holt deine Anordnung zurück.".into());
        } else if layout {
            app.wall_rearrange();
        } else {
            app.wall_relayout();
        }
    } else if !ui.input(|i| i.pointer.any_down()) && !ui.ctx().egui_wants_keyboard_input() {
        app.wall_ui.editing = false;
    }
    for c in cmds {
        run(app, c);
    }
}

/// Kopf: Nummer und Name des Schritts, rechts der Knopf zum Einklappen.
fn head_row(app: &mut SwiperApp, ui: &mut Ui, head: Rect) {
    let step = app.wall_ui.step;
    let p = ui.painter();
    let x = head.left() + sp::L;
    p.text(
        pos2(x, head.center().y),
        Align2::LEFT_CENTER,
        format!("{}  {}", step.index() + 1, step.label()),
        font(ts::LABEL, W::Semibold),
        text(),
    );
    let b = Rect::from_center_size(
        pos2(head.right() - sp::M - kit::ROW_H / 2.0, head.center().y),
        vec2(kit::ROW_H, kit::ROW_H),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(b));
    if kit::square_button(
        &mut child,
        icons::CARET_RIGHT,
        "Einstellungen einklappen (Tab)",
        true,
    )
    .clicked()
    {
        app.wall_ui.side_hidden = true;
    }
}

/// Hauptknopf unten: zum nächsten Schritt oder, im Export, Druckdateien speichern.
fn next_button(app: &SwiperApp, ui: &mut Ui, r: Rect, cmds: &mut Vec<Cmd>) {
    match app.wall_ui.step.next() {
        Some(s) => {
            let label = format!("Weiter: {}", s.label());
            if kit::cta_in(ui, r, icons::ARROW_RIGHT, &label, true, true).clicked() {
                cmds.push(Cmd::Step(s));
            }
        }
        None => {
            let busy = app.wall_export.is_some();
            let has = app.wall().pieces.iter().any(|p| p.photo.is_some());
            let label = match app.wall_export_progress() {
                Some(f) => format!("Wird gespeichert … {} %", (f * 100.0) as u32),
                None => "Druckdateien speichern".to_string(),
            };
            if kit::cta_in(ui, r, icons::DOWNLOAD, &label, has && !busy, true)
                .on_hover_text("Druckdateien, Aufhängeplan und Einkaufsliste in einen Ordner")
                .clicked()
                && has
                && !busy
            {
                cmds.push(Cmd::Export);
            }
        }
    }
}

/// Ändert sich etwas, das die Anordnung bestimmt? Name, Maße, Hindernisse und die
/// Druck-Einstellungen nicht: von Hand angeordnet bleibt dann alles, wo es ist.
fn layout_changed(a: &Wall, b: &Wall) -> bool {
    a.gap != b.gap
        || a.size != b.size
        || a.margin != b.margin
        || a.arrange != b.arrange
        || a.pattern != b.pattern
        || a.facing != b.facing
        || a.sequence != b.sequence
        || a.hero_size != b.hero_size
        || a.fill != b.fill
}

// ------------------------------------------------------------------ Bausteine für Popups

/// Umschalter über die ganze Breite in einem Popup (mit Einzug).
pub(super) fn seg(ui: &mut Ui, labels: &[&str], sel: usize) -> Option<usize> {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let r = r.shrink2(vec2(sp::M, 0.0));
    ui.painter().rect(
        r,
        radius::S,
        ctl(),
        Stroke::new(1.0, line()),
        StrokeKind::Inside,
    );
    let labels: Vec<String> = labels.iter().map(|s| s.to_string()).collect();
    kit::segmented_bare(ui, r.shrink(2.0), &labels, Some(sel))
}

/// Eingabefeld für Zentimeter mit deutschem Komma („10,2 cm“).
pub(super) fn cm(
    v: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    speed: f64,
) -> egui::DragValue<'_> {
    egui::DragValue::new(v)
        .range(range)
        .speed(speed)
        .custom_formatter(|v, _| format!("{} cm", fmt_cm(v as f32)))
        .custom_parser(|t| {
            t.trim()
                .trim_end_matches("cm")
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
        })
}

/// Regler für den weißen Rand (0 bis 3 cm) in einem Popup.
pub(super) fn border_slider(ui: &mut Ui, b: &mut f32) -> egui::Response {
    ui.spacing_mut().slider_width = 96.0;
    ui.add(
        egui::Slider::new(b, 0.0..=3.0)
            .step_by(0.1)
            .custom_formatter(|v, _| {
                if v < 0.05 {
                    "ohne".into()
                } else {
                    format!("{} cm", fmt_cm(v as f32))
                }
            }),
    )
}
