use crate::domain::project::Project;
use crate::error::CoreError;
use std::fs;
use crate::repo::project_repo::ProjectRepo;

pub struct ProjectRepoFS {

}

impl ProjectRepo for ProjectRepoFS {
    fn load(&self, file_path: &str) -> Result<Project, CoreError> {
        let project = fs::read_to_string(file_path)?;
        let project: Project = serde_json::from_str(&project)?;
        Ok(project)
    }

    fn save(&self, project: &Project, file_path: &str) -> Result<(), CoreError> {
        let project = serde_json::to_string(project)?;
        fs::write(file_path, project)?;
        Ok(())
    }
}
 
#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;
    use crate::domain::{
        project::{Project, AuthPolicy},
        device::{Device, DeviceStatus, ProtocolConfig, Tag, DataType, AccessMode, Scaling},
        view::View,
        user::{User, Role},
        alarm::{AlarmRule, AlarmLevel, AlarmCondition},
    };
    
    #[test]
    fn save_and_load_project_fs() {
        let repo = ProjectRepoFS {};
        let tmp = std::env::temp_dir().join(format!("rscada-core-project-{}.json", Uuid::new_v4()));
        let path = tmp.to_string_lossy().to_string();

        let tag_id = Uuid::new_v4();
        let device = Device {
            id: Uuid::new_v4(),
            name: "Device A".to_string(),
            description: Some("Test device".to_string()),
            protocol: ProtocolConfig::Simulation,
            status: DeviceStatus::Online,
            tags: vec![Tag {
                id: tag_id,
                name: "Tag1".to_string(),
                address: "HR40001".to_string(),
                data_type: DataType::Float64,
                access_mode: AccessMode::ReadOnly,
                description: Some("Temperature".to_string()),
                scaling: Some(Scaling {
                    raw_min: 0.0,
                    raw_max: 100.0,
                    eng_min: 0.0,
                    eng_max: 100.0,
                }),
            }],
            enabled: true,
        };

        let view = View {
            id: Uuid::new_v4(),
            name: "Main".to_string(),
            width: 800,
            height: 600,
            content: "[]".to_string(),
        };

        let user = User {
            id: Uuid::new_v4(),
            username: "admin".to_string(),
            password_hash: "admin".to_string(),
            role: Role::Admin,
            enabled: true,
        };

        let alarm_rule = AlarmRule {
            id: Uuid::new_v4(),
            name: "HighTemp".to_string(),
            tag_id,
            level: AlarmLevel::Warning,
            condition: AlarmCondition::High(80.0),
            message: "High temperature".to_string(),
            enabled: true,
            delay_seconds: 0,
            auto_ack: false,
        };

        let project = Project {
            id: Uuid::new_v4(),
            name: Some("Test Project".to_string()),
            description: Some("Integration test project".to_string()),
            version: "1.0.0".to_string(),
            devices: vec![device],
            views: vec![view],
            users: vec![user],
            alarm_rules: vec![alarm_rule],
            auth_policy: AuthPolicy {
                require_login: true,
                auto_login_user: None,
                session_timeout: 60,
            },
            storage_config: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        repo.save(&project, &path).unwrap();
        let loaded = repo.load(&path).unwrap();
        assert_eq!(loaded, project);
        let _ = std::fs::remove_file(&path);
    }
}
