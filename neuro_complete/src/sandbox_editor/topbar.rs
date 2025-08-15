use eframe::egui::{Align, Layout, Ui};
use crate::Strings;
use crate::AppState;

pub fn show_topbar(ui: &mut Ui, strings: &Strings, state: &mut AppState, show_readme: &mut bool) {
    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
        if ui.button(&strings.files).clicked() {
            // TODO: Open files menu
        }
        if ui.button(&strings.component).clicked() {
            // TODO: Save and enter component edit mode
        }
        if ui.button(&strings.readme).clicked() {
            *show_readme = true;
        }
        if ui.button(&strings.main_menu).clicked() {
            *state = AppState::Menu;
        }
    });
}