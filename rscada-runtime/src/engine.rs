use rscada_core::domain::project::Project;
use rscada_core::domain::device::{ProtocolConfig, Tag};
use rscada_core::domain::acquisition::{Driver, TagValue};
use rscada_drivers::modbus::ModbusTcpDriver;
use std::collections::HashMap;
use uuid::Uuid;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::Duration;
use tracing::{info, error};
// use crate::infra::database::DatabaseClient;

pub struct RuntimeEngine {
    project: Option<Project>,
    drivers: HashMap<Uuid, Arc<Mutex<Box<dyn Driver>>>>,
}

impl RuntimeEngine {
    pub fn new() -> Self {
        Self {
            project: None,
            drivers: HashMap::new(),
        }
    }

    pub fn load_project(&mut self, project: Project) {
        self.project = Some(project);
    }

    pub async fn init_drivers(&mut self) {
        if let Some(project) = &self.project {
            for device in &project.devices {
                if !device.enabled { continue; }
                
                let driver: Option<Box<dyn Driver>> = match &device.protocol {
                    ProtocolConfig::ModbusTcp { ip, port, slave_id } => {
                        Some(Box::new(ModbusTcpDriver::new(ip.clone(), *port, *slave_id)))
                    },
                    ProtocolConfig::Simulation => {
                        // TODO: Implement Simulation Driver
                        None
                    },
                    _ => None
                };

                if let Some(d) = driver {
                    self.drivers.insert(device.id, Arc::new(Mutex::new(d)));
                }
            }
        }
    }

    pub async fn start<F>(&self, on_data: F) 
    where F: Fn(Uuid, Vec<(Tag, TagValue)>) + Send + Sync + 'static + Clone
    {
        info!("Runtime Engine Starting...");
        
        // Connect all drivers
        for (id, driver) in &self.drivers {
            let mut d = driver.lock().await;
            if let Err(e) = d.connect().await {
                error!("Failed to connect driver for device {}: {}", id, e);
            }
        }

        // Start acquisition loop
        // For MVP, we spawn a task for each device
        if let Some(project) = &self.project {
             for device in &project.devices {
                 if let Some(driver) = self.drivers.get(&device.id) {
                     let driver_clone = driver.clone();
                     let device_clone = device.clone();
                     let on_data_clone = on_data.clone();
                     
                     tokio::spawn(async move {
                         let mut interval = tokio::time::interval(Duration::from_secs(1));
                         loop {
                             interval.tick().await;
                             let mut d = driver_clone.lock().await;
                             match d.read_tags(&device_clone.tags).await {
                                 Ok(values) => {
                                     // let db = DatabaseClient::get();
                                    let mut ui_data = Vec::new();
                                    
                                    for (i, tv) in values.iter().enumerate() {
                                        if i < device_clone.tags.len() {
                                            let tag = &device_clone.tags[i];
                                            
                                            ui_data.push((tag.clone(), tv.clone()));
                                            
                                            // Save to DB (Fire and forget for MVP)
                                            /*
                                            let _: Option<serde_json::Value> = db.create("history").content(serde_json::json!({
                                               "tag_id": format!("tag:{}", tag.id),
                                               "val": tv.value,
                                               "ts": tv.timestamp,
                                               "quality": tv.quality
                                           })).await.unwrap_or(None);
                                           */
                                        }
                                    }
                                     
                                     // Notify UI
                                     on_data_clone(device_clone.id, ui_data);
                                     
                                     info!("Device {} read {} tags", device_clone.name, values.len());
                                 },
                                 Err(e) => {
                                     error!("Device {} read failed: {}", device_clone.name, e);
                                 }
                             }
                         }
                     });
                 }
             }
        }
    }
}
