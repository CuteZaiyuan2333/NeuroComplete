use eframe::egui::{self, Ui};
use crate::node_system::{NodeManager, NodeCategory};
use super::node_generator_ui::NodeGeneratorUI;
use super::draggable_node::DraggableNode;

pub fn show_content(ui: &mut Ui, selected_tab: &usize, node_manager: &mut NodeManager, generator_ui: &mut NodeGeneratorUI) {
    egui::ScrollArea::new([true, true]).show(ui, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            match *selected_tab {
                0 => show_node_category(ui, node_manager, NodeCategory::Basic),
                1 => show_node_category(ui, node_manager, NodeCategory::Common),
                2 => show_node_category(ui, node_manager, NodeCategory::Advanced),
                3 => show_node_category(ui, node_manager, NodeCategory::IO),
                4 => generator_ui.show(ui, node_manager),
                _ => { ui.label("Unknown Tab"); },
            }
        });
    });
}

fn show_node_category(ui: &mut Ui, node_manager: &mut NodeManager, category: NodeCategory) {
    ui.heading(category.as_str());
    ui.separator();
    
    let unlocked_nodes = node_manager.unlocked_nodes();
    if let Some(nodes) = unlocked_nodes.get(&category) {
        if nodes.is_empty() {
            ui.label("No components available in this category.");
            return;
        }
        
        // Add view mode selector
        ui.horizontal(|ui| {
            ui.label("View:");
            // For now, we'll use grid view by default
            ui.label("🔲 Grid");
        });
        ui.add_space(5.0);
        
        // Calculate grid layout
        let available_width = ui.available_width();
        let node_width = 100.0; // Width of each draggable node
        let spacing = 10.0;
        let columns = ((available_width + spacing) / (node_width + spacing)).floor().max(1.0) as usize;
        
        // Display nodes in a grid layout
        let mut current_row = Vec::new();
        let mut node_index = 0;
        
        for node in nodes {
            let draggable_node = DraggableNode::new((*node).clone(), category);
            current_row.push(draggable_node);
            
            // If we've filled a row or reached the end, render the row
            if current_row.len() >= columns || node_index == nodes.len() - 1 {
                ui.horizontal(|ui| {
                    for draggable in current_row.drain(..) {
                        draggable.draw_compact(ui);
                        ui.add_space(spacing);
                    }
                });
                ui.add_space(spacing);
            }
            
            node_index += 1;
        }
        
        ui.add_space(10.0);
        
        // Add a detailed view section for the hovered/selected node
        ui.separator();
        ui.label("💡 Tip: Drag nodes to the canvas or click to add at default position");
        
    } else {
        ui.label("Category not found.");
    }
}