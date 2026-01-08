use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use async_trait::async_trait;
use std::error::Error;
use super::device::Tag;

/// 标签值对象
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagValue {
    pub value: Value,
    pub quality: Quality,
    pub timestamp: DateTime<Utc>,
}

impl TagValue {
    pub fn new(value: Value, quality: Quality) -> Self {
        Self {
            value,
            quality,
            timestamp: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Int64(i64),
    UInt64(u64),
    Float64(f64),
    String(String),
    Null,
}

impl Value {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            Value::Int64(i) => Some(*i as f64),
            Value::UInt64(u) => Some(*u as f64),
            Value::Float64(f) => Some(*f),
            Value::String(s) => s.parse().ok(),
            Value::Null => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum Quality {
    Good = 192,
    Bad = 0,
    Uncertain = 64,
}

/// 驱动状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum DriverStatus {
    Disconnected,
    Connecting,
    Connected,
    Faulted,
}

/// 驱动接口 Trait
#[async_trait]
pub trait Driver: Send + Sync {
    /// 连接设备
    async fn connect(&mut self) -> Result<(), Box<dyn Error + Send + Sync>>;
    
    /// 断开连接
    async fn disconnect(&mut self) -> Result<(), Box<dyn Error + Send + Sync>>;
    
    /// 读取一组标签
    /// 返回的 Vec 顺序应与输入的 tags 顺序一致，或者包含 Tag ID 以便匹配
    async fn read_tags(&mut self, tags: &[Tag]) -> Result<Vec<TagValue>, Box<dyn Error + Send + Sync>>;
    
    /// 写入单个标签
    async fn write_tag(&mut self, tag: &Tag, value: Value) -> Result<(), Box<dyn Error + Send + Sync>>;
    
    /// 获取驱动健康状态
    fn status(&self) -> DriverStatus;
}
