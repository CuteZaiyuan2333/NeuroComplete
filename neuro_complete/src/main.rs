use eframe::egui;
use serde::Deserialize;
use std::fs;
use std::sync::{Arc, Mutex};

mod fog_shader;
use fog_shader::FogShaderManager;
mod node_system;
use node_system::NodeManager;

#[derive(Deserialize)]
struct Strings {
    title: String,
    start_game: String,
    sandbox_mode: String,
    settings: String,
    exit: String,
    component: String,
    main_menu: String,
    files: String,
    readme: String,
    paste: String,
    copy: String,
    cut: String,
    refresh: String,
}

#[derive(PartialEq, Clone)]
enum AppState {
    Startup,
    Menu,
    Sandbox,
}

struct MyApp {
    strings: Strings,
    state: AppState,
    fade_alpha: f32,  // For fade animation: 1.0 = fully opaque, 0.0 = fully transparent
    fog: Option<Arc<Mutex<FogShaderManager>>>,
    node_manager: NodeManager,
}

impl MyApp {
    fn new() -> Self {
        let contents = fs::read_to_string("assets/strings.json").expect("Failed to read strings.json");
        let strings: Strings = serde_json::from_str(&contents).expect("Failed to parse JSON");
        
        let mut node_manager = NodeManager::new();
        // Load nodes from JSON directory
        let json_path = std::path::Path::new("../原件JSON实现");
        if json_path.exists() {
            node_manager.load_all(json_path);
        }
        
        Self { strings, state: AppState::Startup, fade_alpha: 1.0, fog: None, node_manager }
    }
    fn draw_fog_overlay(&self, painter: &egui::Painter, rect: egui::Rect, time: f32) {
         // Simple procedural fog using layered moving blobs. No external RNG or shader needed.
         let base_alpha = (self.fade_alpha).clamp(0.0, 1.0);
         // Dark backdrop
         painter.rect_filled(rect, 0.0, egui::Color32::from_rgba_premultiplied(0, 0, 0, (255.0 * base_alpha) as u8));

         // Add some moving gray blobs to mimic fog feeling (lightweight)
         let center = rect.center();
         let blob_count = 24;
         let golden = 2.39996323_f32; // golden angle in radians
         for i in 0..blob_count {
             let ii = i as f32;
             let t = time * 0.25 + ii * 0.17;
             let angle = ii * golden + t * 0.6;
             let radius = 140.0 + (t * 1.7 + ii * 0.33).sin() * 80.0 + ii * 4.0;
             let pos = center + egui::vec2(angle.cos(), angle.sin()) * radius.min(rect.width().max(rect.height())) * 0.3;
             let size = 150.0 + (t * 0.9 + ii * 0.21).cos().abs() * 180.0;
             let alpha = (0.06 + 0.06 * (ii / blob_count as f32)).min(0.14) * base_alpha;
             painter.circle_filled(pos, size, egui::Color32::from_rgba_premultiplied(180, 180, 180, (255.0 * alpha) as u8));
         }
     }
}

mod menu;
mod sandbox_editor;

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        match self.state {
            AppState::Startup => {
                // Only show menu after fog has faded out significantly
                if self.fade_alpha < 0.3 {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        menu::show_menu(ui, &self.strings, frame, &mut self.state);
                    });
                } else {
                    // Draw empty central panel to consume the full area
                    egui::CentralPanel::default().show(ctx, |_ui| {
                        // Empty - just reserve the space to block interactions
                    });
                }

                let screen_rect = ctx.screen_rect();
                let time = ctx.input(|i| i.time) as f32;
                let fade_alpha = self.fade_alpha;

                // Try GPU path via egui_glow paint callback
                if frame.gl().is_some() {
                    // Initialize manager lazily
                    if self.fog.is_none() {
                        self.fog = Some(Arc::new(Mutex::new(FogShaderManager::new())));
                    }
                    if let Some(fog_arc) = &self.fog {
                        let fog_arc = fog_arc.clone();
                        let rect = screen_rect;
                        let callback = egui_glow::CallbackFn::new(move |_info, painter| {
                            // Obtain GL context from painter to avoid capturing non-Send Arc<glow::Context>
                            let gl = painter.gl();
                            let resolution = [rect.width(), rect.height()];
                            if let Ok(mut fog) = fog_arc.lock() {
                                let _ = fog.initialize(gl);
                                fog.render(gl, time, resolution, fade_alpha);
                            }
                        });

                        let paint_callback = egui::PaintCallback {
                            rect: screen_rect,
                            callback: std::sync::Arc::new(callback),
                        };
                        let id = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("fog_glow_overlay"));
                        ctx.layer_painter(id).add(egui::Shape::Callback(paint_callback));
                    } else {
                        // Fallback to CPU fog
                        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("fog_overlay")));
                        self.draw_fog_overlay(&painter, screen_rect, time);
                    }
                } else {
                    // Fallback to CPU fog
                    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("fog_overlay")));
                    self.draw_fog_overlay(&painter, screen_rect, time);
                }

                // Only allow click to start fade if fog is at full opacity
                if ctx.input(|i| i.pointer.any_click()) && self.fade_alpha > 0.9 {
                    self.fade_alpha = 0.9;
                }
                if self.fade_alpha < 1.0 {
                    self.fade_alpha -= ctx.input(|i| i.stable_dt) * 1.25;  // Slower fade: was 2.5, now 1.25
                    if self.fade_alpha <= 0.0 {
                        self.fade_alpha = 0.0;
                        // Cleanup GL resources before leaving Startup
                        if let Some(gl) = frame.gl() {
                            if let Some(fog_arc) = &self.fog {
                                if let Ok(mut fog) = fog_arc.lock() {
                                    fog.cleanup(&gl);
                                }
                            }
                        }
                        self.state = AppState::Menu;
                    }
                }
                ctx.request_repaint();
            }
            AppState::Menu => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let previous_state = self.state.clone();
                    menu::show_menu(ui, &self.strings, frame, &mut self.state);
                    
                    // Check if state changed to Sandbox and resize window
                    if previous_state == AppState::Menu && self.state == AppState::Sandbox {
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(1280.0, 720.0)));
                    }
                });
            }
            AppState::Sandbox => {
                sandbox_editor::show_sandbox(ctx, &self.strings, frame, &mut self.state, &mut self.node_manager);
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "NeuroComplete",
        options,
        Box::new(|_cc| Box::new(MyApp::new())),
    )
}
