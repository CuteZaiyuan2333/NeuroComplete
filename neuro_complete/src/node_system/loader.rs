//! Node loader: loads node definitions from JSON files and categorizes them.

use crate::node_system::{NodeCategory, NodeDefinition};
use std::fs;
use std::path::Path;
use serde_json;

pub fn load_nodes_from_dir(root: &Path) -> Vec<(NodeCategory, NodeDefinition)> {
    let mut nodes = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            let category = match path.file_name().unwrap().to_str().unwrap() {
                "基础元件" => NodeCategory::Basic,
                "常用模块" => NodeCategory::Common,
                "高级模块" => NodeCategory::Advanced,
                "IO元件" => NodeCategory::IO,
                _ => continue,
            };
            for file in fs::read_dir(&path).unwrap() {
                let file = file.unwrap();
                let file_path = file.path();
                if file_path.extension().map(|e| e == "json").unwrap_or(false) {
                    let content = fs::read_to_string(&file_path).unwrap();
                    let node: NodeDefinition = serde_json::from_str(&content).unwrap();
                    nodes.push((category, node));
                }
            }
        }
    }
    nodes
}