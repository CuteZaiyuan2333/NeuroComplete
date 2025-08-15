use eframe::egui;
use eframe::egui::{Window, Id};
use std::fs;
use std::env;

pub fn show_readme_popup(ctx: &egui::Context, show: &mut bool, readme_content: &mut String) {
    let exe_path = env::current_exe().unwrap();
    let exe_dir = exe_path.parent().unwrap();
    let saves_dir = exe_dir.join("saves");
    let project_dir = saves_dir.join("prj1");
    fs::create_dir_all(&project_dir).expect("Failed to create project directory");
    let readme_path = project_dir.join("README.md");

    if readme_path.exists() {
        if readme_content.is_empty() {
            *readme_content = fs::read_to_string(&readme_path).expect("Failed to read README.md");
        }
    } else {
        fs::write(&readme_path, "").expect("Failed to create README.md");
        *readme_content = String::new();
    }

    let window_id = Id::new("readme_window");
    let mut edit_mode = ctx.memory(|mem| mem.data.get_temp::<bool>(window_id).unwrap_or(false));

    Window::new("README")
        .open(show)
        .resizable(true)
        .collapsible(false)
        .default_size([300.0, 240.0])
        .min_size([300.0, 200.0])
        .show(ctx, |ui| {
            ui.vertical(|ui| {
                if !edit_mode {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.label(readme_content.as_str());
                        });
                    if ui.button("Edit").clicked() {
                        edit_mode = true;
                    }
                } else {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.text_edit_multiline(readme_content);
                        });
                    if ui.button("Save").clicked() {
                        fs::write(&readme_path, readme_content).expect("Failed to save README.md");
                        edit_mode = false;
                    }
                }
            });
        });

    ctx.memory_mut(|mem| mem.data.insert_temp(window_id, edit_mode));
}