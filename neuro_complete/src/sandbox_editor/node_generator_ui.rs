//! Node generator UI: Interface for programmatically generating nodes

use crate::node_system::{
    NodeManager, NodeDefinition, NodeCategory,
    generator::{NodeGenerationConfig, helpers}
};
use eframe::egui::{Ui, ScrollArea, ComboBox, Grid, Align, Layout, Color32};
use std::collections::HashMap;

/// UI state for the node generator
pub struct NodeGeneratorUI {
    // Current generation configuration
    pub current_config: NodeGenerationConfig,
    // UI state
    pub selected_template: String,
    pub custom_name: String,
    pub custom_input_name: String,
    pub custom_input_type: String,
    pub custom_output_name: String,
    pub custom_output_type: String,
    pub custom_component_name: String,
    pub custom_component_type: String,
    pub parameter_key: String,
    pub parameter_value: String,
    // Generated nodes preview
    pub generated_nodes: Vec<NodeDefinition>,
    pub generation_error: Option<String>,
    // Quick generation options
    pub show_quick_generators: bool,
}

impl Default for NodeGeneratorUI {
    fn default() -> Self {
        Self {
            current_config: NodeGenerationConfig {
                name: "CustomNode".to_string(),
                template_name: None,
                custom_inputs: Vec::new(),
                custom_outputs: Vec::new(),
                custom_components: Vec::new(),
                parameters: HashMap::new(),
            },
            selected_template: "None".to_string(),
            custom_name: "CustomNode".to_string(),
            custom_input_name: String::new(),
            custom_input_type: "Float".to_string(),
            custom_output_name: String::new(),
            custom_output_type: "Float".to_string(),
            custom_component_name: String::new(),
            custom_component_type: "TextBox".to_string(),
            parameter_key: String::new(),
            parameter_value: String::new(),
            generated_nodes: Vec::new(),
            generation_error: None,
            show_quick_generators: true,
        }
    }
}

impl NodeGeneratorUI {
    pub fn new() -> Self {
        Self {
            current_config: NodeGenerationConfig {
                name: String::new(),
                template_name: None,
                custom_inputs: Vec::new(),
                custom_outputs: Vec::new(),
                custom_components: Vec::new(),
                parameters: std::collections::HashMap::new(),
            },
            selected_template: String::new(),
            custom_name: String::new(),
            custom_input_name: String::new(),
            custom_input_type: String::new(),
            custom_output_name: String::new(),
            custom_output_type: String::new(),
            custom_component_name: String::new(),
            custom_component_type: String::new(),
            parameter_key: String::new(),
            parameter_value: String::new(),
            generated_nodes: Vec::new(),
            generation_error: None,
            show_quick_generators: true,
        }
    }
    pub fn show(&mut self, ui: &mut Ui, node_manager: &mut NodeManager) {
        ScrollArea::vertical().show(ui, |ui| {
            ui.heading("Node Generator");
            ui.separator();

            // Quick generation section
            if self.show_quick_generators {
                self.show_quick_generators(ui, node_manager);
                ui.separator();
            }

            // Custom node generation section
            self.show_custom_generator(ui, node_manager);
            ui.separator();

            // Generated nodes preview
            self.show_generated_nodes_preview(ui, node_manager);
        });
    }

    fn show_quick_generators(&mut self, ui: &mut Ui, node_manager: &mut NodeManager) {
        ui.collapsing("Quick Generators", |ui| {
            Grid::new("quick_generators_grid")
                .num_columns(2)
                .spacing([10.0, 4.0])
                .show(ui, |ui| {
                    // Generate activation functions
                    ui.label("Activation Functions:");
                    if ui.button("Generate All Activations").clicked() {
                        match node_manager.generate_activation_functions() {
                            results => {
                                self.generated_nodes.clear();
                                self.generation_error = None;
                                for result in results {
                                    match result {
                                        Ok(node) => self.generated_nodes.push(node),
                                        Err(e) => self.generation_error = Some(e),
                                    }
                                }
                            }
                        }
                    }
                    ui.end_row();

                    // Generate loss functions
                    ui.label("Loss Functions:");
                    if ui.button("Generate All Loss Functions").clicked() {
                        match node_manager.generate_loss_functions() {
                            results => {
                                self.generated_nodes.clear();
                                self.generation_error = None;
                                for result in results {
                                    match result {
                                        Ok(node) => self.generated_nodes.push(node),
                                        Err(e) => self.generation_error = Some(e),
                                    }
                                }
                            }
                        }
                    }
                    ui.end_row();

                    // Generate layer modules
                    ui.label("Layer Modules:");
                    if ui.button("Generate Common Layers").clicked() {
                        let layer_types = vec![
                            ("Dense", "Dense"),
                            ("Conv2D", "Convolutional2D"),
                            ("MaxPool", "MaxPooling"),
                            ("BatchNorm", "BatchNormalization"),
                        ];
                        
                        self.generated_nodes.clear();
                        self.generation_error = None;
                        
                        for (name, layer_type) in layer_types {
                            let config = helpers::layer_module_node(name, layer_type);
                            match node_manager.generate_node(&config) {
                                Ok(node) => self.generated_nodes.push(node),
                                Err(e) => self.generation_error = Some(e),
                            }
                        }
                    }
                    ui.end_row();

                    // Generate IO components
                    ui.label("IO Components:");
                    if ui.button("Generate IO Components").clicked() {
                        let io_types = vec![
                            ("Serial", "Serial"),
                            ("TCP", "TCP"),
                            ("File", "File"),
                            ("Database", "Database"),
                        ];
                        
                        self.generated_nodes.clear();
                        self.generation_error = None;
                        
                        for (name, data_type) in io_types {
                            let config = helpers::io_component_node(name, data_type);
                            match node_manager.generate_node(&config) {
                                Ok(node) => self.generated_nodes.push(node),
                                Err(e) => self.generation_error = Some(e),
                            }
                        }
                    }
                    ui.end_row();
                });
        });
    }

    fn show_custom_generator(&mut self, ui: &mut Ui, node_manager: &mut NodeManager) {
        ui.collapsing("Custom Node Generator", |ui| {
            Grid::new("custom_generator_grid")
                .num_columns(2)
                .spacing([10.0, 4.0])
                .show(ui, |ui| {
                    // Node name
                    ui.label("Node Name:");
                    ui.text_edit_singleline(&mut self.custom_name);
                    ui.end_row();

                    // Template selection
                    ui.label("Template:");
                    let templates = node_manager.get_generator_templates();
                    let mut template_options = vec!["None".to_string()];
                    template_options.extend(templates);
                    
                    ComboBox::from_label("")
                        .selected_text(&self.selected_template)
                        .show_ui(ui, |ui| {
                            for template in &template_options {
                                ui.selectable_value(&mut self.selected_template, template.clone(), template);
                            }
                        });
                    ui.end_row();
                });

            ui.separator();

            // Custom inputs section
            ui.collapsing("Custom Inputs", |ui| {
                Grid::new("custom_inputs_grid")
                    .num_columns(3)
                    .spacing([10.0, 4.0])
                    .show(ui, |ui| {
                        ui.label("Input Name:");
                        ui.text_edit_singleline(&mut self.custom_input_name);
                        if ui.button("Add Input").clicked() && !self.custom_input_name.is_empty() {
                            self.current_config.custom_inputs.push(
                                crate::node_system::NodeIO {
                                    name: self.custom_input_name.clone(),
                                    type_: self.custom_input_type.clone(),
                                }
                            );
                            self.custom_input_name.clear();
                        }
                        ui.end_row();

                        ui.label("Input Type:");
                        ui.text_edit_singleline(&mut self.custom_input_type);
                        ui.label("");
                        ui.end_row();
                    });

                // Show current inputs
                let mut to_remove_input = None;
                for (i, input) in self.current_config.custom_inputs.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}: {}", input.name, input.type_));
                        if ui.small_button("Remove").clicked() {
                            to_remove_input = Some(i);
                        }
                    });
                }
                if let Some(i) = to_remove_input {
                    self.current_config.custom_inputs.remove(i);
                }
            });

            // Custom outputs section
            ui.collapsing("Custom Outputs", |ui| {
                Grid::new("custom_outputs_grid")
                    .num_columns(3)
                    .spacing([10.0, 4.0])
                    .show(ui, |ui| {
                        ui.label("Output Name:");
                        ui.text_edit_singleline(&mut self.custom_output_name);
                        if ui.button("Add Output").clicked() && !self.custom_output_name.is_empty() {
                            self.current_config.custom_outputs.push(
                                crate::node_system::NodeIO {
                                    name: self.custom_output_name.clone(),
                                    type_: self.custom_output_type.clone(),
                                }
                            );
                            self.custom_output_name.clear();
                        }
                        ui.end_row();

                        ui.label("Output Type:");
                        ui.text_edit_singleline(&mut self.custom_output_type);
                        ui.label("");
                        ui.end_row();
                    });

                // Show current outputs
                let mut to_remove_output = None;
                for (i, output) in self.current_config.custom_outputs.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}: {}", output.name, output.type_));
                        if ui.small_button("Remove").clicked() {
                            to_remove_output = Some(i);
                        }
                    });
                }
                if let Some(i) = to_remove_output {
                    self.current_config.custom_outputs.remove(i);
                }
            });

            // Custom components section
            ui.collapsing("Custom Components", |ui| {
                Grid::new("custom_components_grid")
                    .num_columns(3)
                    .spacing([10.0, 4.0])
                    .show(ui, |ui| {
                        ui.label("Component Name:");
                        ui.text_edit_singleline(&mut self.custom_component_name);
                        if ui.button("Add Component").clicked() && !self.custom_component_name.is_empty() {
                            self.current_config.custom_components.push(
                                crate::node_system::NodeComponent {
                                    name: self.custom_component_name.clone(),
                                    type_: self.custom_component_type.clone(),
                                }
                            );
                            self.custom_component_name.clear();
                        }
                        ui.end_row();

                        ui.label("Component Type:");
                        ui.text_edit_singleline(&mut self.custom_component_type);
                        ui.label("");
                        ui.end_row();
                    });

                // Show current components
                let mut to_remove_component = None;
                for (i, component) in self.current_config.custom_components.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}: {}", component.name, component.type_));
                        if ui.small_button("Remove").clicked() {
                            to_remove_component = Some(i);
                        }
                    });
                }
                if let Some(i) = to_remove_component {
                    self.current_config.custom_components.remove(i);
                }
            });

            // Parameters section
            ui.collapsing("Parameters", |ui| {
                Grid::new("parameters_grid")
                    .num_columns(3)
                    .spacing([10.0, 4.0])
                    .show(ui, |ui| {
                        ui.label("Parameter Key:");
                        ui.text_edit_singleline(&mut self.parameter_key);
                        if ui.button("Add Parameter").clicked() && !self.parameter_key.is_empty() {
                            self.current_config.parameters.insert(
                                self.parameter_key.clone(),
                                self.parameter_value.clone()
                            );
                            self.parameter_key.clear();
                            self.parameter_value.clear();
                        }
                        ui.end_row();

                        ui.label("Parameter Value:");
                        ui.text_edit_singleline(&mut self.parameter_value);
                        ui.label("");
                        ui.end_row();
                    });

                // Show current parameters
                let mut param_to_remove = None;
                for (key, value) in self.current_config.parameters.iter() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}: {}", key, value));
                        if ui.small_button("Remove").clicked() {
                            param_to_remove = Some(key.clone());
                        }
                    });
                }
                if let Some(key) = param_to_remove {
                    self.current_config.parameters.remove(&key);
                }
            });

            ui.separator();

            // Generate button
            ui.horizontal(|ui| {
                if ui.button("Generate Node").clicked() {
                    // Update config with current settings
                    self.current_config.name = self.custom_name.clone();
                    self.current_config.template_name = if self.selected_template == "None" {
                        None
                    } else {
                        Some(self.selected_template.clone())
                    };

                    // Generate the node
                    match node_manager.generate_node(&self.current_config) {
                        Ok(node) => {
                            self.generated_nodes = vec![node];
                            self.generation_error = None;
                        }
                        Err(e) => {
                            self.generation_error = Some(e);
                            self.generated_nodes.clear();
                        }
                    }
                }

                if ui.button("Clear All").clicked() {
                    self.current_config.custom_inputs.clear();
                    self.current_config.custom_outputs.clear();
                    self.current_config.custom_components.clear();
                    self.current_config.parameters.clear();
                    self.generated_nodes.clear();
                    self.generation_error = None;
                }
            });

            // Show generation error if any
            if let Some(error) = &self.generation_error {
                ui.colored_label(Color32::RED, format!("Error: {}", error));
            }
        });
    }

    fn show_generated_nodes_preview(&mut self, ui: &mut Ui, node_manager: &mut NodeManager) {
        if !self.generated_nodes.is_empty() {
            ui.collapsing("Generated Nodes Preview", |ui| {
                for (i, node) in self.generated_nodes.iter().enumerate() {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.heading(&node.name);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                // Category selection for adding to manager
                                let mut selected_category = NodeCategory::Basic;
                                ComboBox::from_id_source(format!("category_{}", i))
                                    .selected_text(selected_category.as_str())
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut selected_category, NodeCategory::Basic, "Basic Components");
                                        ui.selectable_value(&mut selected_category, NodeCategory::Common, "Common Modules");
                                        ui.selectable_value(&mut selected_category, NodeCategory::Advanced, "Advanced Modules");
                                        ui.selectable_value(&mut selected_category, NodeCategory::IO, "IO Components");
                                    });
                                
                                if ui.button("Add to Manager").clicked() {
                                    node_manager.add_generated_node(node.clone(), selected_category);
                                }
                            });
                        });

                        // Show node details
                        ui.label("Inputs:");
                        for input in &node.inputs {
                            ui.label(format!("  • {}: {}", input.name, input.type_));
                        }

                        ui.label("Outputs:");
                        for output in &node.outputs {
                            ui.label(format!("  • {}: {}", output.name, output.type_));
                        }

                        ui.label("Components:");
                        for component in &node.components {
                            ui.label(format!("  • {}: {}", component.name, component.type_));
                        }
                    });
                }

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Add All to Basic").clicked() {
                        for node in &self.generated_nodes {
                            node_manager.add_generated_node(node.clone(), NodeCategory::Basic);
                        }
                        self.generated_nodes.clear();
                    }
                    if ui.button("Clear Preview").clicked() {
                        self.generated_nodes.clear();
                    }
                });
            });
        }
    }
}