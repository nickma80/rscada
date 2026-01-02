use rscada_core::domain::project::Project;
use rscada_core::domain::alarm::{AlarmRule, AlarmLevel, AlarmCondition};
use rscada_core::domain::user::{User, Role};
use rscada_core::domain::device::{Device, Tag, ProtocolConfig, DataType, AccessMode, Scaling};
use rscada_core::domain::scene::Scene;
use anyhow::Result;
use rscada_core::repo::project_repo::ProjectRepo;
use std::sync::{Arc, Mutex};

pub struct ProjectService {
    pub current_project: Option<Project>,
    pub current_path: Option<String>,
    pub project_repo: Arc<Mutex<dyn ProjectRepo>>,
}

impl ProjectService {
    // ... (existing new, load, save methods)

    // pub async fn publish(project: &Project, output_dir: &str) -> Result<()> {
    //     fs::create_dir_all(output_dir)?;
        
    //     // 1. Write metadata.json
    //     let metadata = serde_json::json!({
    //         "name": project.name,
    //         "id": project.id,
    //         "version": "1.0.0",
    //         "published_at": chrono::Utc::now()
    //     });
    //     fs::write(format!("{}/metadata.json", output_dir), serde_json::to_string_pretty(&metadata)?)?;
        
    //     // 2. Create project.surrealdb
    //     let db_path = format!("{}/project.surrealdb", output_dir);
        
    //     // Connect to the file-based DB (SurrealKV)
    //     if std::path::Path::new(&db_path).exists() {
    //         let _ = fs::remove_dir_all(&db_path); 
    //         if fs::metadata(&db_path).is_ok() { // Check if it still exists
    //              if fs::metadata(&db_path)?.is_dir() {
    //                  fs::remove_dir_all(&db_path)?;
    //              } else {
    //                  fs::remove_file(&db_path)?;
    //              }
    //         }
    //     }

    //     let db = connect(format!("surrealkv://{}", db_path)).await?;
    //     db.use_ns("rscada").use_db("core").await?;
        
    //     // 3. Insert Data
    //     let _: Option<Project> = db.create(("project", project.id.to_string())).content(project.clone()).await?;
        
    //     for device in &project.devices {
    //         let _: Option<Device> = db.create(("device", device.id.to_string())).content(device.clone()).await?;
    //     }
        
    //     for scene in &project.scenes {
    //         let _: Option<Scene> = db.create(("scene", scene.id.to_string())).content(scene.clone()).await?;
    //     }

    //     for user in &project.users {
    //         let _: Option<User> = db.create(("user", user.id.to_string())).content(user.clone()).await?;
    //     }

    //     for rule in &project.alarm_rules {
    //         let _: Option<AlarmRule> = db.create(("alarm_rule", rule.id.to_string())).content(rule.clone()).await?;
    //     }
        
    //     Ok(())
    // }
    pub fn new(repo: Arc<Mutex<dyn ProjectRepo>>) -> Self {
        Self {
            current_project: None,
            current_path: None,
            project_repo: repo,
        }
    }

    pub fn new_project(&mut self) {
        let project = Project::new("New Project".to_string());
        self.current_project = Some(project.clone());
        self.current_path = None;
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

    pub fn update_project_info(&mut self, name: String, description: String) {
        if let Some(project) = &mut self.current_project {
            project.name = name;
            project.description = if description.is_empty() { None } else { Some(description) };
        }
    }

    pub fn add_device(&mut self, name: String) -> Option<Device> {
        if let Some(project) = &mut self.current_project {
            let device = Device {
                id: uuid::Uuid::new_v4(),
                name,
                description: None,
                protocol: ProtocolConfig::Simulation, // Default
                tags: vec![],
                enabled: true,
            };
            project.devices.push(device.clone());
            Some(device)
        } else {
            None
        }
    }

    pub fn update_device_full_by_id(&mut self, id: String, name: String, description: Option<String>, protocol_index: i32, enabled: bool) -> Option<Device> {
        if let Some(project) = &mut self.current_project {
            if let Some(device) = project.devices.iter_mut().find(|d| d.id.to_string() == id) {
                device.name = name;
                device.description = description;
                device.enabled = enabled;
                
                // Update protocol only if type changes, or initialize defaults
                // 0=Simulation, 1=ModbusTcp, 2=ModbusRtu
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
                
                return Some(device.clone());
            }
        }
        None
    }

    pub fn delete_device_by_id(&mut self, id: String) -> Option<()> {
        if let Some(project) = &mut self.current_project {
            if let Some(idx) = project.devices.iter().position(|d| d.id.to_string() == id) {
                // Collect tag IDs from the device to be deleted
                let tag_ids: Vec<uuid::Uuid> = project.devices[idx].tags.iter().map(|t| t.id).collect();
                
                // Remove the device
                project.devices.remove(idx);
                
                // Remove associated alarm rules
                if !tag_ids.is_empty() {
                    project.alarm_rules.retain(|rule| !tag_ids.contains(&rule.tag_id));
                }
                
                return Some(());
            }
        }
        None
    }
    
    pub fn add_tag_by_device_id(&mut self, device_id: String, name: String, address: String, data_type: DataType, access_mode: AccessMode, description: Option<String>, scaling: Option<Scaling>) -> Option<Tag> {
        if let Some(project) = &mut self.current_project {
             if let Some(device) = project.devices.iter_mut().find(|d| d.id.to_string() == device_id) {
                 let tag = Tag {
                     id: uuid::Uuid::new_v4(),
                     name,
                     address,
                     data_type,
                     access_mode,
                     description,
                     scaling,
                 };
                 device.tags.push(tag.clone());
                 return Some(tag);
             }
        }
        None
    }

    pub fn update_tag_by_device_id(&mut self, device_id: String, tag_id: String, name: String, address: String, data_type: DataType, access_mode: AccessMode, description: Option<String>, scaling: Option<Scaling>) -> Option<Tag> {
        if let Some(project) = &mut self.current_project {
             if let Some(device) = project.devices.iter_mut().find(|d| d.id.to_string() == device_id) {
                 if let Some(tag) = device.tags.iter_mut().find(|t| t.id.to_string() == tag_id) {
                     tag.name = name;
                     tag.address = address;
                     tag.data_type = data_type;
                     tag.access_mode = access_mode;
                     tag.description = description;
                     tag.scaling = scaling;
                     return Some(tag.clone());
                 }
             }
        }
        None
    }

    pub fn delete_tag_by_device_id(&mut self, device_id: String, tag_id: String) -> Option<()> {
        if let Some(project) = &mut self.current_project {
             if let Some(device) = project.devices.iter_mut().find(|d| d.id.to_string() == device_id) {
                 if let Some(idx) = device.tags.iter().position(|t| t.id.to_string() == tag_id) {
                     device.tags.remove(idx);
                     // Also remove alarm rules associated with this tag
                     let tid_uuid = uuid::Uuid::parse_str(&tag_id).unwrap_or_default();
                     project.alarm_rules.retain(|r| r.tag_id != tid_uuid);
                     return Some(());
                 }
             }
        }
        None
    }

    pub fn add_scene(&mut self, name: String) -> Option<Scene> {
        if let Some(project) = &mut self.current_project {
            let scene = Scene {
                id: uuid::Uuid::new_v4(),
                name,
                width: 800,
                height: 600,
                content: "[]".to_string(), // Empty array of ViewComponent
            };
            project.scenes.push(scene.clone());
            Some(scene)
        } else {
            None
        }
    }

    pub fn add_alarm_rule(&mut self, device_index: usize, tag_index: usize, name: String, level: AlarmLevel, condition: AlarmCondition) -> Option<AlarmRule> {
        if let Some(project) = &mut self.current_project {
            if device_index < project.devices.len() && tag_index < project.devices[device_index].tags.len() {
                let tag_id = project.devices[device_index].tags[tag_index].id;
                let rule = AlarmRule {
                    id: uuid::Uuid::new_v4(),
                    name,
                    tag_id,
                    level,
                    condition,
                    message: String::new(),
                    enabled: true,
                    delay_seconds: 0,
                    auto_ack: false,
                };
                project.alarm_rules.push(rule.clone());
                Some(rule)
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn add_user(&mut self, username: String, password: String, role: Role) -> Option<User> {
        if let Some(project) = &mut self.current_project {
            let user = User {
                id: uuid::Uuid::new_v4(),
                username,
                password_hash: password, // TODO: Hash password
                role,
                enabled: true,
            };
            project.users.push(user.clone());
            Some(user)
        } else {
            None
        }
    }

    pub fn update_user(&mut self, id: String, username: String, password: String, role: Role) -> Option<User> {
        if let Some(project) = &mut self.current_project {
             if let Some(user) = project.users.iter_mut().find(|u| u.id.to_string() == id) {
                 user.username = username;
                 if !password.is_empty() {
                     user.password_hash = password; // TODO: Hash
                 }
                 user.role = role;
                 return Some(user.clone());
             }
        }
        None
    }
}
