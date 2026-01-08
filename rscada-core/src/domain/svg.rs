use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SvgSymbol {
    pub id: Uuid,
    pub name: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SvgPropertyType {
    Bool,
    Number,
    String,
    Color,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SvgProperty {
    pub name: String,
    pub property_type: SvgPropertyType,
    pub default_value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SvgBinding {
    pub property_name: String,
    pub tag_id: Uuid,
    pub expression: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SvgEventType {
    Click,
    MouseDown,
    MouseUp,
    MouseEnter,
    MouseLeave,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SvgEvent {
    pub event_type: SvgEventType,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SvgScriptPolicy {
    pub allow_timers: bool,
    pub allow_tag_read: bool,
    pub allow_tag_write: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SvgAnimation {
    pub target_id: String,
    pub attribute_name: String,
    pub from: String,
    pub to: String,
    pub dur_ms: u64,
    pub repeat: bool,
}

