use rscada_core::domain::project::Project;
use rscada_core::domain::alarm::{AlarmRule, AlarmLevel, AlarmCondition};
use rscada_core::domain::user::{User, Role};
use rscada_core::domain::device::{Device, Tag, DataType, AccessMode, Scaling};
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
            let device = project.add_device(name);
            Some(device.clone())
        } else {
            None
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

    pub fn add_scene(&mut self, name: String) -> Option<Scene> {
        if let Some(project) = &mut self.current_project {
            let scene = project.add_scene(name);
            Some(scene.clone())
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
