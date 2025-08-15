//! Node generator: programmatically generates node definitions based on templates and configurations.

use crate::node_system::{NodeDefinition, NodeComponent, NodeIO};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Template for generating nodes with common patterns
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeTemplate {
    pub name_pattern: String,
    pub base_inputs: Vec<NodeIO>,
    pub base_outputs: Vec<NodeIO>,
    pub base_components: Vec<NodeComponent>,
    pub category: String,
    pub description: String,
}

/// Configuration for generating a specific node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeGenerationConfig {
    pub name: String,
    pub template_name: Option<String>,
    pub custom_inputs: Vec<NodeIO>,
    pub custom_outputs: Vec<NodeIO>,
    pub custom_components: Vec<NodeComponent>,
    pub parameters: HashMap<String, String>,
}

/// Node generator that creates node definitions programmatically
pub struct NodeGenerator {
    templates: HashMap<String, NodeTemplate>,
}

impl NodeGenerator {
    pub fn new() -> Self {
        let mut generator = Self {
            templates: HashMap::new(),
        };
        generator.load_default_templates();
        generator
    }

    /// Load default templates for common node patterns
    fn load_default_templates(&mut self) {
        // Basic computation node template
        self.templates.insert(
            "basic_computation".to_string(),
            NodeTemplate {
                name_pattern: "{name}Node".to_string(),
                base_inputs: vec![
                    NodeIO {
                        name: "Input".to_string(),
                        type_: "Float|Array<Float>".to_string(),
                    },
                ],
                base_outputs: vec![
                    NodeIO {
                        name: "Output".to_string(),
                        type_: "Float|Array<Float>".to_string(),
                    },
                ],
                base_components: vec![
                    NodeComponent {
                        name: "InputBox".to_string(),
                        type_: "TextBox".to_string(),
                    },
                    NodeComponent {
                        name: "OutputDisplay".to_string(),
                        type_: "NumberBox".to_string(),
                    },
                ],
                category: "Basic".to_string(),
                description: "Basic computation node template".to_string(),
            },
        );

        // Layer module template
        self.templates.insert(
            "layer_module".to_string(),
            NodeTemplate {
                name_pattern: "{name}LayerModule".to_string(),
                base_inputs: vec![
                    NodeIO {
                        name: "InputFeature".to_string(),
                        type_: "Array<Float>|Array<Array<Float>>".to_string(),
                    },
                    NodeIO {
                        name: "Parameters".to_string(),
                        type_: "Array<Float>".to_string(),
                    },
                ],
                base_outputs: vec![
                    NodeIO {
                        name: "OutputFeature".to_string(),
                        type_: "Array<Float>|Array<Array<Float>>".to_string(),
                    },
                ],
                base_components: vec![
                    NodeComponent {
                        name: "ParameterInput".to_string(),
                        type_: "TextBox".to_string(),
                    },
                    NodeComponent {
                        name: "InputFeatureInput".to_string(),
                        type_: "TextBox".to_string(),
                    },
                    NodeComponent {
                        name: "OutputFeatureDisplay".to_string(),
                        type_: "TextBox".to_string(),
                    },
                ],
                category: "Common".to_string(),
                description: "Neural network layer module template".to_string(),
            },
        );

        // IO component template
        self.templates.insert(
            "io_component".to_string(),
            NodeTemplate {
                name_pattern: "{name}Component".to_string(),
                base_inputs: vec![
                    NodeIO {
                        name: "DataInput".to_string(),
                        type_: "Float|Int|Bool|Vector|Image".to_string(),
                    },
                    NodeIO {
                        name: "PortNumber".to_string(),
                        type_: "Int".to_string(),
                    },
                ],
                base_outputs: vec![
                    NodeIO {
                        name: "DataOutput".to_string(),
                        type_: "Float|Int|Bool|Vector|Image".to_string(),
                    },
                ],
                base_components: vec![
                    NodeComponent {
                        name: "DataBox".to_string(),
                        type_: "TextBox".to_string(),
                    },
                    NodeComponent {
                        name: "PortNumberSetting".to_string(),
                        type_: "NumberBox".to_string(),
                    },
                ],
                category: "IO".to_string(),
                description: "Input/Output component template".to_string(),
            },
        );
    }

    /// Generate a node definition from a configuration
    pub fn generate_node(&self, config: &NodeGenerationConfig) -> Result<NodeDefinition, String> {
        let mut inputs = Vec::new();
        let mut outputs = Vec::new();
        let mut components = Vec::new();

        // If using a template, start with template data
        if let Some(template_name) = &config.template_name {
            if let Some(template) = self.templates.get(template_name) {
                // Start with template inputs/outputs/components
                inputs.extend(template.base_inputs.clone());
                outputs.extend(template.base_outputs.clone());
                components.extend(template.base_components.clone());
                
                // Apply parameter substitutions
                for input in &mut inputs {
                    self.apply_parameters(&mut input.name, &config.parameters);
                    self.apply_parameters(&mut input.type_, &config.parameters);
                }
                for output in &mut outputs {
                    self.apply_parameters(&mut output.name, &config.parameters);
                    self.apply_parameters(&mut output.type_, &config.parameters);
                }
                for component in &mut components {
                    self.apply_parameters(&mut component.name, &config.parameters);
                    self.apply_parameters(&mut component.type_, &config.parameters);
                }
            } else {
                return Err(format!("Template '{}' not found", template_name));
            }
        }

        // Add custom inputs/outputs/components
        inputs.extend(config.custom_inputs.clone());
        outputs.extend(config.custom_outputs.clone());
        components.extend(config.custom_components.clone());

        // Use the processed node name if available, otherwise use config name
        let final_name = if let Some(template_name) = &config.template_name {
            if let Some(template) = self.templates.get(template_name) {
                template.name_pattern.replace("{name}", &config.name)
            } else {
                config.name.clone()
            }
        } else {
            config.name.clone()
        };

        Ok(NodeDefinition {
            name: final_name,
            inputs,
            outputs,
            components,
        })
    }

    /// Apply parameter substitutions to a string
    fn apply_parameters(&self, text: &mut String, parameters: &HashMap<String, String>) {
        for (key, value) in parameters {
            let placeholder = format!("{{{}}}", key);
            *text = text.replace(&placeholder, value);
        }
    }

    /// Generate multiple nodes from a batch configuration
    pub fn generate_batch(&self, configs: &[NodeGenerationConfig]) -> Vec<Result<NodeDefinition, String>> {
        configs.iter().map(|config| self.generate_node(config)).collect()
    }

    /// Add a custom template
    #[allow(dead_code)]
    pub fn add_template(&mut self, name: String, template: NodeTemplate) {
        self.templates.insert(name, template);
    }

    /// Get available template names
    pub fn get_template_names(&self) -> Vec<String> {
        self.templates.keys().cloned().collect()
    }

    /// Generate a series of similar nodes with variations
    #[allow(dead_code)]
    pub fn generate_series(&self, base_config: &NodeGenerationConfig, variations: &[HashMap<String, String>]) -> Vec<Result<NodeDefinition, String>> {
        variations.iter().map(|variation| {
            let mut config = base_config.clone();
            // Apply variations to parameters
            for (key, value) in variation {
                config.parameters.insert(key.clone(), value.clone());
            }
            // Update name with variation if specified
            if let Some(name_suffix) = variation.get("name_suffix") {
                config.name = format!("{}{}", config.name, name_suffix);
            }
            self.generate_node(&config)
        }).collect()
    }

    /// Generate activation function nodes for different types
    pub fn generate_activation_functions(&self) -> Vec<Result<NodeDefinition, String>> {
        let activation_types = vec![
            ("ReLU", "Rectified Linear Unit"),
            ("Sigmoid", "Sigmoid Function"),
            ("Tanh", "Hyperbolic Tangent"),
            ("Softmax", "Softmax Function"),
            ("LeakyReLU", "Leaky ReLU Function"),
        ];

        activation_types.iter().map(|(name, _description)| {
            let config = NodeGenerationConfig {
                name: format!("{}Activation", name),
                template_name: Some("basic_computation".to_string()),
                custom_inputs: vec![
                    NodeIO {
                        name: "WeightedSum".to_string(),
                        type_: "Float|Array<Float>".to_string(),
                    },
                ],
                custom_outputs: vec![
                    NodeIO {
                        name: "ActivatedOutput".to_string(),
                        type_: "Float|Array<Float>".to_string(),
                    },
                ],
                custom_components: vec![
                    NodeComponent {
                        name: "ActivationTypeDisplay".to_string(),
                        type_: "Label".to_string(),
                    },
                ],
                parameters: HashMap::from([
                    ("activation_type".to_string(), name.to_string()),
                ]),
            };
            self.generate_node(&config)
        }).collect()
    }

    /// Generate loss function nodes
    pub fn generate_loss_functions(&self) -> Vec<Result<NodeDefinition, String>> {
        let loss_types = vec![
            "MeanSquaredError",
            "BinaryCrossEntropy",
            "CategoricalCrossEntropy",
            "MeanAbsoluteError",
        ];

        loss_types.iter().map(|loss_type| {
            let config = NodeGenerationConfig {
                name: format!("{}Loss", loss_type),
                template_name: Some("basic_computation".to_string()),
                custom_inputs: vec![
                    NodeIO {
                        name: "Prediction".to_string(),
                        type_: "Float|Array<Float>".to_string(),
                    },
                    NodeIO {
                        name: "Target".to_string(),
                        type_: "Float|Array<Float>".to_string(),
                    },
                ],
                custom_outputs: vec![
                    NodeIO {
                        name: "LossValue".to_string(),
                        type_: "Float".to_string(),
                    },
                ],
                custom_components: vec![
                    NodeComponent {
                        name: "LossTypeDisplay".to_string(),
                        type_: "Label".to_string(),
                    },
                ],
                parameters: HashMap::from([
                    ("loss_type".to_string(), loss_type.to_string()),
                ]),
            };
            self.generate_node(&config)
        }).collect()
    }
}

/// Helper functions for common node generation patterns
pub mod helpers {
    use super::*;

    /// Create a simple computation node configuration
    #[allow(dead_code)]
    pub fn simple_computation_node(name: &str, input_type: &str, output_type: &str) -> NodeGenerationConfig {
        NodeGenerationConfig {
            name: name.to_string(),
            template_name: Some("basic_computation".to_string()),
            custom_inputs: vec![
                NodeIO {
                    name: "Input".to_string(),
                    type_: input_type.to_string(),
                },
            ],
            custom_outputs: vec![
                NodeIO {
                    name: "Output".to_string(),
                    type_: output_type.to_string(),
                },
            ],
            custom_components: Vec::new(),
            parameters: HashMap::new(),
        }
    }

    /// Create a layer module configuration
    pub fn layer_module_node(name: &str, layer_type: &str) -> NodeGenerationConfig {
        NodeGenerationConfig {
            name: format!("{}Layer", name),
            template_name: Some("layer_module".to_string()),
            custom_inputs: Vec::new(),
            custom_outputs: Vec::new(),
            custom_components: vec![
                NodeComponent {
                    name: "LayerTypeDisplay".to_string(),
                    type_: "Label".to_string(),
                },
            ],
            parameters: HashMap::from([
                ("layer_type".to_string(), layer_type.to_string()),
            ]),
        }
    }

    /// Create an IO component configuration
    pub fn io_component_node(name: &str, data_type: &str) -> NodeGenerationConfig {
        NodeGenerationConfig {
            name: format!("{}IO", name),
            template_name: Some("io_component".to_string()),
            custom_inputs: Vec::new(),
            custom_outputs: Vec::new(),
            custom_components: vec![
                NodeComponent {
                    name: "DataTypeDisplay".to_string(),
                    type_: "Label".to_string(),
                },
            ],
            parameters: HashMap::from([
                ("data_type".to_string(), data_type.to_string()),
            ]),
        }
    }
}