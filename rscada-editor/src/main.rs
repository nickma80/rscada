slint::include_modules!();

mod project_manager;
mod application;

use project_manager::ProjectManager;
use application::EditorApp;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use slint::{SharedString, ModelRc, VecModel, StandardListViewItem, Model, Color, ComponentHandle};
use rscada_core::domain::project::Project;
use rscada_core::domain::user::Role;
use rscada_core::domain::device::ProtocolConfig;
use rscada_core::domain::alarm::{AlarmLevel, AlarmCondition};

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
    let mut rows: Vec<ModelRc<StandardListViewItem>> = Vec::new();
    let mut device_names: Vec<SharedString> = Vec::new();
    
    for device in &project.devices {
        let items = vec![
            StandardListViewItem::from(SharedString::from(device.name.clone())),
            StandardListViewItem::from(SharedString::from(format!("{:?}", device.protocol))),
            StandardListViewItem::from(SharedString::from(device.id.to_string())),
        ];
        rows.push(ModelRc::new(VecModel::from(items)));
        device_names.push(SharedString::from(device.name.clone()));
    }
    ui.set_device_rows(ModelRc::new(VecModel::from(rows)));
    ui.set_device_combo_model(ModelRc::new(VecModel::from(device_names.clone())));
    ui.set_alarm_device_combo_model(ModelRc::new(VecModel::from(device_names)));
}

fn update_tag_list(ui: &AppWindow, project: &Project, device_index: i32) {
    let mut rows: Vec<ModelRc<StandardListViewItem>> = Vec::new();
    if device_index >= 0 && (device_index as usize) < project.devices.len() {
        let device = &project.devices[device_index as usize];
        for tag in &device.tags {
             let items = vec![
                StandardListViewItem::from(SharedString::from(tag.name.clone())),
                StandardListViewItem::from(SharedString::from(tag.address.clone())),
                StandardListViewItem::from(SharedString::from(format!("{:?}", tag.data_type))),
                StandardListViewItem::from(SharedString::from(format!("{:?}", tag.access_mode))),
            ];
            rows.push(ModelRc::new(VecModel::from(items)));
        }
    }
    ui.set_tag_rows(ModelRc::new(VecModel::from(rows)));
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

#[tokio::main]
async fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let project_manager = Arc::new(Mutex::new(ProjectManager::new()));
    let app = EditorApp::new(project_manager.clone());
    let view_tag_ids: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let view_tag_device_names: Rc<RefCell<Vec<SharedString>>> = Rc::new(RefCell::new(Vec::new()));
    // New Project
    // View Designer Logic
    let pm_clone = project_manager.clone();
    let ui_handle = ui.as_weak();
    // Use a RefCell to store the temporary editing state to avoid constant deserialization
    // But for simplicity in this MVP, we will update the Project struct directly on every change
    // Or keep a local cache. Let's try to read from Project directly first.
    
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
    let view_tag_ids = view_tag_ids.clone();
    ui.on_open_scene_designer(move |scene_index| {
        let pm = pm_clone.lock().unwrap();
        if let Some(project) = &pm.current_project {
            if scene_index >= 0 && (scene_index as usize) < project.scenes.len() {
                let scene = &project.scenes[scene_index as usize];
                let components: Vec<rscada_core::domain::scene::ViewComponent> = serde_json::from_str(&scene.content).unwrap_or_default();
                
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
                    *view_tag_device_names.borrow_mut() = device_names.clone();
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
                    *view_tag_ids.borrow_mut() = ids;
                    ui.set_scene_tag_combo_model(ModelRc::new(VecModel::from(names)));
                    ui.set_current_editing_scene_name(SharedString::from(scene.name.clone()));
                    ui.set_current_components(ModelRc::new(VecModel::from(ui_components)));
                    ui.set_current_view(10); // Switch to designer view
                }
            }
        }
    }); }

    // Add Component
    let ui_handle = ui.as_weak();
    ui.on_add_component(move |comp_type| {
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
    });

    // Select Component
    {
    let view_tag_ids = view_tag_ids.clone();
    let ui_handle = ui.as_weak();
    let pm_for_select = project_manager.clone();
    ui.on_select_component(move |id| {
        if let Some(ui) = ui_handle.upgrade() {
            let pm = pm_for_select.lock().unwrap();
            let components = ui.get_current_components().iter().collect::<Vec<_>>();
            if let Some(item) = components.iter().find(|c| c.id == id) {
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
                        }
                    }
                }
                *view_tag_ids.borrow_mut() = tag_ids;
                ui.set_scene_tag_combo_model(ModelRc::new(VecModel::from(tag_names)));
                ui.set_current_scene_tag_device_index(device_idx);
                let ids = view_tag_ids.borrow();
                let idx = if item.tag_id.is_empty() {
                    -1
                } else {
                    ids.iter().position(|x| x == item.tag_id.as_str()).map(|p| p as i32).unwrap_or(-1)
                };
                ui.set_current_scene_tag_index(idx);
            }
        }
    }); }

    // Update Component
    let ui_handle = ui.as_weak();
    ui.on_update_component(move |id, x, y, w, h, color_str, text| {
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
    });

    {
    let ui_handle = ui.as_weak();
    let view_tag_ids = view_tag_ids.clone();
    ui.on_select_tag_for_component(move |index| {
        if let Some(ui) = ui_handle.upgrade() {
            let selected_id = ui.get_selected_component_id();
            let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
            if index >= 0 {
                let ids = view_tag_ids.borrow();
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
    }); }

    {
    let ui_handle = ui.as_weak();
    let pm_for_tag_device = project_manager.clone();
    let view_tag_ids = view_tag_ids.clone();
    ui.on_select_tag_device_for_component(move |index| {
        if let Some(ui) = ui_handle.upgrade() {
            let pm = pm_for_tag_device.lock().unwrap();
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
            *view_tag_ids.borrow_mut() = ids.clone();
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
    }); }

    // Save View
    let pm_clone = project_manager.clone();
    let ui_handle = ui.as_weak();
    ui.on_save_current_scene(move || {
        if let Some(ui) = ui_handle.upgrade() {
            let scene_name = ui.get_current_editing_scene_name();
            let components = ui.get_current_components().iter().collect::<Vec<_>>();
            
            let mut domain_components: Vec<rscada_core::domain::scene::ViewComponent> = Vec::new();
            for comp in components {
                domain_components.push(rscada_core::domain::scene::ViewComponent {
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
            
            let mut pm = pm_clone.lock().unwrap();
            if let Some(project) = &mut pm.current_project {
                if let Some(scene) = project.scenes.iter_mut().find(|v| v.name == scene_name.as_str()) {
                    scene.content = json_content;
                    ui.set_status_text(SharedString::from("Scene saved"));
                }
            }
        }
    });

    {
    let ui_handle = ui.as_weak();
    ui.on_move_layer_up(move |index| {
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
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_move_layer_down(move |index| {
        if let Some(ui) = ui_handle.upgrade() {
            let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
            let i = index as usize;
            if components.len() >= 2 && i < components.len() - 1 {
                let item = components.remove(i);
                components.insert(i + 1, item);
                ui.set_current_components(ModelRc::new(VecModel::from(components)));
            }
        }
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_bring_layer_to_front(move |index| {
        if let Some(ui) = ui_handle.upgrade() {
            let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
            let i = index as usize;
            if i < components.len() {
                let item = components.remove(i);
                components.push(item);
                ui.set_current_components(ModelRc::new(VecModel::from(components)));
            }
        }
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_send_layer_to_back(move |index| {
        if let Some(ui) = ui_handle.upgrade() {
            let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
            let i = index as usize;
            if i < components.len() {
                let item = components.remove(i);
                components.insert(0, item);
                ui.set_current_components(ModelRc::new(VecModel::from(components)));
            }
        }
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_toggle_layer_lock(move |index| {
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
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_toggle_layer_visible(move |index| {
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
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_duplicate_component(move |id| {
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
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_align_center_h(move || {
        if let Some(ui) = ui_handle.upgrade() {
            let selected_id = ui.get_selected_component_id();
            let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
            if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
                item.x = (800.0 - item.width) / 2.0;
                ui.set_current_components(ModelRc::new(VecModel::from(components)));
            }
        }
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_align_center_v(move || {
        if let Some(ui) = ui_handle.upgrade() {
            let selected_id = ui.get_selected_component_id();
            let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
            if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
                item.y = (600.0 - item.height) / 2.0;
                ui.set_current_components(ModelRc::new(VecModel::from(components)));
            }
        }
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_align_left(move || {
        if let Some(ui) = ui_handle.upgrade() {
            let selected_id = ui.get_selected_component_id();
            let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
            if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
                item.x = 0.0;
                ui.set_current_components(ModelRc::new(VecModel::from(components)));
            }
        }
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_align_right(move || {
        if let Some(ui) = ui_handle.upgrade() {
            let selected_id = ui.get_selected_component_id();
            let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
            if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
                item.x = 800.0 - item.width;
                ui.set_current_components(ModelRc::new(VecModel::from(components)));
            }
        }
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_align_top(move || {
        if let Some(ui) = ui_handle.upgrade() {
            let selected_id = ui.get_selected_component_id();
            let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
            if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
                item.y = 0.0;
                ui.set_current_components(ModelRc::new(VecModel::from(components)));
            }
        }
    }); }

    {
    let ui_handle = ui.as_weak();
    ui.on_align_bottom(move || {
        if let Some(ui) = ui_handle.upgrade() {
            let selected_id = ui.get_selected_component_id();
            let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
            if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
                item.y = 600.0 - item.height;
                ui.set_current_components(ModelRc::new(VecModel::from(components)));
            }
        }
    }); }
    {
    let ui_handle = ui.as_weak();
    ui.on_delete_component(move |id| {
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
    }); }

    let ui_handle = ui.as_weak();
    let app_new = app.clone();
    ui.on_new_project(move || {
        let project = app_new.new_project();
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_has_project(true);
            ui.set_project_name(SharedString::from(project.name.clone()));
            ui.set_status_text(SharedString::from("New project created"));
            update_device_list(&ui, &project);
            update_tag_list(&ui, &project, -1);
            update_scene_list(&ui, &project);
            update_alarm_list(&ui, &project);
            update_user_list(&ui, &project);
            update_total_tag_count(&ui, &project);
            ui.set_current_view(0); // Go to Dashboard
        }
    });

    // Open Project
    let ui_handle = ui.as_weak();
    let app_open = app.clone();
    ui.on_open_project(move || {
        if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
            let path_str = path.to_string_lossy().to_string();
             match app_open.open_project(&path_str) {
                 Ok(project) => {
                     if let Some(ui) = ui_handle.upgrade() {
                         ui.set_has_project(true);
                         ui.set_project_name(SharedString::from(project.name.clone()));
                         ui.set_status_text(SharedString::from(format!("Loaded: {}", path_str)));
                         update_device_list(&ui, &project);
                         update_tag_list(&ui, &project, -1);
                         update_scene_list(&ui, &project);
                         update_alarm_list(&ui, &project);
                         update_user_list(&ui, &project);
                         update_total_tag_count(&ui, &project);
                         ui.set_current_view(0); // Go to Dashboard
                     }
                 },
                 Err(e) => {
                     if let Some(ui) = ui_handle.upgrade() {
                         ui.set_status_text(SharedString::from(format!("Error loading: {}", e)));
                     }
                 }
             }
        }
    });

    // Save Project
    let pm_clone = project_manager.clone();
    let ui_handle = ui.as_weak();
    let app_save = app.clone();
    ui.on_save_project(move || {
        let current_path = {
            let pm = pm_clone.lock().unwrap();
            pm.current_path.clone()
        };

        let path_opt = if let Some(p) = current_path {
            Some(p)
        } else {
            rfd::FileDialog::new().add_filter("JSON", &["json"]).save_file().map(|p| p.to_string_lossy().to_string())
        };

        if let Some(path) = path_opt {
             match app_save.save_project(&path) {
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
    });
    
    // Publish Project
    let pm_clone = project_manager.clone();
    let ui_handle = ui.as_weak();
    // Store last published path for Run
    let last_published_path: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let last_pub_clone = last_published_path.clone();

    ui.on_publish_project(move || {
        // let project_opt = {
        //     let pm = pm_clone.lock().unwrap();
        //     pm.current_project.clone()
        // };
        
        // if let Some(project) = project_opt {
        //      if let Some(path) = rfd::FileDialog::new().pick_folder() {
        //          let path_str = path.to_string_lossy().to_string();
        //          let ui_handle = ui_handle.clone();
        //          *last_pub_clone.borrow_mut() = Some(path_str.clone());
                 
        //          tokio::spawn(async move {
        //               match SurrealPublisher::publish(&project, &path_str).await {
        //                   Ok(_) => {
        //                       let _ = slint::invoke_from_event_loop(move || {
        //                           if let Some(ui) = ui_handle.upgrade() {
        //                               ui.set_status_text(SharedString::from("Published Successfully!"));
        //                           }
        //                       });
        //                   },
        //                   Err(e) => {
        //                       let msg = format!("Publish Error: {}", e);
        //                       let _ = slint::invoke_from_event_loop(move || {
        //                           if let Some(ui) = ui_handle.upgrade() {
        //                               ui.set_status_text(SharedString::from(msg));
        //                           }
        //                       });
        //                   }
        //               }
        //          });
        //      }
        // } else {
        //      if let Some(ui) = ui_handle.upgrade() {
        //          ui.set_status_text(SharedString::from("No project to publish"));
        //      }
        // }
    });

    // Run Project
    let last_pub_clone = last_published_path.clone();
    let ui_handle = ui.as_weak();
    ui.on_run_project(move || {
        // Check if we have a last published path
        let path = last_pub_clone.borrow().clone();
        
        if let Some(path_str) = path {
            if let Some(ui) = ui_handle.upgrade() {
                ui.set_status_text(SharedString::from(format!("Running project from: {}", path_str)));
            }

            // Spawn runtime process
            // We assume rscada-runtime is in the same directory as rscada-editor or in target/debug/release
            // For dev env, we try to find it.
            
            let exe_name = if cfg!(target_os = "windows") { "rscada-runtime.exe" } else { "rscada-runtime" };
            
            // Try current dir first
            let mut runtime_path = std::env::current_exe().unwrap_or_default().parent().unwrap_or(std::path::Path::new(".")).join(exe_name);
            
            if !runtime_path.exists() {
                // Try to find in target/debug if we are running from cargo run
                // Assuming we are in rscada-editor/target/debug
                // And runtime is in rscada-runtime/target/debug (no, usually same target dir)
                // If we are in target/debug/rscada-editor.exe, runtime is target/debug/rscada-runtime.exe
                // So it should be found by first check.
                
                // If not found, maybe we are running from workspace root via cargo run -p rscada-editor?
                // Then the binary is in target/debug/
                
                // Let's try to locate it relative to current working directory if not found next to executable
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
    });

    // Add Device
    let ui_handle = ui.as_weak();
    let app_add_device = app.clone();
    ui.on_add_device(move || {
        if let Some(_) = app_add_device.add_device("New Device".to_string()) {
             if let Some(ui) = ui_handle.upgrade() {
                if let Some(project) = app_add_device.current_project().as_ref() {
                     update_device_list(&ui, project);
                     ui.set_status_text(SharedString::from("Device added"));
                }
             }
        } else {
             if let Some(ui) = ui_handle.upgrade() {
                 ui.set_status_text(SharedString::from("No project open"));
             }
        }
    });

    // Update Device
    let ui_handle = ui.as_weak();
    let app_update_device = app.clone();
    ui.on_update_device(move |index, name| {
        if let Some(_) = app_update_device.update_device(index as usize, name.to_string()) {
             if let Some(ui) = ui_handle.upgrade() {
                if let Some(project) = app_update_device.current_project().as_ref() {
                     update_device_list(&ui, project);
                     ui.set_status_text(SharedString::from("Device updated"));
                }
             }
        }
    });

    // Update Device Protocol
    let ui_handle = ui.as_weak();
    let app_update_proto = app.clone();
    ui.on_update_device_protocol(move |index, proto_index| {
        let proto = match proto_index {
            1 => ProtocolConfig::ModbusTcp { ip: "127.0.0.1".to_string(), port: 502, slave_id: 1 },
            2 => ProtocolConfig::ModbusRtu { port: "COM1".to_string(), baud_rate: 9600, slave_id: 1 },
            _ => ProtocolConfig::Simulation,
        };
        if let Some(_) = app_update_proto.update_device_protocol(index as usize, proto) {
            if let Some(ui) = ui_handle.upgrade() {
                if let Some(project) = app_update_proto.current_project().as_ref() {
                    update_device_list(&ui, project);
                    ui.set_status_text(SharedString::from("Protocol updated"));
                }
            }
        }
    });

    // Select Device for editing
    let pm_clone = project_manager.clone();
    let ui_handle = ui.as_weak();
    ui.on_select_device(move |index| {
        let pm = pm_clone.lock().unwrap();
        if let Some(project) = &pm.current_project {
             if let Some(ui) = ui_handle.upgrade() {
                if index >= 0 && (index as usize) < project.devices.len() {
                    let device = &project.devices[index as usize];
                    ui.set_edit_device_name(SharedString::from(device.name.clone()));
                    ui.set_edit_device_id(SharedString::from(device.id.to_string()));
                    let proto_idx = match &device.protocol {
                        ProtocolConfig::Simulation => 0,
                        ProtocolConfig::ModbusTcp { .. } => 1,
                        ProtocolConfig::ModbusRtu { .. } => 2,
                    };
                    ui.set_edit_device_protocol_index(proto_idx);
                }
             }
        }
    });

    // Select Device for Tags
    let pm_clone = project_manager.clone();
    let ui_handle = ui.as_weak();
    ui.on_select_device_for_tags(move |index| {
        let pm = pm_clone.lock().unwrap();
        if let Some(project) = &pm.current_project {
            if let Some(ui) = ui_handle.upgrade() {
                update_tag_list(&ui, project, index);
            }
        }
    });

    // Add Tag
    let ui_handle = ui.as_weak();
    let app_add_tag = app.clone();
    ui.on_add_tag(move |device_index, name, address| {
        if device_index >= 0 {
             if let Some(_) = app_add_tag.add_tag(device_index as usize, name.to_string(), address.to_string()) {
                if let Some(ui) = ui_handle.upgrade() {
                    if let Some(project) = app_add_tag.current_project().as_ref() {
                        update_tag_list(&ui, project, device_index);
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
    });

    let pm_clone = project_manager.clone();
    let ui_handle = ui.as_weak();
    ui.on_select_device_for_alarms(move |index| {
        let pm = pm_clone.lock().unwrap();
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
    });

    let ui_handle = ui.as_weak();
    let app_add_scene = app.clone();
    ui.on_add_scene(move |name| {
        if let Some(_) = app_add_scene.add_scene(name.to_string()) {
            if let Some(ui) = ui_handle.upgrade() {
                if let Some(project) = app_add_scene.current_project().as_ref() {
                    update_scene_list(&ui, project);
                    ui.set_status_text(SharedString::from("Scene added"));
                }
            }
        }
    });

    let ui_handle = ui.as_weak();
    let app_add_alarm = app.clone();
    ui.on_add_alarm(move |device_index, tag_index, name, level_str, cond_str, threshold_str| {
        if device_index >= 0 && tag_index >= 0 {
            let level = match level_str.as_str() {
                "warning" => AlarmLevel::Warning,
                "critical" => AlarmLevel::Critical,
                _ => AlarmLevel::Info,
            };
            let needs_value = matches!(cond_str.as_str(), "HighHigh" | "High" | "Low" | "LowLow" | "Equal" | "NotEqual");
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
            let _ = needs_value;
            if let Some(_) = app_add_alarm.add_alarm_rule(device_index as usize, tag_index as usize, name.to_string(), level, condition) {
                if let Some(ui) = ui_handle.upgrade() {
                    if let Some(project) = app_add_alarm.current_project().as_ref() {
                        update_alarm_list(&ui, project);
                        ui.set_status_text(SharedString::from("Alarm added"));
                    }
                }
            }
        }
    });

    let ui_handle = ui.as_weak();
    let app_add_user = app.clone();
    ui.on_add_user(move |username, password, role_str| {
        let role = match role_str.as_str() {
            "Admin" => Role::Admin,
            "Engineer" => Role::Engineer,
            "Supervisor" => Role::Supervisor,
            _ => Role::Operator,
        };
        if let Some(_) = app_add_user.add_user(username.to_string(), password.to_string(), role) {
            if let Some(ui) = ui_handle.upgrade() {
                if let Some(project) = app_add_user.current_project().as_ref() {
                    update_user_list(&ui, project);
                    ui.set_status_text(SharedString::from("User added"));
                }
            }
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_undo(move || {
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_status_text(SharedString::from("Undo not implemented yet"));
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_redo(move || {
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_status_text(SharedString::from("Redo not implemented yet"));
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_show_about(move || {
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_status_text(SharedString::from("RScada Editor v0.1.0"));
        }
    });

    ui.run()
}
