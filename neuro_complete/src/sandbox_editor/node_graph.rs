use eframe::egui;
use eframe::egui::{Sense};
use crate::Strings;
use super::context_menu;

#[allow(dead_code)]
pub fn show_node_graph(ui: &mut egui::Ui, strings: &Strings) {
    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.label("Node Graph Canvas");
        ui.separator();
        ui.label("TODO: Implement node graph functionality");
        
        // Allocate remaining space for the canvas area
        let remaining_rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(remaining_rect, Sense::click());
        
        response.context_menu(|ui| {
            context_menu::build_context_menu(ui, strings);
        });
        
        if ui.ui_contains_pointer() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Default);
        }
    });
    // TODO: Implement actual node graph logic with compatible egui version
}