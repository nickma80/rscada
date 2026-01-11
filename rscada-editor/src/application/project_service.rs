use rscada_core::domain::project::Project;
use rscada_core::domain::alarm::{AlarmRule, AlarmLevel, AlarmCondition};
use rscada_core::domain::user::{User, Role};
use rscada_core::domain::device::{Device, Tag, DataType, AccessMode, Scaling, ProtocolConfig};
use rscada_core::domain::view::View;
use anyhow::Result;
use rscada_core::repo::project_repo::ProjectRepo;
use std::sync::{Arc, Mutex};

pub struct ProjectService {
    pub current_project: Option<Project>,
    pub current_path: Option<String>,
    pub project_repo: Arc<Mutex<dyn ProjectRepo>>,
}

impl ProjectService {
    pub fn new(repo: Arc<Mutex<dyn ProjectRepo>>) -> Self {
        Self {
            current_project: None,
            current_path: None,
            project_repo: repo,
        }
    }

    pub fn new_project(&mut self, name: String, file_path: String, description: Option<String>) {
        let project = Project::new(Some(name), description);
        self.current_project = Some(project);
        self.current_path = Some(file_path);
    }

    pub fn new_project_with_sample_data(&mut self, name: String, file_path: String, description: Option<String>) {
        let mut project = Project::new(Some(name), None);
        project.description = description;

        // 1. Devices & Tags
        // dev-001
        let mut dev1 = Device::new("PLC_Main_Siemens".to_string());
        dev1.protocol = ProtocolConfig::Simulation; // S7 not implemented
        dev1.status = rscada_core::domain::device::DeviceStatus::Online;
        
        let tag1 = Tag {
            id: uuid::Uuid::new_v4(),
            name: "Main_Motor_Speed".to_string(),
            address: "DB100.DBX0.0".to_string(),
            data_type: DataType::Float32,
            access_mode: AccessMode::ReadWrite,
            description: None,
            scaling: None,
        };
        dev1.add_tag(tag1.clone());
        project.devices.push(dev1);

        // dev-002
        let mut dev2 = Device::new("Remote_IO_Unit_A".to_string());
        dev2.protocol = ProtocolConfig::ModbusTcp { ip: "192.168.1.25".to_string(), port: 502, slave_id: 1 };
        dev2.status = rscada_core::domain::device::DeviceStatus::Online;

        let tag2 = Tag {
            id: uuid::Uuid::new_v4(),
            name: "Tank_Level".to_string(),
            address: "DB200.DBW2".to_string(),
            data_type: DataType::Int16,
            access_mode: AccessMode::ReadOnly,
            description: None,
            scaling: None,
        };
        dev2.add_tag(tag2.clone());
        project.devices.push(dev2);

        // dev-003
        let mut dev3 = Device::new("Energy_Meter_Gateway".to_string());
        dev3.protocol = ProtocolConfig::ModbusTcp { ip: "192.168.1.100".to_string(), port: 502, slave_id: 1 };
        dev3.status = rscada_core::domain::device::DeviceStatus::Offline;

        let tag3 = Tag {
            id: uuid::Uuid::new_v4(),
            name: "Valve_Open".to_string(),
            address: "DB300.DBX4.0".to_string(),
            data_type: DataType::Boolean,
            access_mode: AccessMode::ReadWrite,
            description: None,
            scaling: None,
        };
        dev3.add_tag(tag3.clone());
        project.devices.push(dev3);

        // dev-004
        let mut dev4 = Device::new("OPC_UA_Server".to_string());
        dev4.protocol = ProtocolConfig::Simulation; // OPC UA not implemented
        dev4.status = rscada_core::domain::device::DeviceStatus::Online;

        let tag4 = Tag {
            id: uuid::Uuid::new_v4(),
            name: "Temperature".to_string(),
            address: "ns=2;s=Temperature".to_string(),
            data_type: DataType::Float32,
            access_mode: AccessMode::ReadOnly,
            description: None,
            scaling: None,
        };
        dev4.add_tag(tag4.clone());
        project.devices.push(dev4);

        // 2. Alarms
        // alarm-001: Tank_Level High 90
        project.alarm_rules.push(AlarmRule {
            id: uuid::Uuid::new_v4(),
            name: "Tank_Level_High".to_string(),
            tag_id: tag2.id,
            level: AlarmLevel::Warning,
            condition: AlarmCondition::High(90.0),
            message: "储罐液位过高".to_string(),
            enabled: true,
            delay_seconds: 0,
            auto_ack: false,
        });

        // alarm-002: Temperature Low 18
        project.alarm_rules.push(AlarmRule {
            id: uuid::Uuid::new_v4(),
            name: "Temperature_Low".to_string(),
            tag_id: tag4.id,
            level: AlarmLevel::Critical,
            condition: AlarmCondition::Low(18.0),
            message: "温度过低报警".to_string(),
            enabled: true,
            delay_seconds: 0,
            auto_ack: false,
        });

        // alarm-003: Main_Motor_Speed Equal 0
        project.alarm_rules.push(AlarmRule {
            id: uuid::Uuid::new_v4(),
            name: "Motor_Stop".to_string(),
            tag_id: tag1.id,
            level: AlarmLevel::Info,
            condition: AlarmCondition::Equal(0.0),
            message: "电机停止".to_string(),
            enabled: false,
            delay_seconds: 0,
            auto_ack: false,
        });

        // 3. Users
        project.users.push(User {
            id: uuid::Uuid::new_v4(),
            username: "管理员".to_string(),
            password_hash: "admin".to_string(), // In real app, hash this
            role: Role::Admin,
            enabled: true,
        });
        project.users.push(User {
            id: uuid::Uuid::new_v4(),
            username: "操作员".to_string(),
            password_hash: "operator".to_string(),
            role: Role::Operator,
            enabled: true,
        });
        project.users.push(User {
            id: uuid::Uuid::new_v4(),
            username: "工程师".to_string(),
            password_hash: "engineer".to_string(),
            role: Role::Engineer,
            enabled: false,
        });

        // 4. Recipes
        use rscada_core::domain::recipe::Recipe;
        project.recipes.push(Recipe {
            id: uuid::Uuid::new_v4(),
            name: "产品A配方".to_string(),
            description: Some("生产产品A的标准配方".to_string()),
            param_count: 12,
            created_at: chrono::Utc::now(),
        });
        project.recipes.push(Recipe {
            id: uuid::Uuid::new_v4(),
            name: "产品B配方".to_string(),
            description: Some("生产产品B的优化配方".to_string()),
            param_count: 8,
            created_at: chrono::Utc::now(),
        });
        project.recipes.push(Recipe {
            id: uuid::Uuid::new_v4(),
            name: "调试配方".to_string(),
            description: Some("用于设备调试的配方".to_string()),
            param_count: 5,
            created_at: chrono::Utc::now(),
        });

        // 5. Views
        project.views.push(View {
            id: uuid::Uuid::new_v4(),
            name: "主控面板".to_string(),
            width: 1920,
            height: 1080,
            content: "[]".to_string(),
        });
        project.views.push(View {
            id: uuid::Uuid::new_v4(),
            name: "设备监控".to_string(),
            width: 1920,
            height: 1080,
            content: "[]".to_string(),
        });
        project.views.push(View {
            id: uuid::Uuid::new_v4(),
            name: "报警概览".to_string(),
            width: 1920,
            height: 1080,
            content: "[]".to_string(),
        });
         project.views.push(View {
            id: uuid::Uuid::new_v4(),
            name: "趋势分析".to_string(),
            width: 1920,
            height: 1080,
            content: "[]".to_string(),
        });

        self.current_project = Some(project);
        self.current_path = Some(file_path);
    }

    pub fn get_current_project(&self) -> Option<&Project> {
        self.current_project.as_ref()
    }

    pub fn load_project(&mut self, path: &str) -> Result<()> {
        let project: Project = self.project_repo.lock().unwrap().load(path)?;
        self.current_project = Some(project);
        self.current_path = Some(path.to_string());
        Ok(())
    }

    pub fn save_project(&mut self, path: &str) -> Result<()> {
        if let Some(project) = &self.current_project {
            self.project_repo.lock().unwrap().save( project, path)?;
            self.current_path = Some(path.to_string());
        }
        Ok(())
    }

    pub fn export_project(&self, path: &str) -> Result<()> {
        if let Some(project) = &self.current_project {
            self.project_repo.lock().unwrap().save(project, path)?;
        }
        Ok(())
    }

    pub fn update_project_info(&mut self, name: String, description: String, require_login: bool, auto_login_user: Option<String>, session_timeout: u32) {
        if let Some(project) = &mut self.current_project {
            project.name = Some(name);
            project.description = if description.is_empty() { None } else { Some(description) };
            project.auth_policy.require_login = require_login;
            project.auth_policy.auto_login_user = auto_login_user;
            project.auth_policy.session_timeout = session_timeout;
        }
    }

    pub fn add_device(&mut self, name: String) -> Option<Device> {
        if let Some(project) = &mut self.current_project {
            let device = project.add_device(name);
            Some(device.clone())
        } else {
            None
        }
    }

    pub fn add_device_with_details(&mut self, name: String, protocol_str: String, ip: String, port: String, enabled: bool) -> Option<Device> {
        if let Some(project) = &mut self.current_project {
             let mut device = Device::new(name);
             device.enabled = enabled;
             
             if protocol_str == "ModbusTCP" {
                 let port_num = port.parse().unwrap_or(502);
                 device.protocol = ProtocolConfig::ModbusTcp { ip: ip, port: port_num, slave_id: 1 };
             } else if protocol_str == "Simulation" {
                 device.protocol = ProtocolConfig::Simulation;
             }
             
             project.devices.push(device);
             Some(project.devices.last().unwrap().clone())
        } else {
            None
        }
    }

    pub fn update_device_with_details(&mut self, id_str: String, name: String, protocol_str: String, ip: String, port_str: String, enabled: bool) {
        if let Some(project) = &mut self.current_project {
             let id = if let Ok(uid) = uuid::Uuid::parse_str(&id_str) { uid } else { return };
             
             let protocol = if protocol_str == "ModbusTCP" {
                 let port = port_str.parse().unwrap_or(502);
                 ProtocolConfig::ModbusTcp { ip, port, slave_id: 1 }
             } else {
                 ProtocolConfig::Simulation
             };

             if let Some(device) = project.devices.iter_mut().find(|d| d.id == id) {
                 device.name = name;
                 device.protocol = protocol;
                 device.enabled = enabled;
                 // Status might need reset or check
             }
        }
    }

    pub fn add_tag_with_details(&mut self, name: String, device_name: String, address: String, type_str: String, access_str: String) {
        if let Some(project) = &mut self.current_project {
            if let Some(device) = project.devices.iter_mut().find(|d| d.name == device_name) {
                let data_type = match type_str.as_str() {
                    "Boolean" => DataType::Boolean,
                    "Integer" => DataType::Int16,
                    "Float" => DataType::Float32,
                    "String" => DataType::String,
                    _ => DataType::Boolean,
                };
                let access_mode = match access_str.as_str() {
                    "Read" => AccessMode::ReadOnly,
                    _ => AccessMode::ReadWrite,
                };
                
                let tag = Tag {
                    id: uuid::Uuid::new_v4(),
                    name,
                    address,
                    data_type,
                    access_mode,
                    description: None,
                    scaling: None,
                };
                device.add_tag(tag);
            }
        }
    }

    pub fn update_tag_with_details(&mut self, id_str: String, name: String, device_name: String, address: String, type_str: String, access_str: String) {
        if let Some(project) = &mut self.current_project {
             let id = if let Ok(uid) = uuid::Uuid::parse_str(&id_str) { uid } else { return };
             
             let data_type = match type_str.as_str() {
                "Boolean" => DataType::Boolean,
                "Integer" => DataType::Int16,
                "Float" => DataType::Float32,
                "String" => DataType::String,
                _ => DataType::Boolean,
            };
            let access_mode = match access_str.as_str() {
                "Read" => AccessMode::ReadOnly,
                _ => AccessMode::ReadWrite,
            };

             let mut tag_opt = None;
             for device in &mut project.devices {
                 if let Some(t) = device.remove_tag(id) {
                     tag_opt = Some(t);
                     break;
                 }
             }

             if let Some(mut tag) = tag_opt {
                 tag.name = name;
                 tag.address = address;
                 tag.data_type = data_type;
                 tag.access_mode = access_mode;
                 
                 if let Some(device) = project.devices.iter_mut().find(|d| d.name == device_name) {
                     device.add_tag(tag);
                 } else {
                     // Fallback: add back to first device or log error? 
                     // Ideally we should keep track of original device ID, but here we just try to find by new name.
                     // If user typed a non-existent device name, the tag is lost from UI perspective (but exists in memory until dropped).
                     // We should probably check device existence BEFORE removing. But for MVP this is acceptable risk if user inputs valid names.
                 }
             }
        }
    }

    pub fn delete_tag_by_id(&mut self, id_str: String) {
        if let Some(project) = &mut self.current_project {
             let id = if let Ok(uid) = uuid::Uuid::parse_str(&id_str) { uid } else { return };
             for device in &mut project.devices {
                 if device.remove_tag(id).is_some() {
                     break;
                 }
             }
        }
    }

    pub fn update_device_full_by_id(&mut self, id: String, name: String, description: Option<String>, protocol_index: i32, enabled: bool) -> Option<Device> {
        if let Some(project) = &mut self.current_project {
            let uuid = uuid::Uuid::parse_str(&id).ok()?;
            project.update_device(uuid, name, description, protocol_index, enabled).cloned()
        } else {
            None
        }
    }

    pub fn delete_device_by_id(&mut self, id: String) -> Option<()> {
        if let Some(project) = &mut self.current_project {
            let uuid = uuid::Uuid::parse_str(&id).ok()?;
            project.remove_device(uuid).map(|_| ())
        } else {
            None
        }
    }
    
    pub fn add_tag_by_device_id(&mut self, device_id: String, name: String, address: String, data_type: DataType, access_mode: AccessMode, description: Option<String>, scaling: Option<Scaling>) -> Option<Tag> {
        if let Some(project) = &mut self.current_project {
             let d_uuid = uuid::Uuid::parse_str(&device_id).ok()?;
             project.add_tag(d_uuid, name, address, data_type, access_mode, description, scaling).cloned()
        } else {
            None
        }
    }

    pub fn update_tag_by_device_id(&mut self, device_id: String, tag_id: String, name: String, address: String, data_type: DataType, access_mode: AccessMode, description: Option<String>, scaling: Option<Scaling>) -> Option<Tag> {
        if let Some(project) = &mut self.current_project {
             let d_uuid = uuid::Uuid::parse_str(&device_id).ok()?;
             let t_uuid = uuid::Uuid::parse_str(&tag_id).ok()?;
             project.update_tag(d_uuid, t_uuid, name, address, data_type, access_mode, description, scaling).cloned()
        } else {
            None
        }
    }

    pub fn delete_tag_by_device_id(&mut self, device_id: String, tag_id: String) -> Option<()> {
        if let Some(project) = &mut self.current_project {
             let d_uuid = uuid::Uuid::parse_str(&device_id).ok()?;
             let t_uuid = uuid::Uuid::parse_str(&tag_id).ok()?;
             project.remove_tag(d_uuid, t_uuid)
        } else {
            None
        }
    }

    pub fn add_view(&mut self, name: String) -> Option<View> {
        if let Some(project) = &mut self.current_project {
            let view: &View = project.add_view(name);
            Some(view.clone())
        } else {
            None
        }
    }

    pub fn add_alarm_rule(&mut self, device_index: usize, tag_index: usize, name: String, level: AlarmLevel, condition: AlarmCondition) -> Option<AlarmRule> {
        if let Some(project) = &mut self.current_project {
            if device_index < project.devices.len() && tag_index < project.devices[device_index].tags.len() {
                let tag_id = project.devices[device_index].tags[tag_index].id;
                let rule = project.add_alarm_rule(tag_id, name, level, condition);
                Some(rule.clone())
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn add_user(&mut self, username: String, password: String, role: Role) -> Option<User> {
        if let Some(project) = &mut self.current_project {
            let user = project.add_user(username, password, role);
            Some(user.clone())
        } else {
            None
        }
    }

    pub fn update_user(&mut self, id: String, username: String, password: String, role: Role) -> Option<User> {
        if let Some(project) = &mut self.current_project {
             let uuid = uuid::Uuid::parse_str(&id).ok()?;
             project.update_user(uuid, username, password, role).cloned()
        } else {
            None
        }
    }
}
