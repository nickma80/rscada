use std::sync::{Arc, Mutex};
use anyhow::Result;

use crate::project_manager::ProjectManager;
use rscada_core::domain::project::Project;
use rscada_core::domain::alarm::{AlarmRule, AlarmLevel, AlarmCondition};
use rscada_core::domain::user::{User, Role};
use rscada_core::domain::device::{Device, Tag, ProtocolConfig};
use rscada_core::domain::scene::Scene;

#[derive(Clone)]
pub struct EditorApp {
    pm: Arc<Mutex<ProjectManager>>,
}

impl EditorApp {
    pub fn new(pm: Arc<Mutex<ProjectManager>>) -> Self {
        Self { pm }
    }

    pub fn new_project(&self) -> Project {
        let mut pm = self.pm.lock().unwrap();
        pm.new_project()
    }

    pub fn open_project(&self, path: &str) -> Result<Project> {
        let mut pm = self.pm.lock().unwrap();
        pm.load_project(path)
    }

    pub fn save_project(&self, path: &str) -> Result<()> {
        let mut pm = self.pm.lock().unwrap();
        pm.save_project(path)
    }

    pub fn current_project(&self) -> Option<Project> {
        let pm = self.pm.lock().unwrap();
        pm.current_project.clone()
    }

    pub fn add_device(&self, name: String) -> Option<Device> {
        let mut pm = self.pm.lock().unwrap();
        pm.add_device(name)
    }

    pub fn update_device(&self, index: usize, name: String) -> Option<Device> {
        let mut pm = self.pm.lock().unwrap();
        pm.update_device(index, name)
    }

    pub fn update_device_protocol(&self, index: usize, proto: ProtocolConfig) -> Option<Device> {
        let mut pm = self.pm.lock().unwrap();
        pm.update_device_protocol(index, proto)
    }

    pub fn add_tag(&self, device_index: usize, name: String, address: String) -> Option<Tag> {
        let mut pm = self.pm.lock().unwrap();
        pm.add_tag(device_index, name, address)
    }

    pub fn add_scene(&self, name: String) -> Option<Scene> {
        let mut pm = self.pm.lock().unwrap();
        pm.add_scene(name)
    }

    pub fn add_alarm_rule(&self, device_index: usize, tag_index: usize, name: String, level: AlarmLevel, condition: AlarmCondition) -> Option<AlarmRule> {
        let mut pm = self.pm.lock().unwrap();
        pm.add_alarm_rule(device_index, tag_index, name, level, condition)
    }

    pub fn add_user(&self, username: String, password: String, role: Role) -> Option<User> {
        let mut pm = self.pm.lock().unwrap();
        pm.add_user(username, password, role)
    }
}
