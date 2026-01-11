use std::rc::Rc;
use slint::{SharedString, Weak, ModelRc, VecModel};
use crate::{MainWindow, ProjectData, DeviceData, AlarmData, UserData, ViewData, TagData, RecipeData};
use crate::presentation::view_model::AppState;
use rscada_core::domain::device::ProtocolConfig;
use rscada_core::domain::project::Project;

pub fn update_ui_with_project(ui: &MainWindow, project: &Project, path: &str) {
    // 0. Project Info
    ui.set_project(ProjectData {
        id: SharedString::from(project.id.to_string()),
        name: SharedString::from(project.name.clone().unwrap_or_default()),
        path: SharedString::from(path),
        description: SharedString::from(project.description.clone().unwrap_or_default()),
        created_at: SharedString::from(project.created_at.format("%Y-%m-%d %H:%M:%S").to_string()),
        updated_at: SharedString::from(project.updated_at.format("%Y-%m-%d %H:%M:%S").to_string()),
    });

    // 1. Devices
    let mut device_data: Vec<DeviceData> = Vec::new();
    let mut tag_data: Vec<TagData> = Vec::new();
    let mut device_names: Vec<SharedString> = Vec::new();

    for device in &project.devices {
        let (proto_str, ip, port) = match &device.protocol {
            ProtocolConfig::Simulation => ("Simulation", String::new(), String::new()),
            ProtocolConfig::ModbusTcp { ip, port, .. } => ("ModbusTCP", ip.clone(), port.to_string()),
            ProtocolConfig::ModbusRtu { port, .. } => ("ModbusRTU", String::new(), port.clone()),
        };
        device_data.push(DeviceData {
            id: SharedString::from(device.id.to_string()),
            name: SharedString::from(device.name.clone()),
            protocol: SharedString::from(proto_str),
            ip_address: SharedString::from(ip),
            port: SharedString::from(port),
            enabled: device.enabled,
            status: SharedString::from(match device.status {
                rscada_core::domain::device::DeviceStatus::Online => "online",
                rscada_core::domain::device::DeviceStatus::Offline => "offline",
                rscada_core::domain::device::DeviceStatus::Error => "error",
            }),
        });
        
        device_names.push(SharedString::from(device.name.clone()));

        // Collect Tags
        for tag in &device.tags {
             let type_str = match tag.data_type {
                 rscada_core::domain::device::DataType::Boolean => "Boolean",
                 rscada_core::domain::device::DataType::Int16 => "Integer",
                 rscada_core::domain::device::DataType::Float32 => "Float",
                 rscada_core::domain::device::DataType::String => "String",
                 _ => "Integer", // Fallback or handle other types
             };
             let access_str = match tag.access_mode {
                 rscada_core::domain::device::AccessMode::ReadOnly => "Read",
                 rscada_core::domain::device::AccessMode::ReadWrite => "Read/Write",
                 _ => "Read/Write",
             };

             tag_data.push(TagData {
                id: SharedString::from(tag.id.to_string()),
                name: SharedString::from(tag.name.clone()),
                device_name: SharedString::from(device.name.clone()),
                address: SharedString::from(tag.address.clone()),
                data_type: SharedString::from(type_str),
                access: SharedString::from(access_str),
                value: SharedString::from("0"), // Default value
            });
        }
    }
    ui.set_devices(ModelRc::new(VecModel::from(device_data)));
    ui.set_tags(ModelRc::new(VecModel::from(tag_data)));
    ui.set_device_names(ModelRc::new(VecModel::from(device_names)));

    // 2. Alarms
    let mut alarm_data: Vec<AlarmData> = Vec::new();
    for rule in &project.alarm_rules {
        // Find tag name
        let mut tag_name = String::from("Unknown");
        for device in &project.devices {
            if let Some(tag) = device.tags.iter().find(|t| t.id == rule.tag_id) {
                tag_name = tag.name.clone();
                break;
            }
        }

        let threshold = match rule.condition {
            rscada_core::domain::alarm::AlarmCondition::HighHigh(v) => v.to_string(),
            rscada_core::domain::alarm::AlarmCondition::High(v) => v.to_string(),
            rscada_core::domain::alarm::AlarmCondition::Low(v) => v.to_string(),
            rscada_core::domain::alarm::AlarmCondition::LowLow(v) => v.to_string(),
            rscada_core::domain::alarm::AlarmCondition::Equal(v) => v.to_string(),
            rscada_core::domain::alarm::AlarmCondition::NotEqual(v) => v.to_string(),
            rscada_core::domain::alarm::AlarmCondition::True => "True".to_string(),
            rscada_core::domain::alarm::AlarmCondition::False => "False".to_string(),
            rscada_core::domain::alarm::AlarmCondition::Change => "Change".to_string(),
        };

        let condition = match rule.condition {
            rscada_core::domain::alarm::AlarmCondition::HighHigh(_) => "HighHigh",
            rscada_core::domain::alarm::AlarmCondition::High(_) => "High",
            rscada_core::domain::alarm::AlarmCondition::Low(_) => "Low",
            rscada_core::domain::alarm::AlarmCondition::LowLow(_) => "LowLow",
            rscada_core::domain::alarm::AlarmCondition::Equal(_) => "Equal",
            rscada_core::domain::alarm::AlarmCondition::NotEqual(_) => "NotEqual",
            rscada_core::domain::alarm::AlarmCondition::True => "True",
            rscada_core::domain::alarm::AlarmCondition::False => "False",
            rscada_core::domain::alarm::AlarmCondition::Change => "Change",
        };

        alarm_data.push(AlarmData {
            id: SharedString::from(rule.id.to_string()),
            tag_name: SharedString::from(tag_name),
            condition: SharedString::from(condition),
            threshold: SharedString::from(threshold),
            priority: SharedString::from(format!("{:?}", rule.level)),
            message: SharedString::from(rule.message.clone()),
            enabled: rule.enabled,
        });
    }
    ui.set_alarms(ModelRc::new(VecModel::from(alarm_data)));

    // 3. Users
    let mut user_data: Vec<UserData> = Vec::new();
    for user in &project.users {
        user_data.push(UserData {
            id: SharedString::from(user.id.to_string()),
            name: SharedString::from(user.username.clone()),
            email: SharedString::from(""), // No email in domain
            role: SharedString::from(format!("{:?}", user.role)),
            status: SharedString::from(if user.enabled { "Active" } else { "Inactive" }),
            last_login: SharedString::from(""),
        });
    }
    ui.set_users(ModelRc::new(VecModel::from(user_data)));

    // 4. Recipes
    let mut recipe_data: Vec<RecipeData> = Vec::new();
    for recipe in &project.recipes {
        recipe_data.push(RecipeData {
            id: SharedString::from(recipe.id.to_string()),
            name: SharedString::from(recipe.name.clone()),
            description: SharedString::from(recipe.description.clone().unwrap_or_default()),
            param_count: recipe.param_count as i32,
            created_at: SharedString::from(recipe.created_at.format("%Y-%m-%d %H:%M:%S").to_string()),
        });
    }
    ui.set_recipes(ModelRc::new(VecModel::from(recipe_data)));

    // 5. Views
    let mut view_data: Vec<ViewData> = Vec::new();
    for view in &project.views {
        view_data.push(ViewData {
            id: SharedString::from(view.id.to_string()),
            name: SharedString::from(view.name.clone()),
            description: SharedString::from(""),
            view_type: SharedString::from("HMI"),
            created_at: SharedString::from(""),
            updated_at: SharedString::from(""),
            is_active: true,
        });
    }
    ui.set_views(ModelRc::new(VecModel::from(view_data)));
}

pub fn init(state: Rc<AppState>, ui: Weak<MainWindow>) {
    let _state_weak = Rc::downgrade(&state);
    let ui_weak = ui.clone();
    
    if let Some(ui) = ui.upgrade() {
        // Create Project
        let state_for_create = state.clone();
        let ui_for_create = ui_weak.clone();
        ui.on_create_project(move |name, desc, path, with_sample_data| {
            let name = name.as_str().to_string();
            let desc_str = desc.as_str().to_string();
            let path_str = path.as_str().to_string();
            let description = if desc_str.is_empty() { None } else { Some(desc_str) };

            let mut service = state_for_create.project_service.lock().unwrap();
            
            if with_sample_data {
                service.new_project_with_sample_data(name, path_str.clone(), description);
            } else {
                service.new_project(name, path_str.clone(), description);
            }

            // Construct file path: if path is directory, append project.json
            let file_path = std::path::PathBuf::from(&path_str);
            let file_path = if file_path.is_dir() {
                file_path.join("project.json")
            } else {
                file_path
            };
            let save_path_string = file_path.to_str().unwrap_or_default().to_string();

            if let Some(save_path) = file_path.to_str() {
                if let Err(e) = service.save_project(save_path) {
                    eprintln!("Failed to save project: {}", e);
                }
            }

            if let Some(ui) = ui_for_create.upgrade() {
                ui.set_current_page("devices".into());
                
                // Update UI with the newly created sample data
                if let Some(project) = &service.current_project {
                    update_ui_with_project(&ui, project, &save_path_string);
                } else {
                    // Fallback if no project (should not happen)
                    ui.set_devices(ModelRc::new(VecModel::from(vec![])));
                }
            }
        });

        // Browse Project Path
        let ui_for_browse = ui_weak.clone();
        ui.on_browse_project_path(move || {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                if let Some(path_str) = folder.to_str() {
                    if let Some(ui) = ui_for_browse.upgrade() {
                        ui.set_new_project_path(path_str.into());
                    }
                }
            }
        });

        // Open Project
        let state_for_open = state.clone();
        let ui_for_open = ui_weak.clone();
        ui.on_open_project(move || {
            if let Some(file) = rfd::FileDialog::new()
                .add_filter("Project", &["json"])
                .pick_file() 
            {
                if let Some(path_str) = file.to_str() {
                    let mut service = state_for_open.project_service.lock().unwrap();
                    if let Err(e) = service.load_project(path_str) {
                        eprintln!("Failed to load project: {}", e);
                        return;
                    }
                    
                    if let Some(project) = &service.current_project {
                        if let Some(ui) = ui_for_open.upgrade() {
                            // Update UI with project data
                            update_ui_with_project(&ui, project, path_str);
                            ui.set_current_page("devices".into());
                        }
                    }
                }
            }
        });

        // Save Project
        let state_for_save = state.clone();
        ui.on_save_project(move || {
            let mut service = state_for_save.project_service.lock().unwrap();
            let current_path = service.current_path.clone();
            
            if let Some(path) = current_path {
                if let Err(e) = service.save_project(&path) {
                    eprintln!("Failed to save project: {}", e);
                }
            } else {
                // Save As
                if let Some(file) = rfd::FileDialog::new()
                    .set_title("Save Project")
                    .add_filter("Project", &["json"])
                    .save_file() 
                {
                    if let Some(path_str) = file.to_str() {
                        if let Err(e) = service.save_project(path_str) {
                            eprintln!("Failed to save project: {}", e);
                        }
                    }
                }
            }
        });

        // Publish Project
        let state_for_publish = state.clone();
        ui.on_publish_project(move || {
            let mut service = state_for_publish.project_service.lock().unwrap();
            
            // 1. Auto-save if possible
            if let Some(path) = service.current_path.clone() {
                 if let Err(e) = service.save_project(&path) {
                     eprintln!("Auto-save failed: {}", e);
                 }
            }

            // 2. Publish (Export)
            if let Some(file) = rfd::FileDialog::new()
                .set_title("Publish Project")
                .add_filter("Project", &["json"])
                .save_file() 
            {
                if let Some(path_str) = file.to_str() {
                    if let Err(e) = service.export_project(path_str) {
                        eprintln!("Failed to publish project: {}", e);
                    }
                }
            }
        });
    }
}
