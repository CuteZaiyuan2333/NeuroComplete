use eframe::egui::{self, Ui, Sense, Pos2, Vec2, Color32, Stroke, Response, CursorIcon};
use crate::node_system::{NodeDefinition, NodeCategory};
use super::node_graph_advanced::NodeType;
use serde::{Serialize, Deserialize};

/// Data structure for drag and drop payload
#[derive(Clone, Serialize, Deserialize)]
pub struct NodeDragPayload {
    pub definition: NodeDefinition,
    pub category: NodeCategory,
}

/// A visual representation of a node that can be dragged from the palette to the canvas
pub struct DraggableNode {
    pub definition: NodeDefinition,
    pub category: NodeCategory,
    #[allow(dead_code)]
    pub size: Vec2,
}

impl DraggableNode {
    pub fn new(definition: NodeDefinition, category: NodeCategory) -> Self {
        Self {
            definition,
            category,
            size: Vec2::new(120.0, 80.0), // Compact size for palette
        }
    }
    
    /// Draw the draggable node in the palette
    #[allow(dead_code)]
    pub fn draw(&self, ui: &mut Ui) -> Response {
        let desired_size = self.size;
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());
        
        // Determine node type based on category
        let node_type = match self.category {
            NodeCategory::Basic => NodeType::Input,
            NodeCategory::Common => NodeType::Process,
            NodeCategory::Advanced => NodeType::Process,
            NodeCategory::IO => NodeType::Output,
        };
        
        // Determine colors based on node type
        let fill_color = if response.hovered() {
            match node_type {
                NodeType::Input => Color32::from_rgb(120, 180, 120),
                NodeType::Process => Color32::from_rgb(140, 140, 170),
                NodeType::Output => Color32::from_rgb(170, 120, 120),
                NodeType::Math => Color32::from_rgb(170, 170, 120),
                NodeType::Logic => Color32::from_rgb(170, 120, 170),
            }
        } else {
            match node_type {
                NodeType::Input => Color32::from_rgb(100, 150, 100),
                NodeType::Process => Color32::from_rgb(120, 120, 150),
                NodeType::Output => Color32::from_rgb(150, 100, 100),
                NodeType::Math => Color32::from_rgb(150, 150, 100),
                NodeType::Logic => Color32::from_rgb(150, 100, 150),
            }
        };
        
        let border_color = if response.hovered() {
            Color32::WHITE
        } else {
            Color32::from_gray(180)
        };
        
        // Draw node background
        ui.painter().rect(
            rect,
            egui::Rounding::same(4.0),
            fill_color,
            Stroke::new(1.5, border_color),
        );
        
        // Draw title
        let font_id = egui::FontId::proportional(11.0);
        ui.painter().text(
            rect.center_top() + Vec2::new(0.0, 8.0),
            egui::Align2::CENTER_TOP,
            &self.definition.name,
            font_id,
            Color32::WHITE,
        );
        
        // Draw simplified ports
        let port_radius = 3.0;
        
        // Input ports on the left
        let input_count = self.definition.inputs.len().max(1);
        for i in 0..input_count.min(3) { // Show max 3 ports in preview
            let y_offset = (i as f32 + 1.0) * rect.height() / (input_count.min(3) as f32 + 1.0);
            let port_pos = Pos2::new(rect.left(), rect.top() + y_offset);
            ui.painter().circle_filled(port_pos, port_radius, Color32::from_rgb(100, 200, 100));
        }
        
        // Output ports on the right
        let output_count = self.definition.outputs.len().max(1);
        for i in 0..output_count.min(3) { // Show max 3 ports in preview
            let y_offset = (i as f32 + 1.0) * rect.height() / (output_count.min(3) as f32 + 1.0);
            let port_pos = Pos2::new(rect.right(), rect.top() + y_offset);
            ui.painter().circle_filled(port_pos, port_radius, Color32::from_rgb(200, 100, 100));
        }
        
        // Show port count if more than 3
        if input_count > 3 || output_count > 3 {
            let info_text = format!("{}→{}", input_count, output_count);
            ui.painter().text(
                rect.center_bottom() + Vec2::new(0.0, -8.0),
                egui::Align2::CENTER_BOTTOM,
                &info_text,
                egui::FontId::proportional(9.0),
                Color32::from_gray(200),
            );
        }
        
        // Handle cursor changes
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        
        if response.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        
        // Begin drag-and-drop when dragging starts
        if response.drag_started() {
            let payload = NodeDragPayload { definition: self.definition.clone(), category: self.category.clone() };
            ui.output_mut(|o| o.cursor_icon = CursorIcon::Grabbing);
            let drag_id = egui::Id::new("draggable_node");
            ui.ctx().memory_mut(|mem| mem.data.insert_temp(drag_id, payload));
        }

        // If dropping within the same panel, fall back to old behavior
        if response.drag_released() {
            ui.ctx().set_cursor_icon(CursorIcon::Default);
            // Clear potential drag payload to avoid stale state
            let drag_id = egui::Id::new("draggable_node");
            ui.ctx().memory_mut(|mem| mem.data.remove::<NodeDragPayload>(drag_id));
            // Do NOT add node here; canvas handles drop when hovered
        }

        // Handle click - add node to canvas at default position
        if response.clicked() && !response.dragged() {
            super::node_graph_advanced::add_node_to_canvas(&self.definition);
            println!("Added node '{}' to canvas", self.definition.name);
        }

        response
    }
    
    /// Draw a compact version for grid layout
    pub fn draw_compact(&self, ui: &mut Ui) -> Response {
        let compact_size = Vec2::new(90.0, 60.0);
        let (rect, response) = ui.allocate_exact_size(compact_size, Sense::click_and_drag());
        
        // Determine node type
        let node_type = match self.category {
            NodeCategory::Basic => NodeType::Input,
            NodeCategory::Common => NodeType::Process,
            NodeCategory::Advanced => NodeType::Process,
            NodeCategory::IO => NodeType::Output,
        };
        
        // Colors
        let fill_color = if response.hovered() {
            match node_type {
                NodeType::Input => Color32::from_rgb(120, 180, 120),
                NodeType::Process => Color32::from_rgb(140, 140, 170),
                NodeType::Output => Color32::from_rgb(170, 120, 120),
                NodeType::Math => Color32::from_rgb(170, 170, 120),
                NodeType::Logic => Color32::from_rgb(170, 120, 170),
            }
        } else {
            match node_type {
                NodeType::Input => Color32::from_rgb(100, 150, 100),
                NodeType::Process => Color32::from_rgb(120, 120, 150),
                NodeType::Output => Color32::from_rgb(150, 100, 100),
                NodeType::Math => Color32::from_rgb(150, 150, 100),
                NodeType::Logic => Color32::from_rgb(150, 100, 150),
            }
        };
        
        // Draw background
        ui.painter().rect(
            rect,
            egui::Rounding::same(3.0),
            fill_color,
            Stroke::new(1.0, Color32::from_gray(160)),
        );
        
        // Draw title (truncated if needed)
        let title = if self.definition.name.len() > 10 {
            format!("{}...", &self.definition.name[..7])
        } else {
            self.definition.name.clone()
        };
        
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            &title,
            egui::FontId::proportional(10.0),
            Color32::WHITE,
        );
        
        // Handle interactions
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
            
            // Show tooltip with full name and details
            egui::show_tooltip_at_pointer(ui.ctx(), egui::Id::new("node_tooltip"), |ui| {
                ui.label(&self.definition.name);
                ui.separator();
                ui.label(format!("Inputs: {}", self.definition.inputs.len()));
                ui.label(format!("Outputs: {}", self.definition.outputs.len()));
                ui.label(format!("Category: {}", self.category.as_str()));
            });
        }
        
        if response.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        
        // Begin drag-and-drop when dragging starts (compact)
        if response.drag_started() {
            let payload = NodeDragPayload { definition: self.definition.clone(), category: self.category.clone() };
            ui.output_mut(|o| o.cursor_icon = CursorIcon::Grabbing);
            let drag_id = egui::Id::new("draggable_node");
            ui.ctx().memory_mut(|mem| mem.data.insert_temp(drag_id, payload));
        }
        
        // Handle drag release (compact)
        if response.drag_released() {
            ui.ctx().set_cursor_icon(CursorIcon::Default);
            // Only clear payload; actual drop handled by canvas when hovered
            let drag_id = egui::Id::new("draggable_node");
            ui.ctx().memory_mut(|mem| mem.data.remove::<NodeDragPayload>(drag_id));
        }
        
        // Handle click
        if response.clicked() && !response.dragged() {
            super::node_graph_advanced::add_node_to_canvas(&self.definition);
            println!("Added node '{}' to canvas", self.definition.name);
        }
        
        response
    }
}