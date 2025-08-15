use eframe::egui::{self, Ui, Color32, Vec2, Pos2, Rect};

#[derive(Debug, Clone)]
pub struct ColorDialog {
    pub is_open: bool,
    pub position: Pos2,
    pub selected_color: Color32,
    pub preset_colors: Vec<Color32>,
}

impl Default for ColorDialog {
    fn default() -> Self {
        Self {
            is_open: false,
            position: Pos2::ZERO,
            selected_color: Color32::from_rgb(100, 150, 255), // Default blue
            preset_colors: vec![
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
        }
    }
}

impl ColorDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open_at(&mut self, position: Pos2) {
        self.is_open = true;
        self.position = position;
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    pub fn show(&mut self, ui: &mut Ui) -> bool {
        if !self.is_open {
            return false;
        }

        let mut color_changed = false;
        
        // Create a window for the color dialog
        egui::Window::new("Connection Color")
            .fixed_pos(self.position)
            .fixed_size(Vec2::new(220.0, 180.0))
            .resizable(false)
            .collapsible(false)
            .show(ui.ctx(), |ui| {
                ui.vertical(|ui| {
                    ui.label("Select connection color:");
                    ui.add_space(8.0);
                    
                    // Color preview
                    let preview_rect = Rect::from_min_size(
                        ui.cursor().min,
                        Vec2::new(200.0, 20.0)
                    );
                    ui.allocate_rect(preview_rect, egui::Sense::hover());
                    ui.painter().rect_filled(
                        preview_rect,
                        2.0,
                        self.selected_color
                    );
                    ui.painter().rect_stroke(
                        preview_rect,
                        2.0,
                        egui::Stroke::new(1.0, Color32::GRAY)
                    );
                    ui.add_space(8.0);
                    
                    // Preset color grid
                    ui.label("Preset colors:");
                    ui.add_space(4.0);
                    
                    let colors_per_row = 5;
                    let color_size = 30.0;
                    let spacing = 4.0;
                    
                    for row in 0..(self.preset_colors.len() + colors_per_row - 1) / colors_per_row {
                        ui.horizontal(|ui| {
                            for col in 0..colors_per_row {
                                let index = row * colors_per_row + col;
                                if index < self.preset_colors.len() {
                                    let color = self.preset_colors[index];
                                    let color_rect = Rect::from_min_size(
                                        ui.cursor().min,
                                        Vec2::splat(color_size)
                                    );
                                    
                                    let response = ui.allocate_rect(color_rect, egui::Sense::click());
                                    
                                    // Draw color square
                                    ui.painter().rect_filled(
                                        color_rect,
                                        2.0,
                                        color
                                    );
                                    
                                    // Draw border (thicker if selected)
                                    let border_color = if color == self.selected_color {
                                        Color32::WHITE
                                    } else {
                                        Color32::GRAY
                                    };
                                    let border_width = if color == self.selected_color { 2.0 } else { 1.0 };
                                    
                                    ui.painter().rect_stroke(
                                        color_rect,
                                        2.0,
                                        egui::Stroke::new(border_width, border_color)
                                    );
                                    
                                    if response.clicked() {
                                        self.selected_color = color;
                                        color_changed = true;
                                    }
                                    
                                    ui.add_space(spacing);
                                }
                            }
                        });
                        ui.add_space(spacing);
                    }
                    
                    ui.add_space(8.0);
                    
                    // Close button
                    ui.horizontal(|ui| {
                        if ui.button("Close").clicked() {
                            self.close();
                        }
                    });
                });
            });
            
        color_changed
    }

    pub fn get_selected_color(&self) -> Color32 {
        self.selected_color
    }

    #[allow(dead_code)]
    pub fn set_selected_color(&mut self, color: Color32) {
        self.selected_color = color;
    }
}