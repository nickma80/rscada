use rscada_core::domain::project::Project;
use rscada_core::domain::device::{ProtocolConfig, Tag};
use rscada_core::domain::acquisition::{Driver, TagValue};
use rscada_core::domain::alarm::{AlarmRule, AlarmRecord, AlarmStatus};
use rscada_drivers::modbus::ModbusTcpDriver;
use rscada_drivers::simulation::SimulationDriver;
use std::collections::HashMap;
use uuid::Uuid;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::Duration;
use tracing::{info, error};

use crate::infra::database::DatabaseClient;

pub enum RuntimeCommand {
    WriteTag(Uuid, String),
}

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
                        Some(Box::new(SimulationDriver::new()))
                    },
                    _ => None
                };

                if let Some(d) = driver {
                    self.drivers.insert(device.id, Arc::new(Mutex::new(d)));
                }
            }
        }
    }

    pub async fn start<F>(&self, on_data: F, mut command_rx: tokio::sync::mpsc::Receiver<RuntimeCommand>) 
    where F: Fn(Uuid, Vec<(Tag, TagValue)>) + Send + Sync + 'static + Clone
    {
        info!("Runtime Engine Starting...");
        
        // Tag -> Device Map
        let mut tag_device_map = HashMap::new();
        if let Some(project) = &self.project {
            for device in &project.devices {
                for tag in &device.tags {
                    tag_device_map.insert(tag.id, device.id);
                }
            }
        }
        let tag_device_map = Arc::new(tag_device_map);

        // Prepare Alarm Rules Index
        let mut rules_map: HashMap<Uuid, Vec<AlarmRule>> = HashMap::new();
        if let Some(project) = &self.project {
            for rule in &project.alarm_rules {
                rules_map.entry(rule.tag_id).or_default().push(rule.clone());
            }
        }
        let alarm_rules = Arc::new(rules_map);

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
                     let alarm_rules_clone = alarm_rules.clone();
                     
                     tokio::spawn(async move {
                         let mut interval = tokio::time::interval(Duration::from_secs(1));
                         let db = DatabaseClient::get();
                         // RuleID -> RecordID
                         let mut active_alarms: HashMap<Uuid, Uuid> = HashMap::new();

                         loop {
                             interval.tick().await;
                             let mut d = driver_clone.lock().await;
                             match d.read_tags(&device_clone.tags).await {
                                 Ok(values) => {
                                    let mut ui_data = Vec::new();
                                    
                                    for (i, tv) in values.iter().enumerate() {
                                        if i < device_clone.tags.len() {
                                            let tag = &device_clone.tags[i];
                                            
                                            ui_data.push((tag.clone(), tv.clone()));
                                            
                                            // Check Alarms
                                            if let Some(rules) = alarm_rules_clone.get(&tag.id) {
                                                if let Some(val) = tv.value.as_f64() {
                                                    for rule in rules {
                                                        let is_triggered = rule.enabled && rule.condition.check(val);

                                                        if is_triggered {
                                                            if !active_alarms.contains_key(&rule.id) {
                                                                info!("ALARM TRIGGERED: {} (Tag: {}, Value: {})", rule.name, tag.name, val);
                                                                
                                                                let record_id = Uuid::new_v4();
                                                                let record = AlarmRecord {
                                                                    id: record_id,
                                                                    rule_id: rule.id,
                                                                    tag_id: tag.id,
                                                                    level: rule.level,
                                                                    message: rule.message.clone(),
                                                                    value: val,
                                                                    start_time: chrono::Utc::now(),
                                                                    end_time: None,
                                                                    ack_time: None,
                                                                    ack_user: None,
                                                                    status: AlarmStatus::Active,
                                                                };
                                                                
                                                                active_alarms.insert(rule.id, record_id);
                                                                
                                                                // Fire and forget save
                                                                let db_clone = db.clone();
                                                                tokio::spawn(async move {
                                                                    let _: Result<Option<AlarmRecord>, _> = db_clone.create(("alarm_record", record_id)).content(record).await;
                                                                });
                                                            }
                                                        } else {
                                                            if let Some(record_id) = active_alarms.remove(&rule.id) {
                                                                info!("ALARM CLEARED: {} (Tag: {})", rule.name, tag.name);
                                                                let db_clone = db.clone();
                                                                tokio::spawn(async move {
                                                                    // We use merge to only update end_time and status
                                                                    // Note: If it was Acked, it becomes Acked (and Cleared)? 
                                                                    // For MVP simplicity, we set it to Cleared. 
                                                                    // In a real system, we might check current status first.
                                                                    let _: Result<Option<AlarmRecord>, _> = db_clone.update(("alarm_record", record_id))
                                                                        .merge(serde_json::json!({
                                                                            "end_time": chrono::Utc::now(),
                                                                            "status": "cleared"
                                                                        })).await;
                                                                });
                                                            }
                                                        }
                                                    }
                                                }
                                            }

                                            // Save to DB (Fire and forget for MVP)
                                            let db_clone = db.clone();
                                            let tag_id = tag.id.clone();
                                            let tv_clone = tv.clone();
                                            tokio::spawn(async move {
                                                let _: Result<Option<serde_json::Value>, _> = db_clone.create("history").content(serde_json::json!({
                                                   "tag_id": tag_id,
                                                   "val": tv_clone.value,
                                                   "ts": tv_clone.timestamp,
                                                   "quality": tv_clone.quality
                                               })).await;
                                            });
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

        // Command Loop
        let drivers_map = self.drivers.clone();
        let project_clone = self.project.clone();
        
        tokio::spawn(async move {
            while let Some(cmd) = command_rx.recv().await {
                match cmd {
                    RuntimeCommand::WriteTag(tag_id, val_str) => {
                        if let Some(device_id) = tag_device_map.get(&tag_id) {
                            if let Some(driver) = drivers_map.get(device_id) {
                                let mut found_tag = None;
                                if let Some(p) = &project_clone {
                                    if let Some(d) = p.devices.iter().find(|d| d.id == *device_id) {
                                        if let Some(tag) = d.tags.iter().find(|t| t.id == tag_id) {
                                            found_tag = Some(tag.clone());
                                        }
                                    }
                                }

                                if let Some(tag) = found_tag {
                                     let val = match tag.data_type {
                                         rscada_core::domain::device::DataType::Boolean => {
                                             let b = val_str.parse::<bool>().unwrap_or(false);
                                             rscada_core::domain::acquisition::Value::Bool(b)
                                         },
                                         rscada_core::domain::device::DataType::Float32 | rscada_core::domain::device::DataType::Float64 => {
                                             let f = val_str.parse::<f64>().unwrap_or(0.0);
                                             rscada_core::domain::acquisition::Value::Float64(f)
                                         },
                                         rscada_core::domain::device::DataType::Int16 | rscada_core::domain::device::DataType::Int32 => {
                                             let i = val_str.parse::<i64>().unwrap_or(0);
                                             rscada_core::domain::acquisition::Value::Int64(i)
                                         },
                                          rscada_core::domain::device::DataType::UInt16 | rscada_core::domain::device::DataType::UInt32 => {
                                             let u = val_str.parse::<u64>().unwrap_or(0);
                                             rscada_core::domain::acquisition::Value::UInt64(u)
                                         },
                                         _ => rscada_core::domain::acquisition::Value::String(val_str.clone())
                                     };
                                     
                                     let mut drv = driver.lock().await;
                                     if let Err(e) = drv.write_tag(&tag, val).await {
                                         error!("Write failed: {}", e);
                                     } else {
                                         info!("Write success: {} = {}", tag.name, val_str);
                                     }
                                }
                            }
                        }
                    }
                }
            }
        });
    }
}
