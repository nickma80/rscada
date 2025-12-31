use uuid::Uuid;
use serde::{Deserialize, Serialize};
/// 设备实体
/// 设备包含多个标签
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Device {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub protocol: ProtocolConfig,
    pub tags: Vec<Tag>,
    pub enabled: bool,
}

/// 协议配置枚举
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", content = "config")]
pub enum ProtocolConfig {
    ModbusTcp {
        ip: String,
        port: u16,
        slave_id: u8,
    },
    ModbusRtu {
        port: String,
        baud_rate: u32,
        slave_id: u8,
    },
    // Future protocols: S7, MQTT, OPCUA
    Simulation,
}

/// 标签实体
/// 记录设备的属性特征
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Tag {
    pub id: Uuid,
    pub name: String,
    pub address: String,
    pub data_type: DataType,
    pub access_mode: AccessMode,
    pub description: Option<String>,
    pub scaling: Option<Scaling>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DataType {
    Boolean,
    Int16,
    UInt16,
    Int32,
    UInt32,
    Float32,
    Float64,
    String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AccessMode {
    ReadOnly,
    WriteOnly,
    ReadWrite,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Scaling {
    pub raw_min: f64,
    pub raw_max: f64,
    pub eng_min: f64,
    pub eng_max: f64,
}


/// 设备库实体
/// 包含多个设备
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeviceLibrary {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub version: String,
    pub devices: Vec<Device>,
}