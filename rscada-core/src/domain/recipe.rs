use uuid::Uuid;
use serde::{Deserialize, Serialize};

/// 配方实体
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Recipe {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub param_count: u32,
    pub created_at: chrono::DateTime<chrono::Utc>,
}
