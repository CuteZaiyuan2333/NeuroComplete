use eframe::egui::Ui;

pub fn show_buttons(ui: &mut Ui, selected_tab: &mut usize) {
    ui.vertical(|ui| {
        let button_labels = ["Built-in Nodes", "Pre-encapsulated", "Programs/Modules", "Player Components", "Generator"];
        for (i, label) in button_labels.iter().enumerate() {
            if ui.selectable_label(*selected_tab == i, *label).clicked() {
                *selected_tab = i;
            }
        }
    });
}

// TODO: Implement detailed content for each tab