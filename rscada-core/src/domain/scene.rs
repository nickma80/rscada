use uuid::Uuid;
use serde::{Deserialize, Serialize};

fn default_true() -> bool { true }

/// SCADA/HMI 场景定义
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Scene {
    pub id: Uuid,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub content: String, // JSON string of Vec<ViewComponent>
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ViewComponent {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String, // "rect", "text", "circle"
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub color: String,
    pub text: String,
    pub tag_id: Option<String>,
    #[serde(default)]
    pub locked: bool,
    #[serde(default = "default_true")]
    pub visible: bool,
}
