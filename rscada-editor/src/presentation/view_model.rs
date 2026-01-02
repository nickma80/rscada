use std::rc::Rc;
use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use slint::{SharedString, ModelRc, VecModel, StandardListViewItem, Model, Color, ComponentHandle};
use crate::{AppWindow, ComponentItem, DeviceInfo, TagInfo};
use crate::application::project_service::ProjectService;
use rscada_core::domain::project::Project;
use rscada_core::domain::user::Role;
use rscada_core::domain::device::ProtocolConfig;
use rscada_core::domain::device::{DataType, AccessMode, Scaling};
use rscada_core::domain::alarm::{AlarmLevel, AlarmCondition};
use rscada_core::domain::scene::ViewComponent;

pub struct AppState {
    pub project_service: Arc<Mutex<ProjectService>>,
    pub view_tag_ids: Rc<RefCell<Vec<String>>>,
    pub view_tag_device_names: Rc<RefCell<Vec<SharedString>>>,
    pub last_published_path: Rc<RefCell<Option<String>>>,
}

impl AppState {
    pub fn new(service: ProjectService) -> Self {
        Self {
            project_service: Arc::new(Mutex::new(service)),
            view_tag_ids: Rc::new(RefCell::new(Vec::new())),
            view_tag_device_names: Rc::new(RefCell::new(Vec::new())),
            last_published_path: Rc::new(RefCell::new(None)),
        }
    }
}

fn parse_color(s: &str) -> Color {
    match s {
        "red" => Color::from_rgb_u8(255, 0, 0),
        "green" => Color::from_rgb_u8(0, 255, 0),
        "blue" => Color::from_rgb_u8(0, 0, 255),
        "black" => Color::from_rgb_u8(0, 0, 0),
        "white" => Color::from_rgb_u8(255, 255, 255),
        "gray" => Color::from_rgb_u8(128, 128, 128),
        _ => Color::from_rgb_u8(0, 0, 0),
    }
}

fn update_device_list(ui: &AppWindow, project: &Project) {
    let mut rows: Vec<DeviceInfo> = Vec::new();
    let mut device_names: Vec<SharedString> = Vec::new();
    
    for device in &project.devices {
        let info = DeviceInfo {
            id: SharedString::from(device.id.to_string()),
            name: SharedString::from(device.name.clone()),
            description: SharedString::from(device.description.clone().unwrap_or_default()),
            protocol_index: match &device.protocol {
                ProtocolConfig::Simulation => 0,
                ProtocolConfig::ModbusTcp { .. } => 1,
                ProtocolConfig::ModbusRtu { .. } => 2,
            },
            enabled: device.enabled,
        };
        rows.push(info);
        device_names.push(SharedString::from(device.name.clone()));
    }
    let mut device_ids: Vec<SharedString> = Vec::new();
    for device in &project.devices {
        device_ids.push(SharedString::from(device.id.to_string()));
    }
    ui.set_project_devices(ModelRc::new(VecModel::from(rows)));
    ui.set_project_device_names(ModelRc::new(VecModel::from(device_names)));
    ui.set_project_device_ids(ModelRc::new(VecModel::from(device_ids)));
}

fn update_tag_list(ui: &AppWindow, project: &Project, device_id: &str) {
    let mut rows: Vec<TagInfo> = Vec::new();
    if let Some(device) = project.devices.iter().find(|d| d.id.to_string() == device_id) {
        for tag in &device.tags {
             let (dt_str, dt_idx) = match tag.data_type {
                 DataType::Boolean => ("Boolean", 0),
                 DataType::Int16 => ("Int16", 1),
                 DataType::UInt16 => ("UInt16", 2),
                 DataType::Int32 => ("Int32", 3),
                 DataType::UInt32 => ("UInt32", 4),
                 DataType::Float32 => ("Float32", 5),
                 DataType::Float64 => ("Float64", 6),
                 DataType::String => ("String", 7),
             };
             let (am_str, am_idx) = match tag.access_mode {
                 AccessMode::ReadOnly => ("ReadOnly", 0),
                 AccessMode::WriteOnly => ("WriteOnly", 1),
                 AccessMode::ReadWrite => ("ReadWrite", 2),
             };
             
             let (scaling_str, has_scaling, r_min, r_max, e_min, e_max) = if let Some(s) = &tag.scaling {
                 (
                     format!("{}-{}->{}-{}", s.raw_min, s.raw_max, s.eng_min, s.eng_max),
                     true,
                     s.raw_min.to_string(), s.raw_max.to_string(),
                     s.eng_min.to_string(), s.eng_max.to_string()
                 )
             } else {
                 ("".to_string(), false, "0".to_string(), "100".to_string(), "0".to_string(), "100".to_string())
             };

             let info = TagInfo {
                id: SharedString::from(tag.id.to_string()),
                name: SharedString::from(tag.name.clone()),
                address: SharedString::from(tag.address.clone()),
                data_type: SharedString::from(dt_str),
                data_type_index: dt_idx,
                access_mode: SharedString::from(am_str),
                access_mode_index: am_idx,
                description: SharedString::from(tag.description.clone().unwrap_or_default()),
                scaling: SharedString::from(scaling_str),
                has_scaling,
                raw_min: SharedString::from(r_min),
                raw_max: SharedString::from(r_max),
                eng_min: SharedString::from(e_min),
                eng_max: SharedString::from(e_max),
            };
            rows.push(info);
        }
    }
    ui.set_tags(ModelRc::new(VecModel::from(rows)));
}

fn update_scene_list(ui: &AppWindow, project: &Project) {
    let mut rows: Vec<ModelRc<StandardListViewItem>> = Vec::new();
    for scene in &project.scenes {
        let items = vec![
            StandardListViewItem::from(SharedString::from(scene.name.clone())),
            StandardListViewItem::from(SharedString::from(format!("{}x{}", scene.width, scene.height))),
            StandardListViewItem::from(SharedString::from(scene.id.to_string())),
        ];
        rows.push(ModelRc::new(VecModel::from(items)));
    }
    ui.set_scene_rows(ModelRc::new(VecModel::from(rows)));
}

fn update_alarm_list(ui: &AppWindow, project: &Project) {
    let mut rows: Vec<ModelRc<StandardListViewItem>> = Vec::new();
    for rule in &project.alarm_rules {
        let mut tag_name = String::new();
        'outer: for device in &project.devices {
            for tag in &device.tags {
                if tag.id == rule.tag_id {
                    tag_name = tag.name.clone();
                    break 'outer;
                }
            }
        }
        let cond_text = match &rule.condition {
            AlarmCondition::HighHigh(v) => format!("HighHigh({})", v),
            AlarmCondition::High(v) => format!("High({})", v),
            AlarmCondition::Low(v) => format!("Low({})", v),
            AlarmCondition::LowLow(v) => format!("LowLow({})", v),
            AlarmCondition::Equal(v) => format!("Equal({})", v),
            AlarmCondition::NotEqual(v) => format!("NotEqual({})", v),
            AlarmCondition::True => "True".to_string(),
            AlarmCondition::False => "False".to_string(),
            AlarmCondition::Change => "Change".to_string(),
        };
        let items = vec![
            StandardListViewItem::from(SharedString::from(rule.name.clone())),
            StandardListViewItem::from(SharedString::from(tag_name)),
            StandardListViewItem::from(SharedString::from(match rule.level { AlarmLevel::Info => "info".to_string(), AlarmLevel::Warning => "warning".to_string(), AlarmLevel::Critical => "critical".to_string() })),
            StandardListViewItem::from(SharedString::from(cond_text)),
            StandardListViewItem::from(SharedString::from(if rule.enabled { "true" } else { "false" })),
        ];
        rows.push(ModelRc::new(VecModel::from(items)));
    }
    ui.set_alarm_rows(ModelRc::new(VecModel::from(rows)));
}

fn update_user_list(ui: &AppWindow, project: &Project) {
    let mut rows: Vec<ModelRc<StandardListViewItem>> = Vec::new();
    for user in &project.users {
        let items = vec![
            StandardListViewItem::from(SharedString::from(user.username.clone())),
            StandardListViewItem::from(SharedString::from(format!("{:?}", user.role))),
            StandardListViewItem::from(SharedString::from(if user.enabled { "true" } else { "false" })),
            StandardListViewItem::from(SharedString::from(user.id.to_string())),
        ];
        rows.push(ModelRc::new(VecModel::from(items)));
    }
    ui.set_user_rows(ModelRc::new(VecModel::from(rows)));
}

fn update_total_tag_count(ui: &AppWindow, project: &Project) {
    let mut count = 0;
    for device in &project.devices {
        count += device.tags.len();
    }
    ui.set_total_tag_count(count as i32);
}

// Handler functions
fn handle_open_scene_designer(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, scene_index: i32) {
    let pm = state.project_service.lock().unwrap();
    if let Some(project) = &pm.current_project {
        if scene_index >= 0 && (scene_index as usize) < project.scenes.len() {
            let scene = &project.scenes[scene_index as usize];
            let components: Vec<ViewComponent> = serde_json::from_str(&scene.content).unwrap_or_default();
            
            let mut ui_components: Vec<ComponentItem> = Vec::new();
            for comp in components {
                ui_components.push(ComponentItem {
                    id: SharedString::from(comp.id),
                    r#type: SharedString::from(comp.type_),
                    x: comp.x as f32,
                    y: comp.y as f32,
                    width: comp.width as f32,
                    height: comp.height as f32,
                    color: parse_color(&comp.color),
                    color_str: SharedString::from(comp.color.clone()),
                    text: SharedString::from(comp.text),
                    tag_id: SharedString::from(comp.tag_id.clone().unwrap_or_default()),
                    locked: comp.locked,
                    visible: comp.visible,
                });
            }

            if let Some(ui) = ui_handle.upgrade() {
                let mut device_names: Vec<SharedString> = Vec::new();
                device_names.push(SharedString::from("All Devices"));
                for device in &project.devices {
                    device_names.push(SharedString::from(device.name.clone()));
                }
                *state.view_tag_device_names.borrow_mut() = device_names.clone();
                ui.set_scene_tag_device_model(ModelRc::new(VecModel::from(device_names)));
                ui.set_current_scene_tag_device_index(0);

                let mut names: Vec<SharedString> = Vec::new();
                let mut ids: Vec<String> = Vec::new();
                for device in &project.devices {
                    for tag in &device.tags {
                        names.push(SharedString::from(format!("{} ({})", tag.name, device.name)));
                        ids.push(tag.id.to_string());
                    }
                }
                *state.view_tag_ids.borrow_mut() = ids;
                ui.set_scene_tag_combo_model(ModelRc::new(VecModel::from(names)));
                ui.set_current_editing_scene_name(SharedString::from(scene.name.clone()));
                ui.set_current_components(ModelRc::new(VecModel::from(ui_components)));
                ui.set_current_view(10); // Switch to designer view
            }
        }
    }
}

fn handle_add_component(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, comp_type: SharedString) {
    if let Some(ui) = ui_handle.upgrade() {
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        let new_id = uuid::Uuid::new_v4().to_string();
        
        let (w, h, txt, col) = match comp_type.as_str() {
            "rect" => (100.0, 100.0, "", "blue"),
            "text" => (100.0, 30.0, "New Text", "black"),
            "circle" => (100.0, 100.0, "", "red"),
            "button" => (120.0, 40.0, "Button", "gray"),
            "gauge" => (150.0, 150.0, "Gauge", "black"),
            "pipe" => (200.0, 20.0, "", "gray"),
            "pump" => (60.0, 60.0, "", "green"),
            "valve" => (40.0, 40.0, "", "gray"),
            "image" => (100.0, 100.0, "Image", "black"),
            "fuxa_tank" => (60.0, 100.0, "", "black"),
            "fuxa_pump" => (60.0, 60.0, "", "black"),
            "fuxa_fan" => (60.0, 60.0, "", "black"),
            "fuxa_valve" => (40.0, 40.0, "", "black"),
            "fuxa_motor" => (60.0, 60.0, "", "black"),
            "fuxa_filter" => (60.0, 100.0, "", "black"),
            "fuxa_exchanger" => (80.0, 80.0, "", "black"),
            "fuxa_feeder" => (100.0, 50.0, "", "black"),
            _ => (50.0, 50.0, "", "gray"),
        };
        components.push(ComponentItem {
            id: SharedString::from(new_id),
            r#type: comp_type,
            x: 50.0,
            y: 50.0,
            width: w,
            height: h,
            color: parse_color(col),
            color_str: SharedString::from(col),
            text: SharedString::from(txt),
            tag_id: SharedString::from(""),
            locked: false,
            visible: true,
        });
        ui.set_current_components(ModelRc::new(VecModel::from(components)));
    }
}

fn handle_select_component(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, id: SharedString) {
    if let Some(ui) = ui_handle.upgrade() {
        let pm = state.project_service.lock().unwrap();
        let components = ui.get_current_components().iter().collect::<Vec<_>>();
        if let Some(item) = components.iter().find(|c| c.id == id) {
            ui.set_prop_x(item.x);
            ui.set_prop_y(item.y);
            ui.set_prop_w(item.width);
            ui.set_prop_h(item.height);
            ui.set_prop_text(item.text.clone());
            ui.set_prop_color(item.color);
            ui.set_prop_color_str(item.color_str.clone());

            let mut device_idx = 0;
            let mut tag_names: Vec<SharedString> = Vec::new();
            let mut tag_ids: Vec<String> = Vec::new();
            if let Some(project) = &pm.current_project {
                if item.tag_id.is_empty() {
                    device_idx = 0;
                    for device in &project.devices {
                        for tag in &device.tags {
                            tag_names.push(SharedString::from(format!("{} ({})", tag.name, device.name)));
                            tag_ids.push(tag.id.to_string());
                        }
                    }
                } else {
                    let mut found_device: Option<usize> = None;
                    for (di, device) in project.devices.iter().enumerate() {
                        if device.tags.iter().any(|t| t.id.to_string() == item.tag_id.as_str()) {
                            found_device = Some(di);
                            break;
                        }
                    }
                    if let Some(di) = found_device {
                        device_idx = (di as i32) + 1;
                        let device = &project.devices[di];
                        for tag in &device.tags {
                            tag_names.push(SharedString::from(tag.name.clone()));
                            tag_ids.push(tag.id.to_string());
                        }
                    } else {
                         // Tag not found in any device, fallback to All Devices
                         device_idx = 0;
                         for device in &project.devices {
                             for tag in &device.tags {
                                 tag_names.push(SharedString::from(format!("{} ({})", tag.name, device.name)));
                                 tag_ids.push(tag.id.to_string());
                             }
                         }
                    }
                }
            }
            *state.view_tag_ids.borrow_mut() = tag_ids;
            ui.set_scene_tag_combo_model(ModelRc::new(VecModel::from(tag_names)));
            ui.set_current_scene_tag_device_index(device_idx);
            let ids = state.view_tag_ids.borrow();
            let idx = if item.tag_id.is_empty() {
                -1
            } else {
                ids.iter().position(|x| x == item.tag_id.as_str()).map(|p| p as i32).unwrap_or(-1)
            };
            ui.set_current_scene_tag_index(idx);
        }
    }
}

fn handle_update_component(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, id: SharedString, x: f32, y: f32, w: f32, h: f32, color_str: SharedString, text: SharedString) {
    if let Some(ui) = ui_handle.upgrade() {
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        if let Some(item) = components.iter_mut().find(|c| c.id == id) {
            item.x = x;
            item.y = y;
            item.width = w;
            item.height = h;
            item.color = parse_color(&color_str);
            item.color_str = color_str;
            item.text = text;
        }
        ui.set_current_components(ModelRc::new(VecModel::from(components)));
    }
}

fn handle_select_tag_for_component(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, index: i32) {
    if let Some(ui) = ui_handle.upgrade() {
        let selected_id = ui.get_selected_component_id();
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        if index >= 0 {
            let ids = state.view_tag_ids.borrow();
            if (index as usize) < ids.len() {
                let tag_id = &ids[index as usize];
                if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
                    item.tag_id = SharedString::from(tag_id.clone());
                }
                ui.set_current_components(ModelRc::new(VecModel::from(components)));
            }
        } else {
            if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
                item.tag_id = SharedString::from("");
            }
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_select_tag_device_for_component(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, index: i32) {
    if let Some(ui) = ui_handle.upgrade() {
        let pm = state.project_service.lock().unwrap();
        let mut names: Vec<SharedString> = Vec::new();
        let mut ids: Vec<String> = Vec::new();
        if let Some(project) = &pm.current_project {
            if index <= 0 {
                for device in &project.devices {
                    for tag in &device.tags {
                        names.push(SharedString::from(format!("{} ({})", tag.name, device.name)));
                        ids.push(tag.id.to_string());
                    }
                }
            } else {
                let di = (index - 1) as usize;
                if di < project.devices.len() {
                    let device = &project.devices[di];
                    for tag in &device.tags {
                        names.push(SharedString::from(tag.name.clone()));
                        ids.push(tag.id.to_string());
                    }
                }
            }
        }
        *state.view_tag_ids.borrow_mut() = ids.clone();
        ui.set_scene_tag_combo_model(ModelRc::new(VecModel::from(names)));

        let selected_id = ui.get_selected_component_id();
        let comps = ui.get_current_components().iter().collect::<Vec<_>>();
        if let Some(item) = comps.iter().find(|c| c.id == selected_id) {
            let idx = if item.tag_id.is_empty() {
                -1
            } else {
                ids.iter().position(|x| x == item.tag_id.as_str()).map(|p| p as i32).unwrap_or(-1)
            };
            ui.set_current_scene_tag_index(idx);
        } else {
            ui.set_current_scene_tag_index(-1);
        }
    }
}

fn handle_save_current_scene(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    if let Some(ui) = ui_handle.upgrade() {
        let scene_name = ui.get_current_editing_scene_name();
        let components = ui.get_current_components().iter().collect::<Vec<_>>();
        
        let mut domain_components: Vec<ViewComponent> = Vec::new();
        for comp in components {
            domain_components.push(ViewComponent {
                id: comp.id.to_string(),
                type_: comp.r#type.to_string(),
                x: comp.x as f64,
                y: comp.y as f64,
                width: comp.width as f64,
                height: comp.height as f64,
                color: comp.color_str.to_string(),
                text: comp.text.to_string(),
                tag_id: if comp.tag_id.is_empty() { None } else { Some(comp.tag_id.to_string()) },
                locked: comp.locked,
                visible: comp.visible,
            });
        }
        
        let json_content = serde_json::to_string(&domain_components).unwrap_or("[]".to_string());
        
        let mut pm = state.project_service.lock().unwrap();
        if let Some(project) = &mut pm.current_project {
            if let Some(scene) = project.scenes.iter_mut().find(|v| v.name == scene_name.as_str()) {
                scene.content = json_content;
                ui.set_status_text(SharedString::from("Scene saved"));
            }
        }
    }
}

fn handle_move_layer_up(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, index: i32) {
    if let Some(ui) = ui_handle.upgrade() {
        if index > 0 {
            let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
            let i = index as usize;
            if i < components.len() {
                let item = components.remove(i);
                components.insert(i - 1, item);
                ui.set_current_components(ModelRc::new(VecModel::from(components)));
            }
        }
    }
}

fn handle_move_layer_down(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, index: i32) {
    if let Some(ui) = ui_handle.upgrade() {
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        let i = index as usize;
        if components.len() >= 2 && i < components.len() - 1 {
            let item = components.remove(i);
            components.insert(i + 1, item);
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_bring_layer_to_front(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, index: i32) {
    if let Some(ui) = ui_handle.upgrade() {
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        let i = index as usize;
        if i < components.len() {
            let item = components.remove(i);
            components.push(item);
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_send_layer_to_back(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, index: i32) {
    if let Some(ui) = ui_handle.upgrade() {
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        let i = index as usize;
        if i < components.len() {
            let item = components.remove(i);
            components.insert(0, item);
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_toggle_layer_lock(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, index: i32) {
    if let Some(ui) = ui_handle.upgrade() {
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        let i = index as usize;
        if i < components.len() {
            if let Some(item) = components.get_mut(i) {
                item.locked = !item.locked;
            }
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_toggle_layer_visible(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, index: i32) {
    if let Some(ui) = ui_handle.upgrade() {
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        let i = index as usize;
        if i < components.len() {
            if let Some(item) = components.get_mut(i) {
                item.visible = !item.visible;
            }
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_duplicate_component(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, id: SharedString) {
    if let Some(ui) = ui_handle.upgrade() {
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        if let Some(orig) = components.iter().find(|c| c.id == id).cloned() {
            let new_id = uuid::Uuid::new_v4().to_string();
            let mut dup = orig;
            dup.id = SharedString::from(new_id);
            dup.x = dup.x + 10.0;
            dup.y = dup.y + 10.0;
            components.push(dup);
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_align_center_h(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    if let Some(ui) = ui_handle.upgrade() {
        let selected_id = ui.get_selected_component_id();
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
            item.x = (800.0 - item.width) / 2.0;
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_align_center_v(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    if let Some(ui) = ui_handle.upgrade() {
        let selected_id = ui.get_selected_component_id();
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
            item.y = (600.0 - item.height) / 2.0;
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_align_left(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    if let Some(ui) = ui_handle.upgrade() {
        let selected_id = ui.get_selected_component_id();
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
            item.x = 0.0;
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_align_right(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    if let Some(ui) = ui_handle.upgrade() {
        let selected_id = ui.get_selected_component_id();
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
            item.x = 800.0 - item.width;
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_align_top(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    if let Some(ui) = ui_handle.upgrade() {
        let selected_id = ui.get_selected_component_id();
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
            item.y = 0.0;
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_align_bottom(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    if let Some(ui) = ui_handle.upgrade() {
        let selected_id = ui.get_selected_component_id();
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
            item.y = 600.0 - item.height;
            ui.set_current_components(ModelRc::new(VecModel::from(components)));
        }
    }
}

fn handle_delete_component(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, id: SharedString) {
    if let Some(ui) = ui_handle.upgrade() {
        let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
        components.retain(|c| c.id != id);
        ui.set_current_components(ModelRc::new(VecModel::from(components)));
        let selected = ui.get_selected_component_id();
        if selected == id {
            ui.set_selected_component_id(SharedString::from(""));
            ui.set_current_scene_tag_index(-1);
        }
    }
}

fn handle_new_project(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    let mut pm = state.project_service.lock().unwrap();
    pm.new_project();
    if let Some(ui) = ui_handle.upgrade() {
        if let Some(project) = &pm.current_project {
            ui.set_has_project(true);
            ui.set_project_name(SharedString::from(project.name.clone()));
            ui.set_status_text(SharedString::from("New project created"));
            update_device_list(&ui, &project);
            update_tag_list(&ui, &project, "");
            update_scene_list(&ui, &project);
            update_alarm_list(&ui, &project);
            update_user_list(&ui, &project);
            update_total_tag_count(&ui, &project);
            ui.set_current_view(0); // Go to Dashboard
        }
    }
}

fn handle_open_project(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
        let path_str = path.to_string_lossy().to_string();
        let mut pm = state.project_service.lock().unwrap();
        match pm.load_project(&path_str) {
            Ok(_) => {
                if let Some(ui) = ui_handle.upgrade() {
                    if let Some(project) = &pm.current_project {
                        ui.set_has_project(true);
                        ui.set_project_name(SharedString::from(project.name.clone()));
                        ui.set_status_text(SharedString::from(format!("Loaded: {}", path_str)));
                        update_device_list(&ui, &project);
                        update_tag_list(&ui, &project, "");
                        update_scene_list(&ui, &project);
                        update_alarm_list(&ui, &project);
                        update_user_list(&ui, &project);
                        update_total_tag_count(&ui, &project);
                        ui.set_current_view(0); // Go to Dashboard
                    }
                }
            },
            Err(e) => {
                if let Some(ui) = ui_handle.upgrade() {
                    ui.set_status_text(SharedString::from(format!("Error loading: {}", e)));
                }
            }
        }
    }
}

fn handle_save_project(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    let current_path = {
        let pm = state.project_service.lock().unwrap();
        pm.current_path.clone()
    };

    let path_opt = if let Some(p) = current_path {
        Some(p)
    } else {
        rfd::FileDialog::new().add_filter("JSON", &["json"]).save_file().map(|p| p.to_string_lossy().to_string())
    };

    if let Some(path) = path_opt {
        let mut pm = state.project_service.lock().unwrap();
        match pm.save_project(&path) {
            Ok(_) => {
                if let Some(ui) = ui_handle.upgrade() {
                    ui.set_status_text(SharedString::from("Project saved"));
                }
            },
            Err(e) => {
                if let Some(ui) = ui_handle.upgrade() {
                    ui.set_status_text(SharedString::from(format!("Error saving: {}", e)));
                }
            }
        }
    }
}

fn handle_publish_project(_state: Rc<AppState>, _ui_handle: slint::Weak<AppWindow>) {
    // Implementation for publishing
}

fn handle_run_project(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    let path = state.last_published_path.borrow().clone();
    
    if let Some(path_str) = path {
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_status_text(SharedString::from(format!("Running project from: {}", path_str)));
        }

        let exe_name = if cfg!(target_os = "windows") { "rscada-runtime.exe" } else { "rscada-runtime" };
        let mut runtime_path = std::env::current_exe().unwrap_or_default().parent().unwrap_or(std::path::Path::new(".")).join(exe_name);
        
        if !runtime_path.exists() {
            let cwd = std::env::current_dir().unwrap_or_default();
            let p = cwd.join("target").join("debug").join(exe_name);
            if p.exists() {
                runtime_path = p;
            }
        }

        if runtime_path.exists() {
            match std::process::Command::new(runtime_path)
            .arg(&path_str)
            .spawn() {
                Ok(_) => {
                    if let Some(ui) = ui_handle.upgrade() {
                        ui.set_status_text(SharedString::from("Runtime started"));
                    }
                },
                Err(e) => {
                    if let Some(ui) = ui_handle.upgrade() {
                        ui.set_status_text(SharedString::from(format!("Failed to start runtime: {}", e)));
                    }
                }
            }
        } else {
            if let Some(ui) = ui_handle.upgrade() {
                ui.set_status_text(SharedString::from("Runtime executable not found"));
            }
        }
    } else {
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_status_text(SharedString::from("Please publish project first"));
        }
    }
}

fn handle_add_device(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    let mut pm = state.project_service.lock().unwrap();
    if let Some(_) = pm.add_device("New Device".to_string()) {
        if let Some(ui) = ui_handle.upgrade() {
            if let Some(project) = &pm.current_project {
                update_device_list(&ui, project);
                ui.set_status_text(SharedString::from("Device added"));
            }
        }
    } else {
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_status_text(SharedString::from("No project open"));
        }
    }
}

fn handle_update_device(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, id: SharedString, name: SharedString, desc: SharedString, proto_index: i32, enabled: bool) {
    let mut pm = state.project_service.lock().unwrap();
    let description = if desc.is_empty() { None } else { Some(desc.to_string()) };
    if let Some(_) = pm.update_device_full_by_id(id.to_string(), name.to_string(), description, proto_index, enabled) {
        if let Some(ui) = ui_handle.upgrade() {
            if let Some(project) = &pm.current_project {
                update_device_list(&ui, project);
                ui.set_status_text(SharedString::from("Device updated"));
            }
        }
    }
}

fn handle_delete_device(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, id: SharedString) {
    let mut pm = state.project_service.lock().unwrap();
    if let Some(_) = pm.delete_device_by_id(id.to_string()) {
        if let Some(ui) = ui_handle.upgrade() {
            if let Some(project) = &pm.current_project {
                update_device_list(&ui, project);
                update_alarm_list(&ui, project);
                update_total_tag_count(&ui, project);
                ui.set_status_text(SharedString::from("Device deleted"));
            }
        }
    }
}

fn handle_get_device_tags(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, device_id: SharedString) {
    let pm = state.project_service.lock().unwrap();
    if let Some(project) = &pm.current_project {
        if let Some(ui) = ui_handle.upgrade() {
            update_tag_list(&ui, project, &device_id);
        }
    }
}

fn handle_add_tag(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, device_id: SharedString, info: TagInfo) {
    if !device_id.is_empty() {
        let mut pm = state.project_service.lock().unwrap();
        
        let data_type = match info.data_type_index {
            0 => DataType::Boolean,
            1 => DataType::Int16,
            2 => DataType::UInt16,
            3 => DataType::Int32,
            4 => DataType::UInt32,
            5 => DataType::Float32,
            6 => DataType::Float64,
            7 => DataType::String,
            _ => DataType::Boolean,
        };
        let access_mode = match info.access_mode_index {
            0 => AccessMode::ReadOnly,
            1 => AccessMode::WriteOnly,
            2 => AccessMode::ReadWrite,
            _ => AccessMode::ReadWrite,
        };
        let scaling = if info.has_scaling {
            Some(Scaling {
                raw_min: info.raw_min.parse().unwrap_or(0.0),
                raw_max: info.raw_max.parse().unwrap_or(100.0),
                eng_min: info.eng_min.parse().unwrap_or(0.0),
                eng_max: info.eng_max.parse().unwrap_or(100.0),
            })
        } else {
            None
        };

        if let Some(_) = pm.add_tag_by_device_id(
            device_id.to_string(),
            info.name.to_string(), 
            info.address.to_string(),
            data_type,
            access_mode,
            Some(info.description.to_string()),
            scaling
        ) {
            if let Some(ui) = ui_handle.upgrade() {
                if let Some(project) = &pm.current_project {
                    update_tag_list(&ui, project, &device_id);
                    update_total_tag_count(&ui, project);
                    ui.set_status_text(SharedString::from("Tag added"));
                }
            }
        }
    } else {
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_status_text(SharedString::from("Please select a device first"));
        }
    }
}

fn handle_update_tag(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, device_id: SharedString, info: TagInfo) {
    if !device_id.is_empty() {
        let mut pm = state.project_service.lock().unwrap();
        
        let data_type = match info.data_type_index {
            0 => DataType::Boolean,
            1 => DataType::Int16,
            2 => DataType::UInt16,
            3 => DataType::Int32,
            4 => DataType::UInt32,
            5 => DataType::Float32,
            6 => DataType::Float64,
            7 => DataType::String,
            _ => DataType::Boolean,
        };
        let access_mode = match info.access_mode_index {
            0 => AccessMode::ReadOnly,
            1 => AccessMode::WriteOnly,
            2 => AccessMode::ReadWrite,
            _ => AccessMode::ReadWrite,
        };
        let scaling = if info.has_scaling {
            Some(Scaling {
                raw_min: info.raw_min.parse().unwrap_or(0.0),
                raw_max: info.raw_max.parse().unwrap_or(100.0),
                eng_min: info.eng_min.parse().unwrap_or(0.0),
                eng_max: info.eng_max.parse().unwrap_or(100.0),
            })
        } else {
            None
        };

        if let Some(_) = pm.update_tag_by_device_id(
            device_id.to_string(),
            info.id.to_string(),
            info.name.to_string(), 
            info.address.to_string(),
            data_type,
            access_mode,
            Some(info.description.to_string()),
            scaling
        ) {
            if let Some(ui) = ui_handle.upgrade() {
                if let Some(project) = &pm.current_project {
                    update_tag_list(&ui, project, &device_id);
                    ui.set_status_text(SharedString::from("Tag updated"));
                }
            }
        }
    }
}

fn handle_delete_tag(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, device_id: SharedString, tag_id: SharedString) {
    if !device_id.is_empty() {
        let mut pm = state.project_service.lock().unwrap();
        if let Some(_) = pm.delete_tag_by_device_id(device_id.to_string(), tag_id.to_string()) {
            if let Some(ui) = ui_handle.upgrade() {
                if let Some(project) = &pm.current_project {
                    update_tag_list(&ui, project, &device_id);
                    update_total_tag_count(&ui, project);
                    ui.set_status_text(SharedString::from("Tag deleted"));
                }
            }
        }
    }
}

fn handle_select_device_for_alarms(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, index: i32) {
    let pm = state.project_service.lock().unwrap();
    if let Some(project) = &pm.current_project {
        let mut tag_names: Vec<SharedString> = Vec::new();
        if index >= 0 && (index as usize) < project.devices.len() {
            let device = &project.devices[index as usize];
            for tag in &device.tags {
                tag_names.push(SharedString::from(tag.name.clone()));
            }
        }
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_alarm_tag_combo_model(ModelRc::new(VecModel::from(tag_names)));
        }
    }
}

fn handle_add_scene(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, name: SharedString) {
    let mut pm = state.project_service.lock().unwrap();
    if let Some(_) = pm.add_scene(name.to_string()) {
        if let Some(ui) = ui_handle.upgrade() {
            if let Some(project) = &pm.current_project {
                update_scene_list(&ui, project);
                ui.set_status_text(SharedString::from("Scene added"));
            }
        }
    }
}

fn handle_add_alarm(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, device_index: i32, tag_index: i32, name: SharedString, level_str: SharedString, cond_str: SharedString, threshold_str: SharedString) {
    if device_index >= 0 && tag_index >= 0 {
        let level = match level_str.as_str() {
            "warning" => AlarmLevel::Warning,
            "critical" => AlarmLevel::Critical,
            _ => AlarmLevel::Info,
        };
        let val = threshold_str.parse::<f64>().unwrap_or(0.0);
        let condition = match cond_str.as_str() {
            "HighHigh" => AlarmCondition::HighHigh(val),
            "High" => AlarmCondition::High(val),
            "Low" => AlarmCondition::Low(val),
            "LowLow" => AlarmCondition::LowLow(val),
            "Equal" => AlarmCondition::Equal(val),
            "NotEqual" => AlarmCondition::NotEqual(val),
            "True" => AlarmCondition::True,
            "False" => AlarmCondition::False,
            "Change" => AlarmCondition::Change,
            _ => AlarmCondition::Change,
        };
        
        let mut pm = state.project_service.lock().unwrap();
        if let Some(_) = pm.add_alarm_rule(device_index as usize, tag_index as usize, name.to_string(), level, condition) {
            if let Some(ui) = ui_handle.upgrade() {
                if let Some(project) = &pm.current_project {
                    update_alarm_list(&ui, project);
                    ui.set_status_text(SharedString::from("Alarm added"));
                }
            }
        }
    }
}

fn handle_add_user(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, username: SharedString, password: SharedString, role_str: SharedString) {
    let role = match role_str.as_str() {
        "Admin" => Role::Admin,
        "Engineer" => Role::Engineer,
        "Supervisor" => Role::Supervisor,
        _ => Role::Operator,
    };
    let mut pm = state.project_service.lock().unwrap();
    if let Some(_) = pm.add_user(username.to_string(), password.to_string(), role) {
        if let Some(ui) = ui_handle.upgrade() {
            if let Some(project) = &pm.current_project {
                update_user_list(&ui, project);
                ui.set_status_text(SharedString::from("User added"));
            }
        }
    }
}

fn handle_update_user(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, id: SharedString, username: SharedString, password: SharedString, role_str: SharedString) {
    let role = match role_str.as_str() {
        "Admin" => Role::Admin,
        "Engineer" => Role::Engineer,
        "Supervisor" => Role::Supervisor,
        _ => Role::Operator,
    };
    let mut pm = state.project_service.lock().unwrap();
    if let Some(_) = pm.update_user(id.to_string(), username.to_string(), password.to_string(), role) {
        if let Some(ui) = ui_handle.upgrade() {
            if let Some(project) = &pm.current_project {
                update_user_list(&ui, project);
                ui.set_status_text(SharedString::from("User updated"));
            }
        }
    }
}

fn handle_undo(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    if let Some(ui) = ui_handle.upgrade() {
        ui.set_status_text(SharedString::from("Undo not implemented yet"));
    }
}

fn handle_redo(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    if let Some(ui) = ui_handle.upgrade() {
        ui.set_status_text(SharedString::from("Redo not implemented yet"));
    }
}

fn handle_show_about(_state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>) {
    if let Some(ui) = ui_handle.upgrade() {
        ui.set_status_text(SharedString::from("RScada Editor v0.1.0"));
    }
}

fn handle_update_project_info(state: Rc<AppState>, ui_handle: slint::Weak<AppWindow>, name: SharedString, description: SharedString) {
    let mut pm = state.project_service.lock().unwrap();
    pm.update_project_info(name.to_string(), description.to_string());
    if let Some(ui) = ui_handle.upgrade() {
        if let Some(project) = &pm.current_project {
             ui.set_project_name(SharedString::from(project.name.clone()));
             ui.set_project_description(SharedString::from(project.description.clone().unwrap_or_default()));
             ui.set_status_text(SharedString::from("Project info updated"));
        }
    }
}


pub fn init(ui: &AppWindow, service: ProjectService) {
    let state = Rc::new(AppState::new(service));
    // Initialize protocol combo model
    {
        let protocols = vec![
            SharedString::from("Simulation"),
            SharedString::from("ModbusTcp"),
            SharedString::from("ModbusRtu"),
        ];
        ui.set_device_protocol_model(ModelRc::new(VecModel::from(protocols)));
    }

    // Open View Designer
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_open_scene_designer(move |index| handle_open_scene_designer(state.clone(), ui_handle.clone(), index));
    }

    // Add Component
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_add_component(move |comp_type| handle_add_component(state.clone(), ui_handle.clone(), comp_type));
    }

    // Select Component
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_select_component(move |id| handle_select_component(state.clone(), ui_handle.clone(), id));
    }

    // Update Component
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_update_component(move |id, x, y, w, h, color, text| handle_update_component(state.clone(), ui_handle.clone(), id, x, y, w, h, color, text));
    }

    // Select Tag for Component
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_select_tag_for_component(move |index| handle_select_tag_for_component(state.clone(), ui_handle.clone(), index));
    }

    // Select Tag Device for Component
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_select_tag_device_for_component(move |index| handle_select_tag_device_for_component(state.clone(), ui_handle.clone(), index));
    }

    // Save View (Scene)
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_save_current_scene(move || handle_save_current_scene(state.clone(), ui_handle.clone()));
    }

    // Layer Management
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_move_layer_up(move |index| handle_move_layer_up(state.clone(), ui_handle.clone(), index));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_move_layer_down(move |index| handle_move_layer_down(state.clone(), ui_handle.clone(), index));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_bring_layer_to_front(move |index| handle_bring_layer_to_front(state.clone(), ui_handle.clone(), index));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_send_layer_to_back(move |index| handle_send_layer_to_back(state.clone(), ui_handle.clone(), index));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_toggle_layer_lock(move |index| handle_toggle_layer_lock(state.clone(), ui_handle.clone(), index));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_toggle_layer_visible(move |index| handle_toggle_layer_visible(state.clone(), ui_handle.clone(), index));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_duplicate_component(move |id| handle_duplicate_component(state.clone(), ui_handle.clone(), id));
    }

    // Alignment
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_align_center_h(move || handle_align_center_h(state.clone(), ui_handle.clone()));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_align_center_v(move || handle_align_center_v(state.clone(), ui_handle.clone()));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_align_left(move || handle_align_left(state.clone(), ui_handle.clone()));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_align_right(move || handle_align_right(state.clone(), ui_handle.clone()));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_align_top(move || handle_align_top(state.clone(), ui_handle.clone()));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_align_bottom(move || handle_align_bottom(state.clone(), ui_handle.clone()));
    }

    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_delete_component(move |id| handle_delete_component(state.clone(), ui_handle.clone(), id));
    }

    // New Project
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_new_project(move || handle_new_project(state.clone(), ui_handle.clone()));
    }

    // Open Project
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_open_project(move || handle_open_project(state.clone(), ui_handle.clone()));
    }

    // Save Project
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_save_project(move || handle_save_project(state.clone(), ui_handle.clone()));
    }

    // Publish Project
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_publish_project(move || handle_publish_project(state.clone(), ui_handle.clone()));
    }

    // Run Project
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_run_project(move || handle_run_project(state.clone(), ui_handle.clone()));
    }

    // Add Device
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_add_device(move || handle_add_device(state.clone(), ui_handle.clone()));
    }

    // Update Device
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_update_device(move |id, name, desc, proto, enabled| handle_update_device(state.clone(), ui_handle.clone(), id, name, desc, proto, enabled));
    }
    
    // Delete Device
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_delete_device(move |id| handle_delete_device(state.clone(), ui_handle.clone(), id));
    }

    // Select Device for editing
    // No backend handler needed for request_device_details as info is now in DeviceInfo


    // Get Device Tags
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_get_device_tags(move |id| handle_get_device_tags(state.clone(), ui_handle.clone(), id));
    }

    // Add Tag
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_add_tag(move |device_id, info| handle_add_tag(state.clone(), ui_handle.clone(), device_id, info));
    }

    // Update Tag
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_update_tag(move |device_id, info| handle_update_tag(state.clone(), ui_handle.clone(), device_id, info));
    }

    // Delete Tag
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_delete_tag(move |device_id, id| handle_delete_tag(state.clone(), ui_handle.clone(), device_id, id));
    }

    // Select Device for Alarms
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_select_device_for_alarms(move |index| handle_select_device_for_alarms(state.clone(), ui_handle.clone(), index));
    }

    // Add Scene
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_add_scene(move |name| handle_add_scene(state.clone(), ui_handle.clone(), name));
    }

    // Add Alarm
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_add_alarm(move |device_index, tag_index, name, level, cond, thresh| handle_add_alarm(state.clone(), ui_handle.clone(), device_index, tag_index, name, level, cond, thresh));
    }

    // Add User
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_add_user(move |username, password, role| handle_add_user(state.clone(), ui_handle.clone(), username, password, role));
    }

    // Update User
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_update_user(move |id, username, password, role| handle_update_user(state.clone(), ui_handle.clone(), id, username, password, role));
    }

    // Undo/Redo/About
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_undo(move || handle_undo(state.clone(), ui_handle.clone()));
    }
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_redo(move || handle_redo(state.clone(), ui_handle.clone()));
    }
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_show_about(move || handle_show_about(state.clone(), ui_handle.clone()));
    }

    // Update Project Info
    {
        let state = state.clone();
        let ui_handle = ui.as_weak();
        ui.on_update_project_info(move |name, desc| handle_update_project_info(state.clone(), ui_handle.clone(), name, desc));
    }
}
