use eframe::egui::Pos2;

#[derive(Debug, Clone)]
pub enum ShortcutAction {
    Copy,
    Cut,
    Paste(Pos2),
    Delete,
    SelectAll,
    DeselectAll,
    Undo,
}

// ShortcutManager removed - shortcuts are now handled directly in node_graph_advanced.rs
// This file now only contains the ShortcutAction enum for type definitions