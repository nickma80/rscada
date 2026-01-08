use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WidgetPropertyType {
    Bool,
    Number,
    String,
    Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetProperty {
    pub id: String,
    pub name: String,
    pub property_type: WidgetPropertyType,
    pub default_value: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolWidget {
    pub id: String,
    pub name: String,
    pub category: String, // Full path category? or just immediate parent?
    pub file_path: String,
    pub default_width: f64,
    pub default_height: f64,
    pub properties: Vec<WidgetProperty>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCategory {
    pub name: String,
    pub widgets: Vec<ToolWidget>,
    pub sub_categories: Vec<ToolCategory>,
}

impl ToolCategory {
    pub fn new(name: String) -> Self {
        Self {
            name,
            widgets: Vec::new(),
            sub_categories: Vec::new(),
        }
    }
}
