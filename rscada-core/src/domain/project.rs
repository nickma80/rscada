use super::alarm::{AlarmRule, AlarmLevel, AlarmCondition};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use super::device::{Device, Tag, DataType, AccessMode, Scaling, ProtocolConfig};
use super::view::View;
use super::storage::StorageConfig;
use super::user::{User, Role};
use super::recipe::Recipe;

/// 工程聚合根
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub id: Uuid,
    pub name: Option<String>,
    pub description: Option<String>,
    pub version: String, 
    pub devices: Vec<Device>,
    pub views: Vec<View>,
    pub users: Vec<User>,
    pub alarm_rules: Vec<AlarmRule>,
    pub recipes: Vec<Recipe>,
    pub auth_policy: AuthPolicy,
    #[serde(default)]
    pub storage_config: Option<StorageConfig>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Project {
    pub fn new(name: Option<String>, description: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name,
            description: description,
            version: "1.0.0".to_string(),
            devices: Vec::new(),
            views: Vec::new(),
            users: Vec::new(),
            alarm_rules: Vec::new(),
            recipes: Vec::new(),
            auth_policy: AuthPolicy::default(),
            storage_config: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    pub fn add_device(&mut self, name: String) -> &Device {
        let device = Device::new(name);
        self.devices.push(device);
        self.devices.last().unwrap()
    }

    pub fn remove_device(&mut self, device_id: Uuid) -> Option<Device> {
        if let Some(pos) = self.devices.iter().position(|d| d.id == device_id) {
            let device = self.devices.remove(pos);
            // Remove associated alarm rules
            let tag_ids: Vec<Uuid> = device.tags.iter().map(|t| t.id).collect();
            if !tag_ids.is_empty() {
                self.alarm_rules.retain(|rule| !tag_ids.contains(&rule.tag_id));
            }
            Some(device)
        } else {
            None
        }
    }

    pub fn update_device(&mut self, id: Uuid, name: String, description: Option<String>, protocol_index: i32, enabled: bool) -> Option<&Device> {
        if let Some(device) = self.devices.iter_mut().find(|d| d.id == id) {
            device.name = name;
            device.description = description;
            device.enabled = enabled;
            
            match protocol_index {
                0 => {
                    if !matches!(device.protocol, ProtocolConfig::Simulation) {
                            device.protocol = ProtocolConfig::Simulation;
                    }
                },
                1 => {
                    if !matches!(device.protocol, ProtocolConfig::ModbusTcp { .. }) {
                        device.protocol = ProtocolConfig::ModbusTcp { ip: "127.0.0.1".to_string(), port: 502, slave_id: 1 };
                    }
                },
                2 => {
                    if !matches!(device.protocol, ProtocolConfig::ModbusRtu { .. }) {
                        device.protocol = ProtocolConfig::ModbusRtu { port: "COM1".to_string(), baud_rate: 9600, slave_id: 1 };
                    }
                },
                _ => {}
            }
            Some(device)
        } else {
            None
        }
    }

    pub fn add_tag(&mut self, device_id: Uuid, name: String, address: String, data_type: DataType, access_mode: AccessMode, description: Option<String>, scaling: Option<Scaling>) -> Option<&Tag> {
        if let Some(device) = self.devices.iter_mut().find(|d| d.id == device_id) {
            let tag = Tag {
                id: Uuid::new_v4(),
                name,
                address,
                data_type,
                access_mode,
                description,
                scaling,
            };
            device.add_tag(tag);
            device.tags.last()
        } else {
            None
        }
    }

    pub fn update_tag(&mut self, device_id: Uuid, tag_id: Uuid, name: String, address: String, data_type: DataType, access_mode: AccessMode, description: Option<String>, scaling: Option<Scaling>) -> Option<&Tag> {
        if let Some(device) = self.devices.iter_mut().find(|d| d.id == device_id) {
            device.update_tag(tag_id, name, address, data_type, access_mode, description, scaling)
        } else {
            None
        }
    }

    pub fn remove_tag(&mut self, device_id: Uuid, tag_id: Uuid) -> Option<()> {
        if let Some(device) = self.devices.iter_mut().find(|d| d.id == device_id) {
            if device.remove_tag(tag_id).is_some() {
                self.alarm_rules.retain(|r| r.tag_id != tag_id);
                return Some(());
            }
        }
        None
    }

    pub fn add_view(&mut self, name: String) -> &View {
        let view = View {
            id: Uuid::new_v4(),
            name,
            width: 800,
            height: 600,
            content: "[]".to_string(),
        };
        self.views.push(view);
        self.views.last().unwrap()
    }

    pub fn add_alarm_rule(&mut self, tag_id: Uuid, name: String, level: AlarmLevel, condition: AlarmCondition) -> &AlarmRule {
        let rule = AlarmRule {
            id: Uuid::new_v4(),
            name,
            tag_id,
            level,
            condition,
            message: String::new(),
            enabled: true,
            delay_seconds: 0,
            auto_ack: false,
        };
        self.alarm_rules.push(rule);
        self.alarm_rules.last().unwrap()
    }

    pub fn add_user(&mut self, username: String, password: String, role: Role) -> &User {
        let user = User {
            id: Uuid::new_v4(),
            username,
            password_hash: password,
            role,
            enabled: true,
        };
        self.users.push(user);
        self.users.last().unwrap()
    }

    pub fn update_user(&mut self, id: Uuid, username: String, password: String, role: Role) -> Option<&User> {
        if let Some(user) = self.users.iter_mut().find(|u| u.id == id) {
            user.username = username;
            if !password.is_empty() {
                user.password_hash = password;
            }
            user.role = role;
            Some(user)
        } else {
            None
        }
    }
}

impl Default for Project {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: None,
            description: None,
            version: "1.0.0".to_string(),
            devices: Vec::new(),
            views: Vec::new(),
            users: Vec::new(),
            alarm_rules: Vec::new(),
            recipes: Vec::new(),
            auth_policy: AuthPolicy::default(),
            storage_config: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }
}

/// 认证策略
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthPolicy {
    /// 是否强制要求登录
    pub require_login: bool,
    /// 自动登录的用户名 (若不要求登录，或作为默认用户)
    pub auto_login_user: Option<String>,
    /// 会话超时时间 (分钟)
    pub session_timeout: u32,
}

impl Default for AuthPolicy {
    fn default() -> Self {
        Self {
            require_login: true,
            auto_login_user: None,
            session_timeout: 60,
        }
    }
}

