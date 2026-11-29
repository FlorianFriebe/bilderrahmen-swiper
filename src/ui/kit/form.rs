//! Bausteine für Einstellungen in Seitenleisten (Studio-Stil): Karte, eingerückter Bereich,
//! Zeile mit Beschriftung, Zahlenfeld mit Einheit, Regler (auch mit zwei Griffen), Schalter,
//! Auswahl-Zeile, Segmente, Knöpfe und „Mehr Einstellungen“. Alle Felder sind gleich hoch
//! ([`ROW_H`]) und enden an derselben rechten Kante.

use std::ops::RangeInclusive;

use super::*;

/// Höhe jeder Zeile und jedes Feldes.
pub const ROW_H: f32 = 32.0;
/// Breite der Beschriftung links in einer Zeile.
pub const LABEL_W: f32 = 110.0;
/// Breite der Wertfelder rechts neben einem Regler.
pub const VALUE_W: f32 = 72.0;
/// Innenabstand einer Karte.
pub const CARD_PAD: f32 = 12.0;
/// Abstand zwischen zwei Karten.
pub const CARD_GAP: f32 = 12.0;
/// Abstand zwischen Zeilen in einer Karte.
pub const ROW_GAP: f32 = 6.0;
const KNOB: f32 = 14.0;

/// Formatiert einen Zahlenwert für ein Feld (ohne Einheit).
pub type NumFmt = fn(f64) -> String;

/// Ganze Zahl („3“).
pub fn fmt_int(v: f64) -> String {
    format!("{}", v.round() as i64)
}

/// Eine Nachkommastelle mit Komma („74,0“).
pub fn fmt_1(v: f64) -> String {
    format!("{v:.1}").replace('.', ",")
}

/// Bis zu einer Nachkommastelle, ohne „,0“ („200“, „10,2“).
pub fn fmt_short(v: f64) -> String {
    let s = fmt_1(v);
    s.strip_suffix(",0").map(str::to_string).unwrap_or(s)
}

fn parse_de(t: &str) -> Option<f64> {
    let t: String = t
        .trim()
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, ',' | '.' | '-' | '−'))
        .collect();
    t.replace(',', ".").replace('−', "-").parse::<f64>().ok()
}

/// Widgets in der Leiste (Auswahllisten, Textfelder) im ruhigen Stil zeichnen.
pub fn form_visuals(ui: &mut Ui) {
    let v = ui.visuals_mut();
    for (w, fill, stroke) in [
        (&mut v.widgets.inactive, ctl(), line()),
        (&mut v.widgets.hovered, ctl_hover(), line_active()),
        (&mut v.widgets.active, ctl_active(), line_active()),
        (&mut v.widgets.open, ctl_active(), line_active()),
    ] {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::new(1.0, stroke);
        w.corner_radius = radius::S.into();
    }
    v.extreme_bg_color = ctl();
    v.text_edit_bg_color = Some(ctl());
    v.selection.bg_fill = ctl_active();
    v.selection.stroke = Stroke::new(1.0, text());
    ui.spacing_mut().item_spacing = vec2(sp::S, ROW_GAP);
    ui.spacing_mut().interact_size.y = ROW_H;
}

/// Kleine Überschrift in Versalien.
pub fn form_title(ui: &mut Ui, title: &str) {
    ui.label(
        egui::RichText::new(title.to_uppercase())
            .font(font(ts::CAPTION, W::Semibold))
            .color(muted())
            .extra_letter_spacing(0.8),
    );
    ui.add_space(2.0);
}

/// Karte mit Titel: zusammengehörige Einstellungen (Ebene 2).
pub fn card(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(card_bg())
        .stroke(Stroke::new(1.0, line()))
        .corner_radius(radius::M)
        .inner_margin(egui::Margin::same(CARD_PAD as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !title.is_empty() {
                form_title(ui, title);
            }
            add(ui);
        });
    ui.add_space(CARD_GAP - ROW_GAP);
}

/// Eingerückter Bereich in einer Karte für Einstellungen, die nur unter einer Bedingung
/// gelten (Ebene 3). Erscheint sanft, wenn `show` wahr wird.
pub fn nested(ui: &mut Ui, id: &str, show: bool, add: impl FnOnce(&mut Ui)) {
    let t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id(("nested", id)),
        show,
        motion::NORMAL,
    );
    if t <= 0.0 {
        return;
    }
    ui.scope(|ui| {
        ui.set_opacity(t);
        let resp = egui::Frame::new()
            .fill(card_inner())
            .corner_radius(radius::S)
            .inner_margin(egui::Margin {
                left: (sp::M) as i8,
                right: sp::S as i8,
                top: sp::S as i8,
                bottom: sp::S as i8,
            })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                add(ui);
            })
            .response;
        let r = resp.rect;
        ui.painter().line_segment(
            [
                pos2(r.left() + 1.0, r.top() + sp::S),
                pos2(r.left() + 1.0, r.bottom() - sp::S),
            ],
            Stroke::new(2.0, line_active()),
        );
    });
}

/// Zeile: Beschriftung links, Inhalt füllt den Rest.
pub fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(ROW_H);
        let (r, _) = ui.allocate_exact_size(vec2(LABEL_W, ROW_H), Sense::hover());
        let f = font(ts::BODY, W::Regular);
        let shown = fit_text(ui, label, f.clone(), LABEL_W - sp::XS);
        ui.painter().text(
            pos2(r.left(), r.center().y),
            Align2::LEFT_CENTER,
            shown,
            f,
            muted(),
        );
        add(ui);
    });
}

/// Grauer Hinweis unter einem Feld (eine Zeile, bricht nur, wenn es sein muss).
pub fn note(ui: &mut Ui, s: &str) {
    ui.add(
        egui::Label::new(
            egui::RichText::new(s)
                .font(font(12.0, W::Regular))
                .color(dim()),
        )
        .wrap(),
    );
}

/// Zahlenfeld mit fester Einheit rechts im Feld („cm“, „mm“, „%“).
#[allow(clippy::too_many_arguments)]
pub fn num(
    ui: &mut Ui,
    w: f32,
    v: &mut f32,
    range: RangeInclusive<f32>,
    speed: f64,
    unit: &str,
    fmt: NumFmt,
    tone: Option<Color32>,
) -> Response {
    let (r, _) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::hover());
    let hover = ui.rect_contains_pointer(r);
    ui.painter().rect(
        r,
        radius::S,
        ctl(),
        Stroke::new(1.0, if hover { line_active() } else { line() }),
        StrokeKind::Inside,
    );
    let uf = font(ts::SMALL, W::Regular);
    let uw = if unit.is_empty() {
        0.0
    } else {
        text_size(ui, unit, uf.clone()).x + sp::S
    };
    if !unit.is_empty() {
        ui.painter().text(
            pos2(r.right() - sp::S, r.center().y),
            Align2::RIGHT_CENTER,
            unit,
            uf,
            dim(),
        );
    }
    let inner = Rect::from_min_max(
        pos2(r.left() + 2.0, r.top() + 1.0),
        pos2(r.right() - uw - 2.0, r.bottom() - 1.0),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
    let vis = child.visuals_mut();
    for wv in [
        &mut vis.widgets.inactive,
        &mut vis.widgets.hovered,
        &mut vis.widgets.active,
    ] {
        wv.bg_fill = Color32::TRANSPARENT;
        wv.weak_bg_fill = Color32::TRANSPARENT;
        wv.bg_stroke = Stroke::NONE;
        wv.fg_stroke.color = tone.unwrap_or(text());
    }
    vis.override_text_color = Some(tone.unwrap_or(text()));
    let mut x = *v as f64;
    let resp = child.add_sized(
        inner.size(),
        egui::DragValue::new(&mut x)
            .range(*range.start() as f64..=*range.end() as f64)
            .speed(speed)
            .custom_formatter(move |x, _| fmt(x))
            .custom_parser(parse_de),
    );
    if resp.changed() {
        *v = x as f32;
    }
    resp
}

/// Feld nur zum Anzeigen (z. B. „locker“ neben einem Regler).
pub fn value_box(ui: &mut Ui, w: f32, s: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::hover());
    ui.painter().rect(
        r,
        radius::S,
        ctl(),
        Stroke::new(1.0, line()),
        StrokeKind::Inside,
    );
    let f = font(ts::SMALL, W::Medium);
    let shown = fit_text(ui, s, f.clone(), w - sp::S);
    ui.painter()
        .text(r.center(), Align2::CENTER_CENTER, shown, f, text());
}

fn track(r: Rect) -> Rect {
    Rect::from_min_max(
        pos2(r.left() + KNOB / 2.0, r.center().y - 2.0),
        pos2(r.right() - KNOB / 2.0, r.center().y + 2.0),
    )
}

fn snap(v: f32, range: &RangeInclusive<f32>, step: f32) -> f32 {
    let v = if step > 0.0 {
        (v / step).round() * step
    } else {
        v
    };
    v.clamp(*range.start(), *range.end())
}

fn knob(p: &Painter, c: Pos2, hot: bool) {
    p.circle_filled(c + vec2(0.0, 1.0), KNOB / 2.0, pal::shadow());
    p.circle(
        c,
        KNOB / 2.0,
        text(),
        Stroke::new(if hot { 3.0 } else { 0.0 }, line_active()),
    );
}

/// Regler über die Breite `w`. Liegt 0 im Bereich, zeigt ein Strich die Null, und der
/// gefüllte Teil beginnt dort. `tone` färbt den gefüllten Teil (z. B. Überlappen).
pub fn slider(
    ui: &mut Ui,
    w: f32,
    v: &mut f32,
    range: RangeInclusive<f32>,
    step: f32,
    tone: Option<Color32>,
) -> Response {
    let (r, mut resp) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::click_and_drag());
    let resp_hover = resp.hovered() || resp.dragged();
    let (lo, hi) = (*range.start(), *range.end());
    let t = track(r);
    let x_of = |v: f32| t.left() + (v - lo) / (hi - lo).max(1e-6) * t.width();
    if let Some(p) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.clicked() {
            let f = ((p.x - t.left()) / t.width()).clamp(0.0, 1.0);
            let nv = snap(lo + f * (hi - lo), &range, step);
            if nv != *v {
                *v = nv;
                resp.mark_changed();
            }
        }
    }
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    p.rect_filled(t, 2, ctl_active());
    let zero = lo < 0.0 && hi > 0.0;
    let from = if zero { x_of(0.0) } else { t.left() };
    let at = x_of(v.clamp(lo, hi));
    let fill = Rect::from_min_max(pos2(from.min(at), t.top()), pos2(from.max(at), t.bottom()));
    p.rect_filled(fill, 2, tone.unwrap_or(ctl_on()));
    if zero {
        let x = x_of(0.0);
        p.line_segment(
            [pos2(x, t.top() - 5.0), pos2(x, t.bottom() + 5.0)],
            Stroke::new(1.0, dim()),
        );
    }
    knob(p, pos2(at, t.center().y), resp_hover);
    resp
}

/// Regler mit zwei Griffen (von–bis).
pub fn range_slider(
    ui: &mut Ui,
    w: f32,
    lo_v: &mut f32,
    hi_v: &mut f32,
    range: RangeInclusive<f32>,
    step: f32,
    tone: Option<Color32>,
) -> Response {
    let (r, mut resp) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::click_and_drag());
    let (lo, hi) = (*range.start(), *range.end());
    let t = track(r);
    let x_of = |v: f32| t.left() + (v - lo) / (hi - lo).max(1e-6) * t.width();
    let which = resp.id.with("which");
    if let Some(p) = resp.interact_pointer_pos() {
        if resp.drag_started() || resp.clicked() {
            let upper = (p.x - x_of(*hi_v)).abs() < (p.x - x_of(*lo_v)).abs()
                || (*lo_v == *hi_v && p.x > x_of(*hi_v));
            ui.data_mut(|d| d.insert_temp(which, upper));
        }
        if resp.dragged() || resp.clicked() {
            let upper = ui.data(|d| d.get_temp::<bool>(which)).unwrap_or(true);
            let f = ((p.x - t.left()) / t.width()).clamp(0.0, 1.0);
            let nv = snap(lo + f * (hi - lo), &range, step);
            if upper {
                let nv = nv.max(*lo_v);
                if nv != *hi_v {
                    *hi_v = nv;
                    resp.mark_changed();
                }
            } else {
                let nv = nv.min(*hi_v);
                if nv != *lo_v {
                    *lo_v = nv;
                    resp.mark_changed();
                }
            }
        }
    }
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let hot = resp.hovered() || resp.dragged();
    let p = ui.painter();
    p.rect_filled(t, 2, ctl_active());
    let (a, b) = (x_of(*lo_v), x_of(*hi_v));
    p.rect_filled(
        Rect::from_min_max(pos2(a, t.top()), pos2(b, t.bottom())),
        2,
        tone.unwrap_or(ctl_on()),
    );
    knob(p, pos2(a, t.center().y), hot);
    knob(p, pos2(b, t.center().y), hot);
    resp
}

/// Zeile: Beschriftung, Regler, Wertfeld mit Einheit. `true`, wenn sich der Wert ändert.
#[allow(clippy::too_many_arguments)]
pub fn slider_row(
    ui: &mut Ui,
    label: &str,
    v: &mut f32,
    range: RangeInclusive<f32>,
    step: f32,
    unit: &str,
    fmt: NumFmt,
    tone: Option<Color32>,
) -> bool {
    let mut changed = false;
    row(ui, label, |ui| {
        let w = ui.available_width() - VALUE_W - sp::S;
        changed |= slider(ui, w, v, range.clone(), step, tone).changed();
        changed |= num(ui, VALUE_W, v, range, step as f64 / 4.0, unit, fmt, tone).changed();
    });
    changed
}

/// Schalter (an/aus) ohne Beschriftung.
pub fn switch(ui: &mut Ui, r: Rect, on: bool) -> Response {
    let resp = ui
        .interact(
            r,
            ui.make_persistent_id(("switch", r.min.x as i32, r.min.y as i32)),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("on"), on, motion::FAST);
    let p = ui.painter();
    let track = Rect::from_center_size(r.center(), vec2(34.0, 20.0));
    p.rect_filled(track, 10, mix(ctl_active(), ctl_on(), t));
    let x = track.left() + 10.0 + t * 14.0;
    p.circle_filled(
        pos2(x, track.center().y),
        7.0,
        mix(muted(), pal::surface(), t),
    );
    resp
}

/// Zeile mit Text links und Schalter rechts. `true`, wenn umgeschaltet wurde.
pub fn toggle_row(ui: &mut Ui, label: &str, on: &mut bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    let f = font(ts::BODY, W::Regular);
    let shown = fit_text(ui, label, f.clone(), r.width() - 48.0);
    ui.painter().text(
        pos2(r.left(), r.center().y),
        Align2::LEFT_CENTER,
        shown,
        f,
        text(),
    );
    let sr = Rect::from_min_max(pos2(r.right() - 40.0, r.top()), r.max);
    let s = switch(ui, sr, *on);
    if s.clicked() || resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        *on = !*on;
        return true;
    }
    false
}

/// Auswahl-Zeile (Radio) mit Titel und kurzer Erklärung darunter.
pub fn radio_row(ui: &mut Ui, title: &str, sub: &str, on: bool) -> Response {
    let h = if sub.is_empty() { ROW_H } else { 44.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let t = anim(ui, resp.id, resp.hovered());
    let p = ui.painter();
    if t > 0.0 {
        p.rect_filled(
            r.expand2(vec2(4.0, 0.0)),
            radius::S,
            ctl().gamma_multiply(t),
        );
    }
    let c = pos2(r.left() + 8.0, r.top() + 16.0);
    p.circle_stroke(
        c,
        7.0,
        Stroke::new(1.5, if on { text() } else { line_active() }),
    );
    if on {
        p.circle_filled(c, 3.5, text());
    }
    let x = r.left() + 26.0;
    p.text(
        pos2(x, r.top() + 16.0),
        Align2::LEFT_CENTER,
        title,
        font(ts::BODY, if on { W::Medium } else { W::Regular }),
        text(),
    );
    if !sub.is_empty() {
        let f = font(12.0, W::Regular);
        let shown = fit_text(ui, sub, f.clone(), r.right() - x);
        p.text(
            pos2(x, r.top() + 33.0),
            Align2::LEFT_CENTER,
            shown,
            f,
            dim(),
        );
    }
    resp
}

/// Segmente über die volle Breite (oder `w`), neutral.
pub fn seg(ui: &mut Ui, w: Option<f32>, labels: &[&str], sel: usize) -> Option<usize> {
    let w = w.unwrap_or(ui.available_width());
    let (r, _) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::hover());
    ui.painter().rect(
        r,
        radius::S,
        ctl(),
        Stroke::new(1.0, line()),
        StrokeKind::Inside,
    );
    let labels: Vec<String> = labels.iter().map(|s| s.to_string()).collect();
    segmented_bare(ui, r.shrink(2.0), &labels, Some(sel))
}

/// Auswahlliste über die verfügbare Breite.
pub fn dropdown(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    selected: &str,
    enabled: bool,
    items: impl FnOnce(&mut Ui),
) {
    let w = ui.available_width();
    ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt(id)
            .width(w)
            .height(320.0)
            .selected_text(selected)
            .show_ui(ui, items);
    });
}

/// Knopf über die volle Breite, neutral (z. B. „+ Hindernis zeichnen“).
pub fn wide_button(ui: &mut Ui, glyph: &str, label: &str, on: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let t = anim(ui, resp.id, resp.hovered());
    let p = ui.painter();
    p.rect(
        r,
        radius::S,
        if on {
            ctl_active()
        } else {
            mix(ctl(), ctl_hover(), t)
        },
        Stroke::new(1.0, if on || t > 0.5 { line_active() } else { line() }),
        StrokeKind::Inside,
    );
    let f = font(ts::BODY, W::Medium);
    let lw = text_size(ui, label, f.clone()).x;
    let gw = if glyph.is_empty() { 0.0 } else { 16.0 + sp::S };
    let x = r.center().x - (lw + gw) / 2.0;
    if !glyph.is_empty() {
        icon(p, pos2(x + 8.0, r.center().y), glyph, 16.0, text());
    }
    p.text(
        pos2(x + gw, r.center().y),
        Align2::LEFT_CENTER,
        label,
        f,
        text(),
    );
    resp
}

/// Leiser Knopf ohne Fläche (z. B. „+ Weiteres Format mischen“), linksbündig.
pub fn ghost_button(ui: &mut Ui, glyph: &str, label: &str) -> Response {
    let f = font(ts::BODY, W::Medium);
    let w = text_size(ui, label, f.clone()).x + 16.0 + sp::S + sp::S * 2.0;
    let (r, resp) = ui.allocate_exact_size(vec2(w, 28.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let t = anim(ui, resp.id, resp.hovered());
    let p = ui.painter();
    if t > 0.0 {
        p.rect_filled(r, radius::S, ctl().gamma_multiply(t));
    }
    let col = mix(muted(), text(), t);
    icon(
        p,
        pos2(r.left() + sp::S + 8.0, r.center().y),
        glyph,
        16.0,
        col,
    );
    p.text(
        pos2(r.left() + sp::S + 16.0 + sp::S, r.center().y),
        Align2::LEFT_CENTER,
        label,
        f,
        col,
    );
    resp
}

/// Kleiner Symbol-Knopf (Papierkorb, Würfel, Tauschen), so hoch wie eine Zeile.
pub fn square_button(ui: &mut Ui, glyph: &str, tip: &str, enabled: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ROW_H, ROW_H), Sense::click());
    let resp = resp.on_hover_text(tip);
    let resp = if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    };
    let t = anim(ui, resp.id, resp.hovered() && enabled);
    let p = ui.painter();
    p.rect(
        r,
        radius::S,
        mix(ctl(), ctl_hover(), t),
        Stroke::new(1.0, if t > 0.5 { line_active() } else { line() }),
        StrokeKind::Inside,
    );
    icon(
        p,
        r.center(),
        glyph,
        16.0,
        if enabled { text() } else { disabled() },
    );
    resp
}

/// Aufklappbarer Bereich „Mehr Einstellungen“ am Ende eines Schritts, zu Beginn zu.
pub fn more(ui: &mut Ui, id: &str, add: impl FnOnce(&mut Ui)) {
    let state_id = ui.make_persistent_id(("form_more", id));
    let mut st =
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), state_id, false);
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if resp.clicked() {
        st.toggle(ui);
    }
    let open = st.openness(ui.ctx());
    let t = anim(ui, resp.id, resp.hovered());
    let col = mix(muted(), text(), t);
    let p = ui.painter();
    // Pfeil nach rechts, dreht sich beim Aufklappen nach unten
    let c = pos2(r.left() + sp::M + 6.0, r.center().y);
    let rot = egui::emath::Rot2::from_angle(open * std::f32::consts::FRAC_PI_2);
    let pts: Vec<Pos2> = [vec2(-2.0, -4.0), vec2(2.0, 0.0), vec2(-2.0, 4.0)]
        .into_iter()
        .map(|v| c + rot * v)
        .collect();
    p.add(egui::Shape::line(pts, Stroke::new(1.5, col)));
    p.text(
        pos2(r.left() + sp::M + 16.0 + sp::XS, r.center().y),
        Align2::LEFT_CENTER,
        "Mehr Einstellungen",
        font(ts::BODY, W::Medium),
        col,
    );
    st.show_body_unindented(ui, add);
}
