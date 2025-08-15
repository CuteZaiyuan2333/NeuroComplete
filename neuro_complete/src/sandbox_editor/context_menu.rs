use eframe::egui::{self, Ui, Rect, Pos2, Vec2, Color32, Stroke, Align};
use crate::Strings;
use super::node_graph_advanced::AdvancedNode;

pub struct ContextMenu {
    pub position: Option<Pos2>,
    pub copied_nodes: Vec<AdvancedNode>,
}

impl Default for ContextMenu {
    fn default() -> Self {
        Self {
            position: None,
            copied_nodes: Vec::new(),
        }
    }
}

impl ContextMenu {
    pub fn show(&mut self, position: Pos2) {
        self.position = Some(position);
    }
    
    pub fn hide(&mut self) {
        self.position = None;
    }
    
    pub fn is_visible(&self) -> bool {
        self.position.is_some()
    }
    
    #[allow(dead_code)]
    pub fn draw(&mut self, ui: &mut Ui, strings: &Strings, on_copy: impl Fn(), on_cut: impl Fn(), on_paste: impl Fn(Pos2), on_refresh: impl Fn()) -> bool {
        if let Some(menu_pos) = self.position {
            let menu_width = 120.0;
            let menu_height = 125.0;
            
            ui.allocate_ui_at_rect(
                Rect::from_min_size(menu_pos, Vec2::new(menu_width, menu_height)),
                |ui| {
                    egui::Frame::popup(ui.style())
                        .fill(Color32::WHITE)
                        .stroke(Stroke::new(1.0, Color32::from_gray(150)))
                        .shadow(egui::epaint::Shadow::small_dark())
                        .show(ui, |ui| {
                            ui.set_min_width(menu_width - 20.0);
                            ui.set_max_width(menu_width - 20.0);
                            
                            ui.with_layout(egui::Layout::top_down(Align::LEFT), |ui| {
                                if ui.add_sized([menu_width - 20.0, 25.0], egui::Button::new(&strings.copy)).clicked() {
                                    on_copy();
                                    self.position = None;
                                    return;
                                }
                                
                                if ui.add_sized([menu_width - 20.0, 25.0], egui::Button::new(&strings.cut)).clicked() {
                                    on_cut();
                                    self.position = None;
                                    return;
                                }
                                
                                if ui.add_sized([menu_width - 20.0, 25.0], egui::Button::new(&strings.paste)).clicked() {
                                    on_paste(menu_pos);
                                    self.position = None;
                                    return;
                                }
                                
                                ui.separator();
                                
                                if ui.add_sized([menu_width - 20.0, 25.0], egui::Button::new(&strings.refresh)).clicked() {
                                    on_refresh();
                                    self.position = None;
                                    return;
                                }
                            });
                        });
                },
            );
            
            // Check if clicked outside to close menu
            if ui.input(|i| i.pointer.any_click()) {
                let pointer_pos = ui.input(|i| i.pointer.interact_pos());
                if let Some(pos) = pointer_pos {
                    let menu_rect = Rect::from_min_size(menu_pos, Vec2::new(menu_width, menu_height));
                    if !menu_rect.contains(pos) {
                        self.position = None;
                        return true;
                    }
                }
            }
        }
        false
    }
    

    
    #[allow(dead_code)]
    pub fn paste_nodes(&self, paste_pos: Pos2, nodes: &mut Vec<AdvancedNode>) {
        if !self.copied_nodes.is_empty() {
            let offset = if let Some(first_copied) = self.copied_nodes.first() {
                paste_pos.to_vec2() - first_copied.position.to_vec2()
            } else {
                Vec2::ZERO
            };
            
            // Clear current selection
            for node in nodes.iter_mut() {
                node.selected = false;
            }
            
            // Paste nodes with new IDs
            for copied_node in &self.copied_nodes {
                let new_id = nodes.len();
                let mut new_node = copied_node.clone();
                new_node.id = new_id;
                new_node.position = copied_node.position + offset;
                new_node.selected = true;
                nodes.push(new_node);
            }
        }
    }
}

// Legacy function for backward compatibility
#[allow(dead_code)]
pub fn build_context_menu(ui: &mut egui::Ui, strings: &Strings) {
    if ui.button(&strings.paste).clicked() {
        // TODO: Implement paste functionality
        ui.close_menu();
    }
    if ui.button(&strings.copy).clicked() {
        // TODO: Implement copy functionality
        ui.close_menu();
    }
    ui.separator();
    if ui.button(&strings.refresh).clicked() {
        // TODO: Implement refresh functionality
        ui.close_menu();
    }
}