//! Node System Core
//! Defines node types, parsing logic, and category management for component display.

pub mod loader;
pub mod generator;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use crate::node_system::generator::{NodeGenerator, NodeGenerationConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeComponent {
    pub name: String,
    #[serde(rename = "type")]
    pub type_: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeIO {
    pub name: String,
    #[serde(rename = "type")]
    pub type_: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeDefinition {
    pub name: String,
    pub inputs: Vec<NodeIO>,
    pub outputs: Vec<NodeIO>,
    pub components: Vec<NodeComponent>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum NodeCategory {
    Basic,
    Common,
    Advanced,
    IO,
}

impl NodeCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            NodeCategory::Basic => "Basic Components",
            NodeCategory::Common => "Common Modules",
            NodeCategory::Advanced => "Advanced Modules",
            NodeCategory::IO => "IO Components",
        }
    }
}

/// NodeManager: Loads node definitions from JSON files and manages unlock state.
pub struct NodeManager {
    pub nodes: BTreeMap<NodeCategory, Vec<NodeDefinition>>,
    pub unlocked: BTreeMap<String, bool>, // node name -> unlocked
    pub generator: NodeGenerator,
}

impl NodeManager {
    pub fn new() -> Self {
        Self {
            nodes: BTreeMap::new(),
            unlocked: BTreeMap::new(),
            generator: NodeGenerator::new(),
        }
    }
    pub fn load_all<P: AsRef<std::path::Path>>(&mut self, root: P) {
        let loaded = loader::load_nodes_from_dir(root.as_ref());
        for (cat, node) in loaded {
            self.nodes.entry(cat).or_default().push(node);
        }
        // 按首字母排序
        for nodes in self.nodes.values_mut() {
            nodes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        }
    }
    pub fn unlocked_nodes(&self) -> BTreeMap<NodeCategory, Vec<&NodeDefinition>> {
        let mut map = BTreeMap::new();
        for (cat, nodes) in &self.nodes {
            let filtered = nodes.iter().filter(|n| self.unlocked.get(&n.name).copied().unwrap_or(true)).collect();
            map.insert(*cat, filtered);
        }
        map
    }
    #[allow(dead_code)]
    pub fn all_nodes(&self) -> &BTreeMap<NodeCategory, Vec<NodeDefinition>> {
        &self.nodes
    }
    #[allow(dead_code)]
    pub fn set_unlocked(&mut self, node_name: &str, unlocked: bool) {
        self.unlocked.insert(node_name.to_string(), unlocked);
    }

    /// Generate a new node from configuration
    pub fn generate_node(&self, config: &NodeGenerationConfig) -> Result<NodeDefinition, String> {
        self.generator.generate_node(config)
    }

    /// Generate multiple nodes from configurations
    #[allow(dead_code)]
    pub fn generate_batch(&self, configs: &[NodeGenerationConfig]) -> Vec<Result<NodeDefinition, String>> {
        self.generator.generate_batch(configs)
    }

    /// Generate activation function nodes
    pub fn generate_activation_functions(&self) -> Vec<Result<NodeDefinition, String>> {
        self.generator.generate_activation_functions()
    }

    /// Generate loss function nodes
    pub fn generate_loss_functions(&self) -> Vec<Result<NodeDefinition, String>> {
        self.generator.generate_loss_functions()
    }

    /// Add a generated node to the manager
    pub fn add_generated_node(&mut self, node: NodeDefinition, category: NodeCategory) {
        self.nodes.entry(category).or_insert_with(Vec::new).push(node);
        // Sort nodes by name after adding
        if let Some(nodes) = self.nodes.get_mut(&category) {
            nodes.sort_by(|a, b| a.name.cmp(&b.name));
        }
    }

    /// Get available generator templates
    pub fn get_generator_templates(&self) -> Vec<String> {
        self.generator.get_template_names()
    }
}