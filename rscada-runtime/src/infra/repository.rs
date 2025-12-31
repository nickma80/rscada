use crate::infra::database::DatabaseClient;
use anyhow::Result;
use rscada_core::domain::project::Project;
use rscada_core::domain::device::Device;
use surrealdb::Surreal;
use surrealdb::engine::any::Any;
use std::sync::Arc;

pub struct DeviceRepository {
    db: Arc<Surreal<Any>>,
}

impl DeviceRepository {
    pub fn new() -> Self {
        Self {
            db: DatabaseClient::get(),
        }
    }

    pub async fn create_project(&self, project: &Project) -> Result<Project> {
        let created: Option<Project> = self.db
            .create(("project", project.id.to_string()))
            .content(project.clone()) // Clone to own data
            .await?;
        Ok(created.unwrap())
    }

    pub async fn get_project(&self, id: &str) -> Result<Option<Project>> {
        let project: Option<Project> = self.db.select(("project", id)).await?;
        Ok(project)
    }

    pub async fn save_device(&self, device: &Device) -> Result<Device> {
         let created: Option<Device> = self.db
            .create(("device", device.id.to_string()))
            .content(device.clone()) // Clone to own data
            .await?;
        Ok(created.unwrap())
    }
    
    pub async fn get_all_devices(&self) -> Result<Vec<Device>> {
        let devices: Vec<Device> = self.db.select("device").await?;
        Ok(devices)
    }
}
