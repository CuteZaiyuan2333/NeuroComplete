pub mod topbar;
pub mod node_graph;
pub mod node_graph_advanced;
pub mod node_display;
pub mod content;
pub mod node_generator_ui;
pub mod readme_popup;
pub mod context_menu;
pub mod shortcuts;
pub mod color_dialog;
pub mod draggable_node;

use eframe::egui;
use eframe::egui::Context;
use crate::{AppState, Strings};
use crate::node_system::NodeManager;
use node_generator_ui::NodeGeneratorUI;
use std::sync::Mutex;
use std::sync::OnceLock;

pub fn show_sandbox(ctx: &Context, strings: &Strings, _frame: &mut eframe::Frame, state: &mut AppState, node_manager: &mut NodeManager) {
    static SHOW_README: OnceLock<Mutex<bool>> = OnceLock::new();
    static README_CONTENT: OnceLock<Mutex<String>> = OnceLock::new();
    static SELECTED_TAB: OnceLock<Mutex<usize>> = OnceLock::new();
    static GENERATOR_UI: OnceLock<Mutex<NodeGeneratorUI>> = OnceLock::new();
    
    let show_readme = SHOW_README.get_or_init(|| Mutex::new(false));
    let readme_content = README_CONTENT.get_or_init(|| Mutex::new(String::new()));
    let selected_tab = SELECTED_TAB.get_or_init(|| Mutex::new(0));
    let generator_ui = GENERATOR_UI.get_or_init(|| Mutex::new(NodeGeneratorUI::new()));
    
    // Ensure CentralPanel (canvas) is rendered first (bottom layer)
    egui::CentralPanel::default().show(ctx, |ui| {
        node_graph_advanced::show_advanced_node_graph(ui, strings);
    });
    
    // Then render other panels on top
    egui::TopBottomPanel::top("topbar").show(ctx, |ui| {
        let mut show_readme_guard = show_readme.lock().unwrap();
        topbar::show_topbar(ui, strings, state, &mut *show_readme_guard);
    });

    egui::SidePanel::right("content_panel").resizable(true).min_width(200.0).default_width(300.0).max_width(500.0).show(ctx, |ui| {
        // 按钮在面板顶部
        {
            let mut selected_tab_guard = selected_tab.lock().unwrap();
            node_display::show_buttons(ui, &mut *selected_tab_guard);
        }
        ui.separator();
        // 内容在按钮下方
        {
            let selected_tab_guard = selected_tab.lock().unwrap();
            let mut generator_ui_guard = generator_ui.lock().unwrap();
            content::show_content(
                ui, 
                &*selected_tab_guard, 
                node_manager,
                &mut *generator_ui_guard
            );
        }
    });

    // Windows and popups are rendered last (top layer)
    {
        let mut show_readme_guard = show_readme.lock().unwrap();
        if *show_readme_guard {
            let mut readme_content_guard = readme_content.lock().unwrap();
            readme_popup::show_readme_popup(ctx, &mut *show_readme_guard, &mut *readme_content_guard);
        }
    }
}