use rscada_core::domain::project::Project;
use rscada_core::domain::alarm::{AlarmRule, AlarmLevel, AlarmCondition};
use rscada_core::domain::user::{User, Role};
use rscada_core::domain::device::{Device, Tag, ProtocolConfig, DataType, AccessMode};
use rscada_core::domain::scene::Scene;
use std::fs;
use anyhow::Result;

pub struct ProjectManager {
    pub current_project: Option<Project>,
    pub current_path: Option<String>,
}

impl ProjectManager {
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
    pub fn new() -> Self {
        Self {
            current_project: None,
            current_path: None,
        }
    }

    pub fn new_project(&mut self) -> Project {
        let project = Project::new("New Project".to_string());
        self.current_project = Some(project.clone());
        self.current_path = None;
        project
    }

    pub fn load_project(&mut self, path: &str) -> Result<Project> {
        let content = fs::read_to_string(path)?;
        let project: Project = serde_json::from_str(&content)?;
        self.current_project = Some(project.clone());
        self.current_path = Some(path.to_string());
        Ok(project)
    }

    pub fn save_project(&mut self, path: &str) -> Result<()> {
        if let Some(project) = &self.current_project {
            let content = serde_json::to_string_pretty(project)?;
            fs::write(path, content)?;
            self.current_path = Some(path.to_string());
        }
        Ok(())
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

    pub fn update_device(&mut self, index: usize, name: String) -> Option<Device> {
        if let Some(project) = &mut self.current_project {
            if index < project.devices.len() {
                project.devices[index].name = name;
                return Some(project.devices[index].clone());
            }
        }
        None
    }

    pub fn update_device_protocol(&mut self, index: usize, proto: ProtocolConfig) -> Option<Device> {
        if let Some(project) = &mut self.current_project {
            if index < project.devices.len() {
                project.devices[index].protocol = proto;
                return Some(project.devices[index].clone());
            }
        }
        None
    }
    pub fn add_tag(&mut self, device_index: usize, name: String, address: String) -> Option<Tag> {
        if let Some(project) = &mut self.current_project {
             if device_index < project.devices.len() {
                 let tag = Tag {
                     id: uuid::Uuid::new_v4(),
                     name,
                     address,
                     data_type: DataType::Int16, // Default
                     access_mode: AccessMode::ReadWrite, // Default
                     description: None,
                     scaling: None,
                 };
                 project.devices[device_index].tags.push(tag.clone());
                 return Some(tag);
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
}
