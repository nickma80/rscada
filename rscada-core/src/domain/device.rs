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
    pub status: DeviceStatus,
}

impl Device {
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            description: None,
            protocol: ProtocolConfig::Simulation,
            tags: Vec::new(),
            enabled: true,
            status: DeviceStatus::Offline,
        }
    }

    pub fn add_tag(&mut self, tag: Tag) {
        self.tags.push(tag);
    }

    pub fn remove_tag(&mut self, tag_id: Uuid) -> Option<Tag> {
        if let Some(pos) = self.tags.iter().position(|t| t.id == tag_id) {
            Some(self.tags.remove(pos))
        } else {
            None
        }
    }

    pub fn update_tag(&mut self, tag_id: Uuid, name: String, address: String, data_type: DataType, access_mode: AccessMode, description: Option<String>, scaling: Option<Scaling>) -> Option<&Tag> {
        if let Some(tag) = self.tags.iter_mut().find(|t| t.id == tag_id) {
            tag.name = name;
            tag.address = address;
            tag.data_type = data_type;
            tag.access_mode = access_mode;
            tag.description = description;
            tag.scaling = scaling;
            Some(tag)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DeviceStatus {
    Online,
    Offline,
    Error,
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