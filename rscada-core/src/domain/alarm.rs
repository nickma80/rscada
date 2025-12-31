use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 报警规则实体
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AlarmRule {
    pub id: Uuid,
    pub name: String,
    /// 关联的标签 ID
    pub tag_id: Uuid,
    /// 报警等级
    pub level: AlarmLevel,
    /// 触发条件
    pub condition: AlarmCondition,
    /// 报警消息
    pub message: String,
    /// 是否启用
    pub enabled: bool,
    /// 触发延迟 (秒)
    pub delay_seconds: u32,
    /// 自动确认
    pub auto_ack: bool,
}

/// 报警等级
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AlarmLevel {
    Info,
    Warning,
    Critical,
}

/// 报警触发条件
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", content = "value")]
pub enum AlarmCondition {
    /// 高高限
    HighHigh(f64),
    /// 高限
    High(f64),
    /// 低限
    Low(f64),
    /// 低低限
    LowLow(f64),
    /// 等于 (数值)
    Equal(f64),
    /// 不等于 (数值)
    NotEqual(f64),
    /// 布尔值 True
    True,
    /// 布尔值 False
    False,
    /// 状态改变 (任何变化)
    Change,
}
