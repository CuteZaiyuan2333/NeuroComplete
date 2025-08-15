use eframe::egui::{self, Ui, Sense, Rect, Pos2, Vec2, Color32, Stroke, Response, PointerButton, Align};
use crate::Strings;
use std::collections::HashMap;
use super::context_menu::ContextMenu;
use super::shortcuts::ShortcutAction;
use super::color_dialog::ColorDialog;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NodeType {
    Input,
    Process,
    Output,
    Math,
    Logic,
}

// Clipboard data structures for copy/paste operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardNode {
    pub original_id: usize,
    pub position_x: f32,
    pub position_y: f32,
    pub size_x: f32,
    pub size_y: f32,
    pub title: String,
    pub node_type: NodeType,
    pub properties: HashMap<String, String>,
    pub input_port_count: usize,
    pub output_port_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardConnection {
    pub from_node_original_id: usize,
    pub from_port: usize,
    pub to_node_original_id: usize,
    pub to_port: usize,
    pub color_r: u8,
    pub color_g: u8,
    pub color_b: u8,
    pub color_a: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardData {
    pub nodes: Vec<ClipboardNode>,
    pub connections: Vec<ClipboardConnection>,
}

#[derive(Debug, Clone)]
pub struct Port {
    pub id: usize,
    #[allow(dead_code)]
    pub name: String,
    pub position: Pos2,
    #[allow(dead_code)]
    pub is_input: bool,
    pub connected: bool,
}

#[derive(Debug, Clone)]
pub struct AdvancedNode {
    pub id: usize,
    pub position: Pos2,
    pub size: Vec2,
    pub title: String,
    pub node_type: NodeType,
    pub selected: bool,
    pub input_ports: Vec<Port>,
    pub output_ports: Vec<Port>,
    pub properties: HashMap<String, String>,
}

impl AdvancedNode {
    pub fn new(id: usize, position: Pos2, title: String, node_type: NodeType) -> Self {
        let mut input_ports = Vec::new();
        let mut output_ports = Vec::new();
        
        // Create ports based on node type
        match node_type {
            NodeType::Input => {
                output_ports.push(Port {
                    id: 0,
                    name: "Output".to_string(),
                    position: Pos2::ZERO,
                    is_input: false,
                    connected: false,
                });
            },
            NodeType::Process => {
                input_ports.push(Port {
                    id: 0,
                    name: "Input".to_string(),
                    position: Pos2::ZERO,
                    is_input: true,
                    connected: false,
                });
                output_ports.push(Port {
                    id: 1,
                    name: "Output".to_string(),
                    position: Pos2::ZERO,
                    is_input: false,
                    connected: false,
                });
            },
            NodeType::Math => {
                input_ports.push(Port {
                    id: 0,
                    name: "A".to_string(),
                    position: Pos2::ZERO,
                    is_input: true,
                    connected: false,
                });
                input_ports.push(Port {
                    id: 1,
                    name: "B".to_string(),
                    position: Pos2::ZERO,
                    is_input: true,
                    connected: false,
                });
                output_ports.push(Port {
                    id: 2,
                    name: "Result".to_string(),
                    position: Pos2::ZERO,
                    is_input: false,
                    connected: false,
                });
            },
            NodeType::Logic => {
                input_ports.push(Port {
                    id: 0,
                    name: "Condition".to_string(),
                    position: Pos2::ZERO,
                    is_input: true,
                    connected: false,
                });
                output_ports.push(Port {
                    id: 1,
                    name: "True".to_string(),
                    position: Pos2::ZERO,
                    is_input: false,
                    connected: false,
                });
                output_ports.push(Port {
                    id: 2,
                    name: "False".to_string(),
                    position: Pos2::ZERO,
                    is_input: false,
                    connected: false,
                });
            },
            NodeType::Output => {
                input_ports.push(Port {
                    id: 0,
                    name: "Input".to_string(),
                    position: Pos2::ZERO,
                    is_input: true,
                    connected: false,
                });
            },
        }
        
        let mut node = Self {
            id,
            position,
            size: Vec2::new(120.0, 80.0),
            title,
            node_type,
            selected: false,
            input_ports,
            output_ports,
            properties: HashMap::new(),
        };
        
        node.update_port_positions();
        node
    }
    
    #[allow(dead_code)]
    pub fn rect(&self) -> Rect {
        Rect::from_min_size(self.position, self.size)
    }
    
    pub fn rect_with_zoom(&self, zoom: f32) -> Rect {
        let scaled_size = self.size * zoom;
        Rect::from_center_size(self.position, scaled_size)
    }
    
    pub fn update_port_positions(&mut self) {
        // Use the base rect (without zoom) for port position calculation
        // This keeps port positions in world coordinates
        let rect = self.rect();
        
        // Position input ports on the left side
        let input_count = self.input_ports.len();
        for (i, port) in self.input_ports.iter_mut().enumerate() {
            let y_offset = (i as f32 + 1.0) * rect.height() / (input_count as f32 + 1.0);
            port.position = Pos2::new(rect.left(), rect.top() + y_offset);
        }
        
        // Position output ports on the right side
        let output_count = self.output_ports.len();
        for (i, port) in self.output_ports.iter_mut().enumerate() {
            let y_offset = (i as f32 + 1.0) * rect.height() / (output_count as f32 + 1.0);
            port.position = Pos2::new(rect.right(), rect.top() + y_offset);
        }
    }
    
    #[allow(dead_code)]
    pub fn draw(&mut self, ui: &mut Ui) -> Response {
        self.draw_with_zoom(ui, 1.0)
    }
    
    pub fn draw_with_zoom(&mut self, ui: &mut Ui, zoom: f32) -> Response {
        let rect = self.rect_with_zoom(zoom);
        let response = ui.allocate_rect(rect, Sense::click_and_drag());
        
        // Draw node background
        let fill_color = if self.selected {
            Color32::from_rgb(80, 120, 160)
        } else {
            match self.node_type {
                NodeType::Input => Color32::from_rgb(100, 150, 100),
                NodeType::Process => Color32::from_rgb(120, 120, 150),
                NodeType::Output => Color32::from_rgb(150, 100, 100),
                NodeType::Math => Color32::from_rgb(150, 150, 100),
                NodeType::Logic => Color32::from_rgb(150, 100, 150),
            }
        };
        
        let border_width = 2.0 * zoom;
        let corner_radius = 5.0 * zoom;
        
        ui.painter().rect(
            rect,
            egui::Rounding::same(corner_radius),
            fill_color,
            Stroke::new(border_width, Color32::WHITE),
        );
        
        // Draw title with scaled font
        let font_size = 14.0 * zoom;
        let font_id = egui::FontId::proportional(font_size);
        
        ui.painter().text(
            rect.center_top() + Vec2::new(0.0, 15.0 * zoom),
            egui::Align2::CENTER_TOP,
            &self.title,
            font_id,
            Color32::WHITE,
        );
        
        // Draw ports with scaled size
        // Calculate port positions based on the current rect (which is in screen coordinates when called from draw_nodes)
        let port_radius = 4.0 * zoom;
        
        // Position input ports on the left side
        let input_count = self.input_ports.len();
        for (i, _port) in self.input_ports.iter_mut().enumerate() {
            let y_offset = (i as f32 + 1.0) * rect.height() / (input_count as f32 + 1.0);
            let port_pos = Pos2::new(rect.left(), rect.top() + y_offset);
            ui.painter().circle_filled(port_pos, port_radius, Color32::from_rgb(100, 200, 100));
        }
        
        // Position output ports on the right side
        let output_count = self.output_ports.len();
        for (i, _port) in self.output_ports.iter_mut().enumerate() {
            let y_offset = (i as f32 + 1.0) * rect.height() / (output_count as f32 + 1.0);
            let port_pos = Pos2::new(rect.right(), rect.top() + y_offset);
            ui.painter().circle_filled(port_pos, port_radius, Color32::from_rgb(200, 100, 100));
        }
        
        response
    }
    
    #[allow(dead_code)]
    pub fn contains_point(&self, point: Pos2) -> bool {
        self.rect().contains(point)
    }
    
    pub fn contains_point_with_zoom(&self, point: Pos2, zoom: f32) -> bool {
        self.rect_with_zoom(zoom).contains(point)
    }
}

#[derive(Debug, Clone)]
pub struct Connection {
    pub from_node: usize,
    pub from_port: usize,
    pub to_node: usize,
    pub to_port: usize,
    pub color: Color32,
}

pub struct AdvancedNodeGraph {
    nodes: Vec<AdvancedNode>,
    connections: Vec<Connection>,
    dragging_nodes: Vec<usize>,
    drag_offset: Vec2,
    drag_start_pos: Option<Pos2>, // Initial world position when drag started
    node_drag_offsets: Vec<(usize, Vec2)>, // Store individual offsets for each dragged node
    connecting_from: Option<(usize, usize)>, // (node_id, port_id)
    zoom: f32,
    pan_offset: Vec2,
    selection_box: Option<Rect>,
    selection_start: Option<Pos2>,
    panning: bool,
    context_menu: ContextMenu, // Context menu for right-click operations
    right_drag_deleting: bool, // Track if right-drag is in delete mode
    right_click_start_pos: Option<Pos2>, // Track right-click start position
    clipboard: Option<ClipboardData>, // New clipboard system
    color_dialog: ColorDialog, // Color dialog for connection colors
    connection_color: Color32, // Current connection color
    color_presets: [Color32; 10], // 10 preset colors for keyboard shortcuts (1-0)
    // Removed shortcut_manager - shortcuts are now handled directly in show method
}

impl Default for AdvancedNodeGraph {
    fn default() -> Self {
        let mut graph = Self {
            nodes: Vec::new(),
            connections: Vec::new(),
            dragging_nodes: Vec::new(),
            drag_offset: Vec2::ZERO,
            drag_start_pos: None,
            node_drag_offsets: Vec::new(),
            connecting_from: None,
            zoom: 1.0,
            pan_offset: Vec2::ZERO,
            selection_box: None,
            selection_start: None,
            panning: false,
            context_menu: ContextMenu::default(),
            right_drag_deleting: false,
            right_click_start_pos: None,
            clipboard: None,
            color_dialog: ColorDialog::new(),
            connection_color: Color32::from_rgb(100, 150, 255), // Default blue
            color_presets: [
                Color32::from_rgb(255, 100, 100), // 1 - Red
                Color32::from_rgb(100, 255, 100), // 2 - Green
                Color32::from_rgb(100, 100, 255), // 3 - Blue
                Color32::from_rgb(255, 255, 100), // 4 - Yellow
                Color32::from_rgb(255, 100, 255), // 5 - Magenta
                Color32::from_rgb(100, 255, 255), // 6 - Cyan
                Color32::from_rgb(255, 150, 100), // 7 - Orange
                Color32::from_rgb(150, 100, 255), // 8 - Purple
                Color32::from_rgb(100, 255, 150), // 9 - Light Green
                Color32::from_rgb(200, 200, 200), // 0 - Gray
            ],
            // shortcut_manager removed - shortcuts handled directly in show method
        };
        
        // Add some initial nodes for testing
        graph.add_node(NodeType::Input, Pos2::new(100.0, 100.0));
        graph.add_node(NodeType::Process, Pos2::new(300.0, 150.0));
        graph.add_node(NodeType::Output, Pos2::new(500.0, 100.0));
        
        graph
    }
}

impl AdvancedNodeGraph {
    pub fn show(&mut self, ui: &mut Ui, strings: &Strings) {
        // Canvas area takes the full available space - no toolbar interference
        let canvas_rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(canvas_rect, Sense::click_and_drag().union(Sense::focusable_noninteractive()));
        
        // Request focus for keyboard input
        if response.clicked() {
            response.request_focus();
            println!("Canvas clicked, requesting focus");
        }
        
        // Debug focus state (only print when focus changes)
        let has_focus = response.has_focus();
        static mut LAST_FOCUS_STATE: Option<bool> = None;
        unsafe {
            if LAST_FOCUS_STATE != Some(has_focus) {
                println!("Canvas focus changed to: {}", has_focus);
                LAST_FOCUS_STATE = Some(has_focus);
            }
        }
        
        // Handle keyboard shortcuts directly on the response when canvas has focus
        let mut shortcut_actions = Vec::new();
        if has_focus {
            ui.input(|i| {
                // Unified shortcut detection with debug
                if i.modifiers.ctrl {
                    if i.key_pressed(egui::Key::A) {
                        shortcut_actions.push(ShortcutAction::SelectAll);
                        println!("✓ Select All (Ctrl+A) detected!");
                    }
                    if i.key_pressed(egui::Key::C) {
                        shortcut_actions.push(ShortcutAction::Copy);
                        println!("✓ Copy (Ctrl+C) detected!");
                    }
                    if i.key_pressed(egui::Key::X) {
                        shortcut_actions.push(ShortcutAction::Cut);
                        println!("✓ Cut (Ctrl+X) detected!");
                    }
                    if i.key_pressed(egui::Key::V) {
                        let paste_pos = i.pointer.hover_pos().unwrap_or(canvas_rect.center());
                        shortcut_actions.push(ShortcutAction::Paste(paste_pos));
                        println!("✓ Paste (Ctrl+V) detected at {:?}!", paste_pos);
                    }
                    if i.key_pressed(egui::Key::Z) {
                        shortcut_actions.push(ShortcutAction::Undo);
                        println!("✓ Undo (Ctrl+Z) detected!");
                    }
                }

                // Additionally handle platform clipboard events (some platforms emit these instead of Ctrl+C/X/V key events)
                // We also print detailed debug info to see exactly what events are delivered by eframe/egui.
                let mut _saw_copy_key = false;
                let mut _saw_cut_key = false;
                let mut _saw_paste_key = false;
                 for ev in &i.events {
                     match ev {
                         egui::Event::Key { key, pressed, repeat: _, modifiers, .. } => {
                             // Debug: log ctrl+key events for C/X/V to verify delivery
                             if *pressed && modifiers.ctrl {
                                if *key == egui::Key::C { _saw_copy_key = true; println!("[debug] Event::Key Ctrl+C received"); }
                                if *key == egui::Key::X { _saw_cut_key = true; println!("[debug] Event::Key Ctrl+X received"); }
                                if *key == egui::Key::V { _saw_paste_key = true; println!("[debug] Event::Key Ctrl+V received"); }
                            }
                        }
                        egui::Event::Copy => {
                            // If we didn't already register via Key detection, trigger Copy here
                            println!("✓ Copy (Event::Copy) detected!");
                            shortcut_actions.push(ShortcutAction::Copy);
                        }
                        egui::Event::Cut => {
                            println!("✓ Cut (Event::Cut) detected!");
                            shortcut_actions.push(ShortcutAction::Cut);
                        }
                        egui::Event::Paste(_text) => {
                            let paste_pos = i.pointer.hover_pos().unwrap_or(canvas_rect.center());
                            println!("✓ Paste (Event::Paste) detected at {:?}!", paste_pos);
                            shortcut_actions.push(ShortcutAction::Paste(paste_pos));
                        }
                        _ => {}
                    }
                 }

                if i.key_pressed(egui::Key::Delete) {
                    shortcut_actions.push(ShortcutAction::Delete);
                    println!("✓ Delete (Del) detected!");
                }
                if i.key_pressed(egui::Key::Escape) {
                    shortcut_actions.push(ShortcutAction::DeselectAll);
                    println!("✓ Deselect All (Esc) detected!");
                }
                
                // Handle number keys 1-0 for color presets
                if i.key_pressed(egui::Key::Num1) {
                    self.connection_color = self.color_presets[0];
                    println!("✓ Color preset 1 (Red) selected!");
                }
                if i.key_pressed(egui::Key::Num2) {
                    self.connection_color = self.color_presets[1];
                    println!("✓ Color preset 2 (Green) selected!");
                }
                if i.key_pressed(egui::Key::Num3) {
                    self.connection_color = self.color_presets[2];
                    println!("✓ Color preset 3 (Blue) selected!");
                }
                if i.key_pressed(egui::Key::Num4) {
                    self.connection_color = self.color_presets[3];
                    println!("✓ Color preset 4 (Yellow) selected!");
                }
                if i.key_pressed(egui::Key::Num5) {
                    self.connection_color = self.color_presets[4];
                    println!("✓ Color preset 5 (Magenta) selected!");
                }
                if i.key_pressed(egui::Key::Num6) {
                    self.connection_color = self.color_presets[5];
                    println!("✓ Color preset 6 (Cyan) selected!");
                }
                if i.key_pressed(egui::Key::Num7) {
                    self.connection_color = self.color_presets[6];
                    println!("✓ Color preset 7 (Orange) selected!");
                }
                if i.key_pressed(egui::Key::Num8) {
                    self.connection_color = self.color_presets[7];
                    println!("✓ Color preset 8 (Purple) selected!");
                }
                if i.key_pressed(egui::Key::Num9) {
                    self.connection_color = self.color_presets[8];
                    println!("✓ Color preset 9 (Light Green) selected!");
                }
                if i.key_pressed(egui::Key::Num0) {
                    self.connection_color = self.color_presets[9];
                    println!("✓ Color preset 0 (Gray) selected!");
                }
            });
        }
        
        // Execute shortcut actions
        for action in shortcut_actions {
            match action {
                ShortcutAction::Copy => self.copy_selected_nodes(),
                ShortcutAction::Cut => self.cut_selected_nodes(),
                ShortcutAction::Paste(screen_pos) => {
                    let world_pos = self.screen_to_world(screen_pos, canvas_rect);
                    self.paste_nodes(world_pos);
                }
                ShortcutAction::Delete => self.delete_selected_nodes(),
                ShortcutAction::SelectAll => self.select_all_nodes(),
                ShortcutAction::DeselectAll => self.deselect_all_nodes(),
                ShortcutAction::Undo => {
                    // TODO: Implement undo functionality
                    println!("Undo functionality not yet implemented");
                }
            }
        }
        
        // Main canvas interaction handling - use the already allocated canvas
        
        // Handle drop payload from draggable nodes in the palette
        let drag_id = egui::Id::new("draggable_node");
        if let Some(payload) = ui.ctx().memory(|mem| mem.data.get_temp::<super::draggable_node::NodeDragPayload>(drag_id)) {
            if response.hovered() && ui.input(|i| i.pointer.any_released()) {
                // Node dropped on canvas
                if let Some(drop_pos) = ui.input(|i| i.pointer.interact_pos()) {
                    let world_pos = self.screen_to_world(drop_pos, canvas_rect);
                    self.add_node_from_definition(&payload.definition, world_pos);
                    
                    // Clear the payload after successful drop
                    ui.ctx().memory_mut(|mem| mem.data.remove::<super::draggable_node::NodeDragPayload>(drag_id));
                }
            }
        }

                    // Handle zoom with mouse wheel
                    if let Some(hover_pos) = response.hover_pos() {
                        let scroll_delta = ui.input(|i| i.raw_scroll_delta.y);
                        if scroll_delta != 0.0 {
                            let zoom_factor = 1.0 + scroll_delta * 0.001;
                            let old_zoom = self.zoom;
                            self.zoom = (self.zoom * zoom_factor).clamp(0.1, 5.0);
                            
                            // Zoom towards mouse position
                            let zoom_change = self.zoom / old_zoom;
                            let mouse_world_pos = self.screen_to_world(hover_pos, canvas_rect);
                            let new_mouse_world_pos = mouse_world_pos * zoom_change;
                            let offset_change = new_mouse_world_pos - mouse_world_pos;
                            self.pan_offset -= offset_change * self.zoom;
                        }
                    }
            
                    // Handle input
                    let pointer = ui.input(|i| i.pointer.clone());
                    
                    // Middle mouse button panning
                    if pointer.button_down(PointerButton::Middle) {
                        if !self.panning {
                            self.panning = true;
                        }
                        let delta = pointer.delta();
                        if delta != Vec2::ZERO {
                            self.pan_offset += delta;
                        }
                    } else {
                        self.panning = false;
                    }
            
                    // Right mouse button interactions
                    if pointer.button_pressed(PointerButton::Secondary) {
                        if let Some(pos) = pointer.interact_pos() {
                            // Record the start position for right-click
                            self.right_click_start_pos = Some(pos);
                            self.right_drag_deleting = false;
                            // Cancel any ongoing connection
                            self.connecting_from = None;
                        }
                    }
                    
                    // Right mouse button drag for deletion
                    if pointer.button_down(PointerButton::Secondary) {
                        if let Some(pos) = pointer.interact_pos() {
                            if let Some(start_pos) = self.right_click_start_pos {
                                let distance = (pos - start_pos).length();
                                
                                // If mouse moved more than 5 pixels, enter deletion mode
                                if distance > 5.0 && !self.right_drag_deleting {
                                    self.context_menu.hide();
                                    self.right_drag_deleting = true;
                                }
                                
                                // Delete nodes and connections while dragging
                                if self.right_drag_deleting {
                                    let world_pos = self.screen_to_world(pos, canvas_rect);
                                    self.delete_nodes_at_position(world_pos);
                                    self.delete_connections_at_position(pos, canvas_rect);
                                }
                            }
                        }
                    }
                    
                    // Right mouse button released
                    if pointer.button_released(PointerButton::Secondary) {
                        if let Some(pos) = pointer.interact_pos() {
                            if let Some(start_pos) = self.right_click_start_pos {
                                let distance = (pos - start_pos).length();
                                
                                // Only show context menu if mouse didn't move much (less than 5 pixels)
                                if distance <= 5.0 && !self.right_drag_deleting {
                                    let world_pos = self.screen_to_world(pos, canvas_rect);
                                    
                                    // Check if clicking on a node
                                    if let Some(node_id) = self.get_node_at_position(world_pos) {
                                        // Only change selection if the clicked node is not already selected
                                        if !self.nodes[node_id].selected {
                                            // Select only the clicked node
                                            for node in &mut self.nodes {
                                                node.selected = false;
                                            }
                                            self.nodes[node_id].selected = true;
                                        }
                                        // Show context menu regardless
                                        self.context_menu.show(pos);
                                    } else {
                                        // Clicked on empty space, show context menu
                                        self.context_menu.show(pos);
                                    }
                                }
                            }
                        }
                        
                        // Reset state
                        self.right_click_start_pos = None;
                        self.right_drag_deleting = false;
                    }
                    
                    // Left mouse button interactions
                    if pointer.button_pressed(PointerButton::Primary) {
                        if let Some(pos) = pointer.interact_pos() {
                            let world_pos = self.screen_to_world(pos, canvas_rect);
                            
                            // Check if clicking on a port first
                            let clicked_port = self.get_port_at_position(pos, canvas_rect);
                            
                            if let Some((node_id, port_id, is_input)) = clicked_port {
                                // Handle port connection
                                if let Some((from_node, from_port)) = self.connecting_from {
                                    // Complete connection if clicking on an input port and we're connecting from an output port
                                    if is_input {
                                        // Create connection
                                        let connection = Connection {
                                            from_node,
                                            from_port,
                                            to_node: node_id,
                                            to_port: port_id,
                                            color: self.connection_color,
                                        };
                                        
                                        // Check if connection already exists
                                        let connection_exists = self.connections.iter().any(|c| {
                                            c.from_node == connection.from_node && c.from_port == connection.from_port &&
                                            c.to_node == connection.to_node && c.to_port == connection.to_port
                                        });
                                        
                                        if !connection_exists {
                                            self.connections.push(connection);
                                            
                                            // Update port connected status
                                            if let Some(from_node_ref) = self.nodes.iter_mut().find(|n| n.id == from_node) {
                                                if let Some(port) = from_node_ref.output_ports.iter_mut().find(|p| p.id == from_port) {
                                                    port.connected = true;
                                                }
                                            }
                                            if let Some(to_node_ref) = self.nodes.iter_mut().find(|n| n.id == node_id) {
                                                if let Some(port) = to_node_ref.input_ports.iter_mut().find(|p| p.id == port_id) {
                                                    port.connected = true;
                                                }
                                            }
                                        }
                                        // Reset connection state after successful connection attempt
                                        self.connecting_from = None;
                                    } else {
                                        // Clicked on output port while already connecting - start new connection
                                        self.connecting_from = Some((node_id, port_id));
                                    }
                                } else {
                                    // Start connection from output port
                                    if !is_input {
                                        self.connecting_from = Some((node_id, port_id));
                                    }
                                }
                            } else {
                                // Check if clicking on a node
                                let clicked_node = self.get_node_at_position(world_pos);
                                
                                if let Some(node_id) = clicked_node {
                                    // Start dragging node(s)
                                    if !self.nodes[node_id].selected {
                                        // If clicked node is not selected, select only it
                                        for node in &mut self.nodes {
                                            node.selected = node.id == node_id;
                                        }
                                    }
                                    
                                    // Start dragging all selected nodes
                                    self.dragging_nodes = self.nodes.iter()
                                        .filter(|n| n.selected)
                                        .map(|n| n.id)
                                        .collect();
                                    
                                    // Store the initial mouse position in world coordinates
                                    self.drag_start_pos = Some(world_pos);
                                    
                                    // Calculate individual offsets for each selected node relative to the click position
                                    self.node_drag_offsets.clear();
                                    for node in &self.nodes {
                                        if node.selected {
                                            let offset = node.position - world_pos;
                                            self.node_drag_offsets.push((node.id, offset));
                                        }
                                    }
                                    
                                    // Calculate drag offset based on the clicked node for screen coordinates
                                    if let Some(node) = self.nodes.iter().find(|n| n.id == node_id) {
                                        self.drag_offset = pos - self.world_to_screen(node.position, canvas_rect);
                                    }
                                } else {
                                    // Check if click is within context menu area
                                    let clicked_in_menu = if self.context_menu.is_visible() {
                                        if let Some(menu_pos) = self.context_menu.position {
                                            let menu_rect = Rect::from_min_size(menu_pos, Vec2::new(120.0, 120.0));
                                            menu_rect.contains(pos)
                                        } else {
                                            false
                                        }
                                    } else {
                                        false
                                    };
                                    
                                    // Only clear selection and start selection box if not clicking in menu
                                    if !clicked_in_menu {
                                        // Clicked on empty space - cancel any ongoing connection
                                        self.connecting_from = None;
                                        
                                        // Start selection box only when Shift is held and clicking on empty canvas
                                        if ui.input(|i| i.modifiers.shift) {
                                            self.selection_start = Some(world_pos);
                                            // Clear current selection when starting new selection
                                            for node in &mut self.nodes {
                                                node.selected = false;
                                            }
                                        } else {
                                            // If not holding Shift, just clear selection without starting selection box
                                            for node in &mut self.nodes {
                                                node.selected = false;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    
                    // Handle dragging
                    if pointer.button_down(PointerButton::Primary) && !self.dragging_nodes.is_empty() {
                        if let Some(pos) = pointer.interact_pos() {
                            let current_world_pos = self.screen_to_world(pos, canvas_rect);
                            
                            // Move each selected node using its individual offset
                            for (node_id, offset) in &self.node_drag_offsets {
                                if let Some(node) = self.nodes.iter_mut().find(|n| n.id == *node_id) {
                                    node.position = current_world_pos + *offset;
                                    // Update port positions after moving the node
                                                                    }
                            }
                        }
                    }
                    
                    // Handle selection box
                    if let Some(start_pos) = self.selection_start {
                        if pointer.button_down(PointerButton::Primary) {
                            if let Some(current_pos) = pointer.interact_pos() {
                                let current_world_pos = self.screen_to_world(current_pos, canvas_rect);
                                let selection_rect = Rect::from_two_pos(start_pos, current_world_pos);
                                self.selection_box = Some(selection_rect);
                                
                                // Update selection
                                for node in &mut self.nodes {
                                    node.selected = selection_rect.intersects(node.rect_with_zoom(self.zoom));
                                }
                            }
                        } else {
                            // End selection
                            self.selection_start = None;
                            self.selection_box = None;
                        }
                    }
                    
                    // Stop dragging when mouse released
                    if !pointer.button_down(PointerButton::Primary) {
                        self.dragging_nodes.clear();
                        self.node_drag_offsets.clear();
                        self.drag_start_pos = None;
                        self.selection_start = None;
                        self.selection_box = None;
                    }
                    
                    // Draw everything (bottom to top z-order)
                    self.draw_grid(ui, canvas_rect);
                    self.draw_connections(ui, canvas_rect);
                    self.draw_drag_preview(ui, canvas_rect);
                    self.draw_nodes(ui, canvas_rect);
                    self.draw_selection_box(ui, canvas_rect);
                    
                    // Debug info (top layer) - commented out
                    // self.draw_debug_info(ui, canvas_rect);
                    
                    // Context menu (topmost layer)
                    self.draw_context_menu(ui, strings, canvas_rect);
                    
                    // Toolbar (absolute topmost layer - always visible)
                    self.draw_toolbar(ui, canvas_rect);
                    
                    // Color button and dialog (topmost layer)
                    self.draw_color_button_and_dialog(ui, canvas_rect);
    }
    
    pub fn screen_to_world(&self, screen_pos: Pos2, canvas_rect: Rect) -> Pos2 {
        let relative_pos = screen_pos - canvas_rect.min;
        Pos2::new(relative_pos.x / self.zoom - self.pan_offset.x / self.zoom, 
                  relative_pos.y / self.zoom - self.pan_offset.y / self.zoom)
    }
    
    fn world_to_screen(&self, world_pos: Pos2, canvas_rect: Rect) -> Pos2 {
        let screen_pos = world_pos * self.zoom + self.pan_offset + canvas_rect.min.to_vec2();
        Pos2::new(screen_pos.x, screen_pos.y)
    }
    
    fn get_node_at_position(&self, world_pos: Pos2) -> Option<usize> {
        // Find topmost node (last in vector = highest z-order)
        for (index, node) in self.nodes.iter().enumerate().rev() {
            if node.contains_point_with_zoom(world_pos, self.zoom) {
                return Some(index); // Return array index, not node.id
            }
        }
        None
    }
    
    fn get_port_at_position(&self, screen_pos: Pos2, canvas_rect: Rect) -> Option<(usize, usize, bool)> {
        let port_radius = 4.0 * self.zoom; // Scale radius with zoom
        
        for node in &self.nodes {
            let screen_node_pos = self.world_to_screen(node.position, canvas_rect);
            let node_rect = Rect::from_center_size(screen_node_pos, node.size * self.zoom);
            
            // Check input ports
            let input_count = node.input_ports.len();
            for (i, port) in node.input_ports.iter().enumerate() {
                let y_offset = (i as f32 + 1.0) * node_rect.height() / (input_count as f32 + 1.0);
                let port_pos = Pos2::new(node_rect.left(), node_rect.top() + y_offset);
                let distance = (screen_pos - port_pos).length();
                if distance <= port_radius {
                    return Some((node.id, port.id, true)); // true for input port
                }
            }
            
            // Check output ports
            let output_count = node.output_ports.len();
            for (i, port) in node.output_ports.iter().enumerate() {
                let y_offset = (i as f32 + 1.0) * node_rect.height() / (output_count as f32 + 1.0);
                let port_pos = Pos2::new(node_rect.right(), node_rect.top() + y_offset);
                let distance = (screen_pos - port_pos).length();
                if distance <= port_radius {
                    return Some((node.id, port.id, false)); // false for output port
                }
            }
        }
        
        None
    }
    
    fn delete_nodes_at_position(&mut self, world_pos: Pos2) {
        if let Some(node_id) = self.get_node_at_position(world_pos) {
            // Remove connections involving this node
            self.connections.retain(|conn| {
                conn.from_node != node_id && conn.to_node != node_id
            });
            
            // Remove the node
            self.nodes.retain(|node| node.id != node_id);
        }
    }
    
    fn delete_connections_at_position(&mut self, screen_pos: Pos2, canvas_rect: Rect) {
        let mut connections_to_remove = Vec::new();
        
        for (index, connection) in self.connections.iter().enumerate() {
            if let (Some(from_node), Some(to_node)) = (
                self.nodes.iter().find(|n| n.id == connection.from_node),
                self.nodes.iter().find(|n| n.id == connection.to_node),
            ) {
                // Calculate port positions using the same logic as draw_connections
                let from_node_screen_pos = self.world_to_screen(from_node.position, canvas_rect);
                let to_node_screen_pos = self.world_to_screen(to_node.position, canvas_rect);
                
                // Get the scaled node rectangles (same as in draw_connections)
                let from_rect = Rect::from_center_size(from_node_screen_pos, from_node.size * self.zoom);
                let to_rect = Rect::from_center_size(to_node_screen_pos, to_node.size * self.zoom);
                
                // Calculate port positions exactly as in draw_connections
                let from_port_count = from_node.output_ports.len();
                let to_port_count = to_node.input_ports.len();
                
                // Find the port indices
                let from_port_index = from_node.output_ports.iter().position(|p| p.id == connection.from_port);
                let to_port_index = to_node.input_ports.iter().position(|p| p.id == connection.to_port);
                
                if let (Some(from_idx), Some(to_idx)) = (from_port_index, to_port_index) {
                    // Calculate output port position (right side of from_node)
                    let from_port_y = if from_port_count > 1 {
                        from_rect.top() + (from_idx as f32 + 1.0) * from_rect.height() / (from_port_count as f32 + 1.0)
                    } else {
                        from_rect.center().y
                    };
                    let from_pos = Pos2::new(from_rect.right(), from_port_y);
                    
                    // Calculate input port position (left side of to_node)
                    let to_port_y = if to_port_count > 1 {
                        to_rect.top() + (to_idx as f32 + 1.0) * to_rect.height() / (to_port_count as f32 + 1.0)
                    } else {
                        to_rect.center().y
                    };
                    let to_pos = Pos2::new(to_rect.left(), to_port_y);
                    
                    // Check if mouse position is near the connection curve
                    if self.is_point_near_curve(screen_pos, from_pos, to_pos, 10.0) {
                        connections_to_remove.push(index);
                    }
                }
            }
        }
        
        // Remove connections in reverse order to maintain indices
        for &index in connections_to_remove.iter().rev() {
            if let Some(connection) = self.connections.get(index) {
                // Update port connection status
                if let Some(from_node) = self.nodes.iter_mut().find(|n| n.id == connection.from_node) {
                    if let Some(port) = from_node.output_ports.iter_mut().find(|p| p.id == connection.from_port) {
                        port.connected = false;
                    }
                }
                if let Some(to_node) = self.nodes.iter_mut().find(|n| n.id == connection.to_node) {
                    if let Some(port) = to_node.input_ports.iter_mut().find(|p| p.id == connection.to_port) {
                        port.connected = false;
                    }
                }
            }
            self.connections.remove(index);
        }
    }
    
    fn is_point_near_curve(&self, point: Pos2, from: Pos2, to: Pos2, threshold: f32) -> bool {
        // Simple approximation: check distance to line segments along the curve
        let control_offset = (to.x - from.x).abs() * 0.5;
        let control1 = Pos2::new(from.x + control_offset, from.y);
        let control2 = Pos2::new(to.x - control_offset, to.y);
        
        // Sample points along the bezier curve and check distance
        for i in 0..=20 {
            let t = i as f32 / 20.0;
            let curve_point = self.bezier_point(from, control1, control2, to, t);
            let distance = (point - curve_point).length();
            if distance <= threshold {
                return true;
            }
        }
        false
    }
    
    fn bezier_point(&self, p0: Pos2, p1: Pos2, p2: Pos2, p3: Pos2, t: f32) -> Pos2 {
        let u = 1.0 - t;
        let tt = t * t;
        let uu = u * u;
        let uuu = uu * u;
        let ttt = tt * t;
        
        let x = uuu * p0.x + 3.0 * uu * t * p1.x + 3.0 * u * tt * p2.x + ttt * p3.x;
        let y = uuu * p0.y + 3.0 * uu * t * p1.y + 3.0 * u * tt * p2.y + ttt * p3.y;
        
        Pos2::new(x, y)
    }
    
    fn add_node(&mut self, node_type: NodeType, position: Pos2) {
        let id = self.nodes.len();
        let title = format!("{:?} {}", node_type, id);
        let node = AdvancedNode::new(id, position, title, node_type);
        self.nodes.push(node);
    }
    
    /// Public method to add a node from external sources
    pub fn add_node_from_definition(&mut self, node_def: &crate::node_system::NodeDefinition, position: Pos2) {
        let id = self.nodes.len();
        let mut node = AdvancedNode::new(id, position, node_def.name.clone(), NodeType::Process);
        
        // Clear default ports and create ports based on node definition
        node.input_ports.clear();
        node.output_ports.clear();
        
        // Create input ports from node definition
        for (i, input) in node_def.inputs.iter().enumerate() {
            node.input_ports.push(Port {
                id: i,
                name: input.name.clone(),
                position: Pos2::ZERO,
                is_input: true,
                connected: false,
            });
        }
        
        // Create output ports from node definition
        for (i, output) in node_def.outputs.iter().enumerate() {
            node.output_ports.push(Port {
                id: i,
                name: output.name.clone(),
                position: Pos2::ZERO,
                is_input: false,
                connected: false,
            });
        }
        
        // Store node definition data in properties for reference
        for component in &node_def.components {
            node.properties.insert(format!("component_{}", component.name), component.type_.clone());
        }
        
        self.nodes.push(node);
    }
    

    
    fn draw_grid(&self, ui: &mut Ui, canvas_rect: Rect) {
        let painter = ui.painter();
        let grid_size = 30.0 * self.zoom;
        let dot_color = Color32::from_gray(80);
        let dot_radius = 1.0;
        
        if grid_size > 10.0 { // Only draw grid if it's not too small
            let start_x = canvas_rect.left() + (self.pan_offset.x % grid_size);
            let start_y = canvas_rect.top() + (self.pan_offset.y % grid_size);
            
            let mut y = start_y;
            while y < canvas_rect.bottom() {
                let mut x = start_x;
                while x < canvas_rect.right() {
                    painter.circle_filled(
                        Pos2::new(x, y),
                        dot_radius,
                        dot_color,
                    );
                    x += grid_size;
                }
                y += grid_size;
            }
        }
    }
    
    fn draw_connections(&self, ui: &mut Ui, canvas_rect: Rect) {
        let painter = ui.painter();
        
        // Draw existing connections
        for connection in &self.connections {
            if let (Some(from_node), Some(to_node)) = (
                self.nodes.iter().find(|n| n.id == connection.from_node),
                self.nodes.iter().find(|n| n.id == connection.to_node),
            ) {
                // Calculate port positions using the same logic as port drawing
                let from_node_screen_pos = self.world_to_screen(from_node.position, canvas_rect);
                let to_node_screen_pos = self.world_to_screen(to_node.position, canvas_rect);
                
                // Get the scaled node rectangles (same as in draw_with_zoom)
                let from_rect = Rect::from_center_size(from_node_screen_pos, from_node.size * self.zoom);
                let to_rect = Rect::from_center_size(to_node_screen_pos, to_node.size * self.zoom);
                
                // Calculate port positions exactly as in draw_with_zoom
                let from_port_count = from_node.output_ports.len();
                let to_port_count = to_node.input_ports.len();
                
                // Find the port indices
                let from_port_index = from_node.output_ports.iter().position(|p| p.id == connection.from_port);
                let to_port_index = to_node.input_ports.iter().position(|p| p.id == connection.to_port);
                
                if let (Some(from_idx), Some(to_idx)) = (from_port_index, to_port_index) {
                    // Calculate output port position (right side of from_node)
                    let from_port_y = if from_port_count > 1 {
                        from_rect.top() + (from_idx as f32 + 1.0) * from_rect.height() / (from_port_count as f32 + 1.0)
                    } else {
                        from_rect.center().y
                    };
                    let from_pos = Pos2::new(from_rect.right(), from_port_y);
                    
                    // Calculate input port position (left side of to_node)
                    let to_port_y = if to_port_count > 1 {
                        to_rect.top() + (to_idx as f32 + 1.0) * to_rect.height() / (to_port_count as f32 + 1.0)
                    } else {
                        to_rect.center().y
                    };
                    let to_pos = Pos2::new(to_rect.left(), to_port_y);
                    
                    self.draw_connection_curve(painter, from_pos, to_pos, connection.color);
                }
            }
        }
        
        // Draw temporary connection line while connecting
        if let Some((from_node_id, from_port_id)) = self.connecting_from {
            if let Some(from_node) = self.nodes.iter().find(|n| n.id == from_node_id) {
                // Calculate port position using the same logic as port drawing
                let from_node_screen_pos = self.world_to_screen(from_node.position, canvas_rect);
                let from_rect = Rect::from_center_size(from_node_screen_pos, from_node.size * self.zoom);
                
                let from_port_count = from_node.output_ports.len();
                let from_port_index = from_node.output_ports.iter().position(|p| p.id == from_port_id);
                
                if let Some(from_idx) = from_port_index {
                    // Calculate output port position (right side of node)
                    let from_port_y = if from_port_count > 1 {
                        from_rect.top() + (from_idx as f32 + 1.0) * from_rect.height() / (from_port_count as f32 + 1.0)
                    } else {
                        from_rect.center().y
                    };
                    let from_pos = Pos2::new(from_rect.right(), from_port_y);
                    
                    // Draw line to mouse cursor
                    if let Some(mouse_pos) = ui.ctx().pointer_interact_pos() {
                        if canvas_rect.contains(mouse_pos) {
                            self.draw_connection_curve(painter, from_pos, mouse_pos, Color32::from_rgb(160, 160, 160));
                        }
                    }
                }
            }
        }
    }
    
    fn draw_connection_curve(&self, painter: &egui::Painter, from: Pos2, to: Pos2, color: Color32) {
        let control_offset = (to.x - from.x).abs() * 0.5;
        let control1 = Pos2::new(from.x + control_offset, from.y);
        let control2 = Pos2::new(to.x - control_offset, to.y);
        
        // Scale stroke width with zoom level
        let stroke_width = 3.0 * self.zoom.clamp(0.5, 2.0);
        
        painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
            [from, control1, control2, to],
            false,
            Color32::TRANSPARENT,
            Stroke::new(stroke_width, color),
        ));
    }

    fn draw_drag_preview(&self, ui: &mut Ui, canvas_rect: Rect) {
        // Draw a semi-transparent preview of the node being dragged from the palette
        let drag_id = egui::Id::new("draggable_node");
        if let Some(payload) = ui.ctx().memory(|mem| mem.data.get_temp::<super::draggable_node::NodeDragPayload>(drag_id)) {
            if let Some(pointer_pos) = ui.input(|i| i.pointer.hover_pos()) {
                // Only show when pointer is over canvas
                if canvas_rect.contains(pointer_pos) {
                    // Convert pointer to world, then to screen center-aligned rect
                    // Our nodes are rendered using center position semantics in draw_nodes -> draw_with_zoom
                    // So place preview centered at the pointer position in world space
                    let world_pos = self.screen_to_world(pointer_pos, canvas_rect);
                    let screen_center = self.world_to_screen(world_pos, canvas_rect);

                    let size_screen = self.zoom * Vec2::new(120.0, 80.0);
                    let preview_rect = Rect::from_center_size(screen_center, size_screen);

                    // Choose colors based on category/type similar to actual nodes but semi-transparent
                    let fill_color = match payload.category {
                        crate::node_system::NodeCategory::Basic => Color32::from_rgba_unmultiplied(100, 150, 100, 120),
                        crate::node_system::NodeCategory::Common => Color32::from_rgba_unmultiplied(120, 120, 150, 120),
                        crate::node_system::NodeCategory::Advanced => Color32::from_rgba_unmultiplied(120, 120, 150, 120),
                        crate::node_system::NodeCategory::IO => Color32::from_rgba_unmultiplied(150, 100, 100, 120),
                    };
                    let border = Stroke::new(2.0 * self.zoom, Color32::from_rgba_unmultiplied(255, 255, 255, 180));

                    ui.painter().rect(
                        preview_rect,
                        egui::Rounding::same(5.0 * self.zoom),
                        fill_color,
                        border,
                    );

                    // Draw a ghosted title
                    let font_id = egui::FontId::proportional(14.0 * self.zoom);
                    ui.painter().text(
                        preview_rect.center_top() + Vec2::new(0.0, 15.0 * self.zoom),
                        egui::Align2::CENTER_TOP,
                        &payload.definition.name,
                        font_id,
                        Color32::from_rgba_unmultiplied(255, 255, 255, 200),
                    );

                    // Draw simplified ghost ports (limited to 3 per side for clarity)
                    let port_radius = 4.0 * self.zoom;
                    let input_count = payload.definition.inputs.len().max(1);
                    let max_ports = input_count.min(3) as f32;
                    for i in 0..input_count.min(3) {
                        let y_offset = (i as f32 + 1.0) * preview_rect.height() / (max_ports + 1.0);
                        let port_pos = Pos2::new(preview_rect.left(), preview_rect.top() + y_offset);
                        ui.painter().circle_filled(port_pos, port_radius, Color32::from_rgba_unmultiplied(100, 200, 100, 180));
                    }
                    let output_count = payload.definition.outputs.len().max(1);
                    let max_ports_out = output_count.min(3) as f32;
                    for i in 0..output_count.min(3) {
                        let y_offset = (i as f32 + 1.0) * preview_rect.height() / (max_ports_out + 1.0);
                        let port_pos = Pos2::new(preview_rect.right(), preview_rect.top() + y_offset);
                        ui.painter().circle_filled(port_pos, port_radius, Color32::from_rgba_unmultiplied(200, 100, 100, 180));
                    }
                }
            }
        }
    }
    
    fn draw_nodes(&mut self, ui: &mut Ui, canvas_rect: Rect) {
        // Draw nodes in order (first = bottom, last = top)
        let node_count = self.nodes.len();
        for i in 0..node_count {
            let original_pos = self.nodes[i].position;
            let screen_pos = self.world_to_screen(original_pos, canvas_rect);
            
            // Temporarily change position to screen coordinates for drawing
            self.nodes[i].position = screen_pos;
            self.nodes[i].draw_with_zoom(ui, self.zoom);
            
            // Restore original world position
            self.nodes[i].position = original_pos;
        }
    }
    
    fn draw_selection_box(&self, ui: &mut Ui, canvas_rect: Rect) {
        if let Some(selection_rect) = self.selection_box {
            let screen_rect = Rect::from_two_pos(
                self.world_to_screen(selection_rect.min, canvas_rect),
                self.world_to_screen(selection_rect.max, canvas_rect),
            );
            
            ui.painter().rect_stroke(
                screen_rect,
                egui::Rounding::ZERO,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(100, 150, 255, 128)),
            );
            
            ui.painter().rect_filled(
                screen_rect,
                egui::Rounding::ZERO,
                Color32::from_rgba_unmultiplied(100, 150, 255, 32),
            );
        }
    }
    
    #[allow(dead_code)]
    fn draw_debug_info(&self, ui: &mut Ui, canvas_rect: Rect) {
        // Draw debug info as non-interactive overlay (no mouse event blocking)
        let debug_rect = Rect::from_min_size(canvas_rect.min + Vec2::new(10.0, 50.0), Vec2::new(280.0, 180.0));
        
        // Draw background manually without allocating UI space
        ui.painter().rect_filled(
            debug_rect,
            egui::Rounding::same(5.0),
            Color32::from_rgba_unmultiplied(0, 0, 0, 180),
        );
        ui.painter().rect_stroke(
            debug_rect,
            egui::Rounding::same(5.0),
            Stroke::new(1.0, Color32::GRAY),
        );
        
        // Draw text directly with painter (no UI allocation)
        let mut y_offset = 15.0;
        let line_height = 16.0;
        let text_color = Color32::WHITE;
        let font_id = egui::FontId::proportional(12.0);
        
        let debug_texts = vec![
            "Advanced Node Graph Debug:".to_string(),
            format!("Nodes: {}", self.nodes.len()),
            format!("Connections: {}", self.connections.len()),
            format!("Zoom: {:.2}", self.zoom),
            format!("Pan: ({:.1}, {:.1})", self.pan_offset.x, self.pan_offset.y),
            if !self.dragging_nodes.is_empty() {
                format!("Dragging: {:?}", self.dragging_nodes)
            } else {
                String::new()
            },
            format!("Selected: {}", self.nodes.iter().filter(|n| n.selected).count()),
            if self.panning {
                "Mode: Panning (Middle Mouse)".to_string()
            } else if self.right_drag_deleting {
                "Mode: Deleting (Right Mouse)".to_string()
            } else if self.selection_box.is_some() {
                "Mode: Selecting (Left Mouse)".to_string()
            } else if !self.dragging_nodes.is_empty() {
                "Mode: Dragging Nodes".to_string()
            } else {
                "Mode: Idle".to_string()
            },
            "Controls:".to_string(),
            "• Left Click + Drag: Select/Move nodes".to_string(),
            "• Middle Click + Drag: Pan view".to_string(),
            "• Right Click: Context menu".to_string(),
            "• Mouse Wheel: Zoom".to_string(),
        ];
        
        for text in debug_texts {
            if !text.is_empty() {
                ui.painter().text(
                    debug_rect.min + Vec2::new(10.0, y_offset),
                    egui::Align2::LEFT_TOP,
                    text,
                    font_id.clone(),
                    text_color,
                );
                y_offset += line_height;
            }
        }

    }
    
    fn draw_toolbar(&self, ui: &mut Ui, canvas_rect: Rect) {
        // Draw toolbar as non-interactive overlay (no mouse event blocking)
        let toolbar_rect = Rect::from_min_size(canvas_rect.min + Vec2::new(10.0, 10.0), Vec2::new(380.0, 30.0));
        
        // Draw toolbar background manually without allocating UI space
        ui.painter().rect_filled(
            toolbar_rect,
            egui::Rounding::same(5.0),
            Color32::from_rgba_unmultiplied(40, 40, 40, 200),
        );
        ui.painter().rect_stroke(
            toolbar_rect,
            egui::Rounding::same(5.0),
            Stroke::new(1.0, Color32::GRAY),
        );
        
        // Draw toolbar text directly with painter (no UI allocation)
        let font_id = egui::FontId::proportional(14.0);
        let text_color = Color32::WHITE;
        let mut x_offset = 15.0;
        
        // Title
        ui.painter().text(
            toolbar_rect.min + Vec2::new(x_offset, 8.0),
            egui::Align2::LEFT_TOP,
            "Advanced Node Graph",
            font_id.clone(),
            text_color,
        );
        x_offset += 150.0;
        
        // Zoom info
        ui.painter().text(
            toolbar_rect.min + Vec2::new(x_offset, 8.0),
            egui::Align2::LEFT_TOP,
            format!("Zoom: {:.1}x", self.zoom),
            font_id.clone(),
            text_color,
        );
    }
    
    fn draw_context_menu(&mut self, ui: &mut Ui, strings: &Strings, canvas_rect: Rect) {
        // Check if any action was triggered
        let mut copy_triggered = false;
        let mut cut_triggered = false;
        let mut paste_triggered = false;
        let mut paste_pos = Pos2::ZERO;
        let mut refresh_triggered = false;
        
        {
            let context_menu = &mut self.context_menu;
            if context_menu.is_visible() {
                ui.allocate_ui_at_rect(ui.available_rect_before_wrap(), |ui| {
                    if let Some(menu_pos) = context_menu.position {
                        ui.allocate_ui_at_rect(
                            Rect::from_min_size(menu_pos, Vec2::new(120.0, 120.0)),
                            |ui| {
                                egui::Frame::popup(ui.style())
                                    .fill(Color32::WHITE)
                                    .stroke(Stroke::new(1.0, Color32::GRAY))
                                    .show(ui, |ui| {
                                        ui.set_min_width(120.0);
                                        ui.with_layout(egui::Layout::top_down(Align::LEFT), |ui| {
                                            ui.style_mut().visuals.button_frame = false;
                                            if ui.add_sized([120.0, 30.0], egui::Button::new(&strings.copy).fill(Color32::WHITE)).clicked() {
                                                copy_triggered = true;
                                                context_menu.hide();
                                            }
                                            if ui.add_sized([120.0, 30.0], egui::Button::new(&strings.cut).fill(Color32::WHITE)).clicked() {
                                                cut_triggered = true;
                                                context_menu.hide();
                                            }
                                            if ui.add_sized([120.0, 30.0], egui::Button::new(&strings.paste).fill(Color32::WHITE)).clicked() {
                                paste_triggered = true;
                                paste_pos = menu_pos;
                                context_menu.hide();
                            }
                                            if ui.add_sized([120.0, 30.0], egui::Button::new(&strings.refresh).fill(Color32::WHITE)).clicked() {
                                                refresh_triggered = true;
                                                context_menu.hide();
                                            }
                                        });
                                    });
                            },
                        );
                    }
                });
                
                // Hide menu if clicked outside (but not if any menu action was triggered)
                if !copy_triggered && !cut_triggered && !paste_triggered && !refresh_triggered {
                    if ui.input(|i| i.pointer.any_click()) {
                        if let Some(menu_pos) = context_menu.position {
                            let menu_rect = Rect::from_min_size(menu_pos, Vec2::new(120.0, 120.0));
                            if let Some(pointer_pos) = ui.input(|i| i.pointer.interact_pos()) {
                                if !menu_rect.contains(pointer_pos) {
                                    context_menu.hide();
                                }
                            }
                        }
                    }
                }
            }
        }
        
        // Execute actions after borrowing is done
        if copy_triggered {
            self.copy_selected_nodes();
        }
        if cut_triggered {
            self.cut_selected_nodes();
        }
        if paste_triggered {
            let world_paste_pos = self.screen_to_world(paste_pos, canvas_rect);
            self.paste_nodes(world_paste_pos);
        }
        if refresh_triggered {
            self.refresh_graph();
        }
    }
    
    pub fn copy_selected_nodes(&mut self) {
        let selected_nodes: Vec<&AdvancedNode> = self.nodes.iter()
            .filter(|node| node.selected)
            .collect();
        
        if selected_nodes.is_empty() {
            return;
        }
        
        // Create clipboard nodes
        let clipboard_nodes: Vec<ClipboardNode> = selected_nodes.iter()
            .map(|node| ClipboardNode {
                original_id: node.id,
                position_x: node.position.x,
                position_y: node.position.y,
                size_x: node.size.x,
                size_y: node.size.y,
                title: node.title.clone(),
                node_type: node.node_type.clone(),
                properties: node.properties.clone(),
                input_port_count: node.input_ports.len(),
                output_port_count: node.output_ports.len(),
            })
            .collect();
        
        // Get selected node IDs for connection filtering
        let selected_node_ids: std::collections::HashSet<usize> = selected_nodes.iter()
            .map(|node| node.id)
            .collect();
        
        // Create clipboard connections (only connections between selected nodes)
        let clipboard_connections: Vec<ClipboardConnection> = self.connections.iter()
            .filter(|conn| selected_node_ids.contains(&conn.from_node) && selected_node_ids.contains(&conn.to_node))
            .map(|conn| ClipboardConnection {
                from_node_original_id: conn.from_node,
                from_port: conn.from_port,
                to_node_original_id: conn.to_node,
                to_port: conn.to_port,
                color_r: conn.color.r(),
                color_g: conn.color.g(),
                color_b: conn.color.b(),
                color_a: conn.color.a(),
            })
            .collect();
        
        // Store in clipboard
        self.clipboard = Some(ClipboardData {
            nodes: clipboard_nodes,
            connections: clipboard_connections,
        });
    }
    
    pub fn cut_selected_nodes(&mut self) {
        // First copy the selected nodes and their connections
        self.copy_selected_nodes();
        // Then delete them
        self.delete_selected_nodes();
    }
    
    pub fn paste_nodes(&mut self, paste_world_pos: Pos2) {
        if let Some(clipboard_data) = &self.clipboard {
            if clipboard_data.nodes.is_empty() {
                return;
            }
            
            // Calculate offset based on center of copied nodes (all in world coordinates)
            let offset = if !clipboard_data.nodes.is_empty() {
                // Calculate center of clipboard nodes (world coordinates)
                let center_x = clipboard_data.nodes.iter().map(|n| n.position_x).sum::<f32>() / clipboard_data.nodes.len() as f32;
                let center_y = clipboard_data.nodes.iter().map(|n| n.position_y).sum::<f32>() / clipboard_data.nodes.len() as f32;
                let clipboard_center = Pos2::new(center_x, center_y);
                
                // Calculate offset from clipboard center to paste position (both world coordinates)
                paste_world_pos.to_vec2() - clipboard_center.to_vec2()
            } else {
                Vec2::ZERO
            };
            
            // Clear current selection
            for node in &mut self.nodes {
                node.selected = false;
            }
            
            // Create mapping from original IDs to new IDs
            let mut id_mapping: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
            
            // Paste nodes with new IDs - find the highest existing ID and start from there
            let mut next_id = if self.nodes.is_empty() {
                0
            } else {
                self.nodes.iter().map(|n| n.id).max().unwrap() + 1
            };
            for clipboard_node in &clipboard_data.nodes {
                let new_id = next_id;
                next_id += 1;
                id_mapping.insert(clipboard_node.original_id, new_id);
                
                let mut new_node = AdvancedNode::new(
                    new_id,
                    Pos2::new(clipboard_node.position_x, clipboard_node.position_y) + offset,
                    clipboard_node.title.clone(),
                    clipboard_node.node_type.clone()
                );
                
                new_node.selected = true;
                new_node.size = Vec2::new(clipboard_node.size_x, clipboard_node.size_y);
                new_node.properties = clipboard_node.properties.clone();
                
                self.nodes.push(new_node);
            }
            
            // Recreate connections using new node IDs
            for clipboard_connection in &clipboard_data.connections {
                if let (Some(&new_from_id), Some(&new_to_id)) = (
                    id_mapping.get(&clipboard_connection.from_node_original_id),
                    id_mapping.get(&clipboard_connection.to_node_original_id)
                ) {
                    let new_connection = Connection {
                        from_node: new_from_id,
                        from_port: clipboard_connection.from_port,
                        to_node: new_to_id,
                        to_port: clipboard_connection.to_port,
                        color: Color32::from_rgba_unmultiplied(
                            clipboard_connection.color_r,
                            clipboard_connection.color_g,
                            clipboard_connection.color_b,
                            clipboard_connection.color_a
                        ),
                    };
                    
                    self.connections.push(new_connection);
                    
                    // Update port connection status
                    if let Some(from_node) = self.nodes.iter_mut().find(|n| n.id == new_from_id) {
                        if clipboard_connection.from_port < from_node.output_ports.len() {
                            from_node.output_ports[clipboard_connection.from_port].connected = true;
                        }
                    }
                    
                    if let Some(to_node) = self.nodes.iter_mut().find(|n| n.id == new_to_id) {
                        if clipboard_connection.to_port < to_node.input_ports.len() {
                            to_node.input_ports[clipboard_connection.to_port].connected = true;
                        }
                    }
                }
            }
        }
    }
    
    fn refresh_graph(&mut self) {
        // Clear all selections
        for node in &mut self.nodes {
            node.selected = false;
        }
        
        // Reset view
        self.zoom = 1.0;
        self.pan_offset = Vec2::ZERO;
        
        // Clear any ongoing operations
        self.dragging_nodes.clear();
        self.node_drag_offsets.clear();
        self.drag_start_pos = None;
        self.selection_start = None;
        self.selection_box = None;
        self.connecting_from = None;
        
        // DO NOT clear clipboard - preserve copy/paste data
        // self.clipboard = None; // This would break copy/paste functionality
    }
    
    pub fn delete_selected_nodes(&mut self) {
        // Get IDs of selected nodes
        let selected_node_ids: Vec<usize> = self.nodes.iter()
            .filter(|node| node.selected)
            .map(|node| node.id)
            .collect();
        
        // Remove connections involving deleted nodes
        self.connections.retain(|conn| {
            !selected_node_ids.contains(&conn.from_node) && 
            !selected_node_ids.contains(&conn.to_node)
        });
        
        // Remove selected nodes (keep original IDs - do NOT renumber)
        self.nodes.retain(|node| !node.selected);
        
        // Clear any ongoing operations that might reference deleted nodes
        self.dragging_nodes.clear();
        self.node_drag_offsets.clear();
        self.connecting_from = None;
    }
    
    pub fn select_all_nodes(&mut self) {
        for node in &mut self.nodes {
            node.selected = true;
        }
    }
    
    pub fn deselect_all_nodes(&mut self) {
        for node in &mut self.nodes {
            node.selected = false;
        }
    }
    
    fn draw_color_button_and_dialog(&mut self, ui: &mut Ui, canvas_rect: Rect) {
        // Color button in bottom-left corner
        let button_size = Vec2::new(40.0, 40.0);
        let button_pos = Pos2::new(
            canvas_rect.min.x + 10.0,
            canvas_rect.max.y - button_size.y - 10.0
        );
        let button_rect = Rect::from_min_size(button_pos, button_size);
        
        // Draw color button
        let button_response = ui.allocate_rect(button_rect, Sense::click());
        let painter = ui.painter();
        
        // Button background
        painter.rect_filled(
            button_rect,
            5.0,
            if button_response.hovered() {
                Color32::from_rgb(70, 70, 70)
            } else {
                Color32::from_rgb(50, 50, 50)
            }
        );
        
        // Color preview circle
        let circle_center = button_rect.center();
        let circle_radius = 12.0;
        painter.circle_filled(circle_center, circle_radius, self.connection_color);
        painter.circle_stroke(circle_center, circle_radius, Stroke::new(2.0, Color32::WHITE));
        
        // Handle button click
        if button_response.clicked() {
            if self.color_dialog.is_open {
                self.color_dialog.close();
            } else {
                self.color_dialog.open_at(Pos2::new(
                    button_pos.x + button_size.x + 10.0,
                    button_pos.y
                ));
            }
        }
        
        // Show color dialog if open and handle color changes
        if self.color_dialog.show(ui) {
            self.connection_color = self.color_dialog.get_selected_color();
        }
    }
}

static mut ADVANCED_GRAPH: Option<AdvancedNodeGraph> = None;

pub fn show_advanced_node_graph(ui: &mut Ui, strings: &Strings) {
    unsafe {
        let graph_ptr = std::ptr::addr_of_mut!(ADVANCED_GRAPH);
        if (*graph_ptr).is_none() {
            *graph_ptr = Some(AdvancedNodeGraph::default());
        }
        
        if let Some(graph) = (*graph_ptr).as_mut() {
            graph.show(ui, strings);
        }
    }
}

/// Add a node to the advanced node graph from external sources
pub fn add_node_to_canvas(node_def: &crate::node_system::NodeDefinition) {
    add_node_to_canvas_at_position(node_def, None);
}

/// Add a node to the advanced node graph at a specific position
pub fn add_node_to_canvas_at_position(node_def: &crate::node_system::NodeDefinition, position: Option<Pos2>) {
    unsafe {
        let graph_ptr = std::ptr::addr_of_mut!(ADVANCED_GRAPH);
        if (*graph_ptr).is_none() {
            *graph_ptr = Some(AdvancedNodeGraph::default());
        }
        
        if let Some(graph) = (*graph_ptr).as_mut() {
            let pos = if let Some(screen_pos) = position {
                // Convert screen position to world position
                // This is a simplified conversion - in a real implementation,
                // we would need access to the canvas rect and proper coordinate transformation
                let world_pos = Pos2::new(
                    (screen_pos.x - 200.0) / graph.zoom + graph.pan_offset.x,
                    (screen_pos.y - 100.0) / graph.zoom + graph.pan_offset.y
                );
                world_pos
            } else {
                // Default position (center of canvas)
                Pos2::new(300.0, 200.0)
            };
            graph.add_node_from_definition(node_def, pos);
        }
    }
}