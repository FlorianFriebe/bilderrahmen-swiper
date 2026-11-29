//! Seitenleiste, Schritt 2 Fotos: welche Fotos in die Collage kommen, wie viele davon hängen
//! und der Weg zum Ändern (schon sortiert, ein Ordner oder für diese Collage aussuchen).

use super::cmd::Cmd;
use super::*;
use crate::wall::Wall;

pub(super) fn show(app: &SwiperApp, ui: &mut Ui, w: &mut Wall, cmds: &mut Vec<Cmd>) {
    let hung = w.pieces.iter().filter(|p| p.photo.is_some()).count();
    let all = w.photos.len();
    let off = w.photos.iter().filter(|p| p.off).count();
    kit::card(ui, "Fotos in der Collage", |ui| {
        let (big, small) = if all == 0 {
            ("Noch keine Fotos".to_string(), String::new())
        } else {
            (
                format!("{hung} von {all}"),
                "hängen in der Collage".to_string(),
            )
        };
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(big)
                    .font(font(ts::TITLE, W::Semibold))
                    .color(text()),
            );
            ui.label(egui::RichText::new(small).color(muted()));
        });
        if off > 0 {
            kit::note(
                ui,
                &format!("{off} abgenommen: sie liegen unten im Band und warten auf einen Platz."),
            );
        } else if all > hung {
            kit::note(
                ui,
                &format!(
                    "{} passen nicht mehr auf die Fläche: sie liegen unten im Band.",
                    all - hung
                ),
            );
        }
        ui.add_space(sp::XS);
        let label = if all == 0 {
            "Fotos holen"
        } else {
            "Fotos ändern oder dazunehmen"
        };
        let r = kit::wide_button(ui, icons::IMAGES, label, false)
            .on_hover_text("Schon sortiert, ein Ordner oder für diese Collage aussuchen");
        if r.clicked() && app.wall_scan.is_none() {
            cmds.push(Cmd::OpenPhotos(r.rect));
        }
    });
}
