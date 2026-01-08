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

impl AlarmCondition {
    pub fn check(&self, value: f64) -> bool {
        match self {
            AlarmCondition::HighHigh(limit) => value >= *limit,
            AlarmCondition::High(limit) => value >= *limit,
            AlarmCondition::Low(limit) => value <= *limit,
            AlarmCondition::LowLow(limit) => value <= *limit,
            AlarmCondition::Equal(target) => (value - target).abs() < f64::EPSILON,
            AlarmCondition::NotEqual(target) => (value - target).abs() > f64::EPSILON,
            AlarmCondition::True => value != 0.0,
            AlarmCondition::False => value == 0.0,
            AlarmCondition::Change => true, // Caller must handle "Change" logic by comparing with prev
        }
    }
}

/// 报警记录
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AlarmRecord {
    pub id: Uuid,
    /// 规则ID
    pub rule_id: Uuid,
    /// 标签ID
    pub tag_id: Uuid,
    /// 报警等级
    pub level: AlarmLevel,
    /// 报警消息
    pub message: String,
    /// 触发值
    pub value: f64,
    /// 开始时间
    pub start_time: chrono::DateTime<chrono::Utc>,
    /// 结束时间 (恢复正常的时间)
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
    /// 确认时间
    pub ack_time: Option<chrono::DateTime<chrono::Utc>>,
    /// 确认人
    pub ack_user: Option<String>,
    /// 当前状态
    pub status: AlarmStatus,
}

/// 报警状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AlarmStatus {
    /// 激活 (未确认)
    Active,
    /// 已确认 (但在报警中)
    Acked,
    /// 已清除 (未确认)
    Cleared,
    /// 历史 (已清除且已确认)
    History,
}
