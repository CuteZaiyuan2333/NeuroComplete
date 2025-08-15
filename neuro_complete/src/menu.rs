use eframe::egui;
use egui::{Align2, RichText, Vec2};

use crate::{Strings, AppState};

pub fn show_menu(ui: &mut egui::Ui, strings: &Strings, _frame: &mut eframe::Frame, state: &mut AppState) {
    //let dark_gray = egui::Color32::from_rgb(50, 50, 50);
    let good_looking_white = egui::Color32::from_rgb(200, 200, 200);
    ui.painter().rect_filled(ui.available_rect_before_wrap(), 0.0, good_looking_white);

    egui::Area::new("title_area")
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 10.0))
        .show(ui.ctx(), |ui| {
            ui.heading(RichText::new(&strings.title).size(96.9));
        });

    egui::Area::new("buttons_area")
        .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -10.0))
        .show(ui.ctx(), |ui| {
            ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(&strings.start_game).size(56.0)).fill(good_looking_white)).clicked() {
                    // TODO: Start game
                }
                if ui.add(egui::Button::new(RichText::new(&strings.sandbox_mode).size(56.0)).fill(good_looking_white)).clicked() {
                    *state = AppState::Sandbox;
                }
                if ui.add(egui::Button::new(RichText::new(&strings.settings).size(56.0)).fill(good_looking_white)).clicked() {
                    // TODO: Open settings
                }
                if ui.add(egui::Button::new(RichText::new(&strings.exit).size(56.0)).fill(good_looking_white)).clicked() {
                    std::process::exit(0);
                }
            });
        });
}