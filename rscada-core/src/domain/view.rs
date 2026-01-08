use std::collections::HashMap;
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use crate::domain::svg::{SvgBinding, SvgEvent, SvgAnimation};

fn default_true() -> bool { true }

/// HMI 视图定义 (View)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct View {
    pub id: Uuid,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub content: String, // JSON string of Vec<Widget>
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Widget {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String, // "rect", "text", "circle"
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub color: String,
    pub text: String,
    pub tag_id: Option<Uuid>,
    #[serde(default)]
    pub locked: bool,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub properties: HashMap<String, String>,
    
    // Advanced Visualization Features
    #[serde(default)]
    pub bindings: Vec<SvgBinding>,
    #[serde(default)]
    pub events: Vec<SvgEvent>,
    #[serde(default)]
    pub animations: Vec<SvgAnimation>,
}
