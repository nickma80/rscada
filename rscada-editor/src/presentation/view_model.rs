use std::time::{Instant, Duration};
use std::rc::Rc;
use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use slint::{SharedString, ModelRc, VecModel, StandardListViewItem, Model, Color, ComponentHandle};
use crate::{MainWindow,  I18n};
use crate::application::project_service::ProjectService;
use rscada_core::domain::project::Project;
use rscada_core::domain::user::Role;
use rscada_core::domain::device::ProtocolConfig;
use rscada_core::domain::device::{DataType, AccessMode, Scaling};
use rscada_core::domain::alarm::{AlarmLevel, AlarmCondition};
use rscada_core::domain::view::Widget;
use rscada_core::repo::widget_repo::WidgetRepo;
use rscada_core::domain::widget::ToolWidget as DomainToolWidget;
use rscada_core::domain::widget::WidgetPropertyType;
use rscada_core::infra::svg_renderer::SvgRenderer;
use rscada_core::domain::i18n::I18nService;

pub struct AppState {
    pub project_service: Arc<Mutex<ProjectService>>,
    pub widget_repo: Arc<dyn WidgetRepo>,
    pub widget_map: Rc<RefCell<HashMap<String, DomainToolWidget>>>,
    pub view_tag_ids: Rc<RefCell<Vec<String>>>,
    pub view_tag_device_names: Rc<RefCell<Vec<SharedString>>>,
    pub last_published_path: Rc<RefCell<Option<String>>>,
    pub last_click: Rc<RefCell<Option<(String, Instant)>>>,
    pub i18n_service: Arc<I18nService>,
}

impl AppState {
    pub fn new(service: ProjectService, widget_repo: Arc<dyn WidgetRepo>, i18n_service: Arc<I18nService>) -> Self {
        Self {
            project_service: Arc::new(Mutex::new(service)),
            widget_repo,
            widget_map: Rc::new(RefCell::new(HashMap::new())),
            view_tag_ids: Rc::new(RefCell::new(Vec::new())),
            view_tag_device_names: Rc::new(RefCell::new(Vec::new())),
            last_published_path: Rc::new(RefCell::new(None)),
            last_click: Rc::new(RefCell::new(None)),
            i18n_service,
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

fn update_device_list(ui: &MainWindow, project: &Project) {
    // let mut rows: Vec<DeviceInfo> = Vec::new();
    // let mut device_names: Vec<SharedString> = Vec::new();
    
    // for device in &project.devices {
    //     let info = DeviceInfo {
    //         id: SharedString::from(device.id.to_string()),
    //         name: SharedString::from(device.name.clone()),
    //         description: SharedString::from(device.description.clone().unwrap_or_default()),
    //         protocol_index: match &device.protocol {
    //             ProtocolConfig::Simulation => 0,
    //             ProtocolConfig::ModbusTcp { .. } => 1,
    //             ProtocolConfig::ModbusRtu { .. } => 2,
    //         },
    //         enabled: device.enabled,
    //     };
    //     rows.push(info);
    //     device_names.push(SharedString::from(device.name.clone()));
    // }
    // let mut device_ids: Vec<SharedString> = Vec::new();
    // for device in &project.devices {
    //     device_ids.push(SharedString::from(device.id.to_string()));
    // }
    // ui.set_project_devices(ModelRc::new(VecModel::from(rows)));
    // ui.set_project_device_names(ModelRc::new(VecModel::from(device_names)));
    // ui.set_project_device_ids(ModelRc::new(VecModel::from(device_ids)));
}

fn update_tag_list(ui: &MainWindow, project: &Project, device_id: &str) {
    // let mut rows: Vec<TagInfo> = Vec::new();
    // if let Some(device) = project.devices.iter().find(|d| d.id.to_string() == device_id) {
    //     for tag in &device.tags {
    //          let (dt_str, dt_idx) = match tag.data_type {
    //              DataType::Boolean => ("Boolean", 0),
    //              DataType::Int16 => ("Int16", 1),
    //              DataType::UInt16 => ("UInt16", 2),
    //              DataType::Int32 => ("Int32", 3),
    //              DataType::UInt32 => ("UInt32", 4),
    //              DataType::Float32 => ("Float32", 5),
    //              DataType::Float64 => ("Float64", 6),
    //              DataType::String => ("String", 7),
    //          };
    //          let (am_str, am_idx) = match tag.access_mode {
    //              AccessMode::ReadOnly => ("ReadOnly", 0),
    //              AccessMode::WriteOnly => ("WriteOnly", 1),
    //              AccessMode::ReadWrite => ("ReadWrite", 2),
    //          };
             
    //          let (scaling_str, has_scaling, r_min, r_max, e_min, e_max) = if let Some(s) = &tag.scaling {
    //              (
    //                  format!("{}-{}->{}-{}", s.raw_min, s.raw_max, s.eng_min, s.eng_max),
    //                  true,
    //                  s.raw_min.to_string(), s.raw_max.to_string(),
    //                  s.eng_min.to_string(), s.eng_max.to_string()
    //              )
    //          } else {
    //              ("".to_string(), false, "0".to_string(), "100".to_string(), "0".to_string(), "100".to_string())
    //          };

    //          let info = TagInfo {
    //             id: SharedString::from(tag.id.to_string()),
    //             name: SharedString::from(tag.name.clone()),
    //             address: SharedString::from(tag.address.clone()),
    //             data_type: SharedString::from(dt_str),
    //             data_type_index: dt_idx,
    //             access_mode: SharedString::from(am_str),
    //             access_mode_index: am_idx,
    //             description: SharedString::from(tag.description.clone().unwrap_or_default()),
    //             scaling: SharedString::from(scaling_str),
    //             has_scaling,
    //             raw_min: SharedString::from(r_min),
    //             raw_max: SharedString::from(r_max),
    //             eng_min: SharedString::from(e_min),
    //             eng_max: SharedString::from(e_max),
    //         };
    //         rows.push(info);
    //     }
    // }
    // ui.set_tags(ModelRc::new(VecModel::from(rows)));
}

fn update_view_list(ui: &MainWindow, project: &Project) {
    // let mut rows: Vec<ModelRc<StandardListViewItem>> = Vec::new();
    // for view in &project.views {
    //     let items = vec![
    //         StandardListViewItem::from(SharedString::from(view.name.clone())),
    //         StandardListViewItem::from(SharedString::from(format!("{}x{}", view.width, view.height))),
    //         StandardListViewItem::from(SharedString::from(view.id.to_string())),
    //     ];
    //     rows.push(ModelRc::new(VecModel::from(items)));
    // }
    // ui.set_view_rows(ModelRc::new(VecModel::from(rows)));
}

fn update_alarm_list(ui: &MainWindow, project: &Project) {
    // let mut rows: Vec<ModelRc<StandardListViewItem>> = Vec::new();
    // for rule in &project.alarm_rules {
    //     let mut tag_name = String::new();
    //     'outer: for device in &project.devices {
    //         for tag in &device.tags {
    //             if tag.id == rule.tag_id {
    //                 tag_name = tag.name.clone();
    //                 break 'outer;
    //             }
    //         }
    //     }
    //     let cond_text = match &rule.condition {
    //         AlarmCondition::HighHigh(v) => format!("HighHigh({})", v),
    //         AlarmCondition::High(v) => format!("High({})", v),
    //         AlarmCondition::Low(v) => format!("Low({})", v),
    //         AlarmCondition::LowLow(v) => format!("LowLow({})", v),
    //         AlarmCondition::Equal(v) => format!("Equal({})", v),
    //         AlarmCondition::NotEqual(v) => format!("NotEqual({})", v),
    //         AlarmCondition::True => "True".to_string(),
    //         AlarmCondition::False => "False".to_string(),
    //         AlarmCondition::Change => "Change".to_string(),
    //     };
    //     let items = vec![
    //         StandardListViewItem::from(SharedString::from(rule.name.clone())),
    //         StandardListViewItem::from(SharedString::from(tag_name)),
    //         StandardListViewItem::from(SharedString::from(match rule.level { AlarmLevel::Info => "info".to_string(), AlarmLevel::Warning => "warning".to_string(), AlarmLevel::Critical => "critical".to_string() })),
    //         StandardListViewItem::from(SharedString::from(cond_text)),
    //         StandardListViewItem::from(SharedString::from(if rule.enabled { "true" } else { "false" })),
    //     ];
    //     rows.push(ModelRc::new(VecModel::from(items)));
    // }
    // ui.set_alarm_rows(ModelRc::new(VecModel::from(rows)));
}

fn update_user_list(ui: &MainWindow, project: &Project) {
    // let mut rows: Vec<ModelRc<StandardListViewItem>> = Vec::new();
    // for user in &project.users {
    //     let items = vec![
    //         StandardListViewItem::from(SharedString::from(user.username.clone())),
    //         StandardListViewItem::from(SharedString::from(format!("{:?}", user.role))),
    //         StandardListViewItem::from(SharedString::from(if user.enabled { "true" } else { "false" })),
    //         StandardListViewItem::from(SharedString::from(user.id.to_string())),
    //     ];
    //     rows.push(ModelRc::new(VecModel::from(items)));
    // }
    // ui.set_user_rows(ModelRc::new(VecModel::from(rows)));
}

fn update_total_tag_count(ui: &MainWindow, project: &Project) {
    // let mut count = 0;
    // for device in &project.devices {
    //     count += device.tags.len();
    // }
    // ui.set_total_tag_count(count as i32);
}

    // Helper to convert ViewComponent to UI ComponentItem
fn convert_to_ui_component(comp: &Widget, state: &AppState) {
    // let mut svg_content = slint::Image::default();
    // let mut ui_properties: Vec<WidgetProperty> = Vec::new();
    // let mut ui_events: Vec<ComponentEvent> = Vec::new();

    // {
    //     let map = state.widget_map.borrow();
    //     if let Some(widget) = map.get(&comp.type_) {
    //          if let Ok(content) = std::fs::read_to_string(&widget.file_path) {
    //              let raw_svg = content;
                 
    //              // If there are properties, we need to merge them with defaults
    //              // And then render the SVG
    //              let mut current_props = comp.properties.clone();
                 
    //              // Ensure all defined properties exist in the map (fill with defaults if missing)
    //              for prop in &widget.properties {
    //                  if !current_props.contains_key(&prop.id) {
    //                      current_props.insert(prop.id.clone(), prop.default_value.clone());
    //                  }
                     
    //                  // Create UI property
    //                  ui_properties.push(WidgetProperty {
    //                      id: SharedString::from(prop.id.clone()),
    //                      name: SharedString::from(prop.name.clone()),
    //                      r#type: SharedString::from(match prop.property_type {
    //                          WidgetPropertyType::Bool => "bool",
    //                          WidgetPropertyType::Number => "number",
    //                          WidgetPropertyType::String => "string",
    //                          WidgetPropertyType::Color => "color",
    //                      }),
    //                      value: SharedString::from(current_props.get(&prop.id).unwrap().clone()),
    //                      description: SharedString::from(""),
    //                  });
    //              }

    //              // Render SVG with current properties
    //              let rendered_svg = SvgRenderer::render(&raw_svg, &current_props);
                 
    //              // Load the rendered SVG string into an Image
    //              if let Ok(img) = slint::Image::load_from_svg_data(rendered_svg.as_bytes()) {
    //                  svg_content = img;
    //              } else {
    //                  // Fallback to original file if render fails (unlikely)
    //                  if let Ok(img) = slint::Image::load_from_path(std::path::Path::new(&widget.file_path)) {
    //                      svg_content = img;
    //                  }
    //              }
    //          }
    //     }
    // }

    // for evt in &comp.events {
    //      let parts: Vec<&str> = evt.action.split(':').collect();
    //      let action_type = parts.get(0).unwrap_or(&"").to_string();
    //      let target = parts.get(1).unwrap_or(&"").to_string();
    //      let value = parts.get(2).unwrap_or(&"").to_string();

    //      ui_events.push(ComponentEvent {
    //          event_type: SharedString::from(match evt.event_type {
    //              rscada_core::domain::svg::SvgEventType::Click => "click",
    //              rscada_core::domain::svg::SvgEventType::MouseDown => "mousedown",
    //              rscada_core::domain::svg::SvgEventType::MouseUp => "mouseup",
    //              rscada_core::domain::svg::SvgEventType::MouseEnter => "mouseenter",
    //              rscada_core::domain::svg::SvgEventType::MouseLeave => "mouseleave",
    //          }),
    //          action_type: SharedString::from(action_type),
    //          target: SharedString::from(target),
    //          value: SharedString::from(value),
    //      });
    // }

    ComponentItem {
        // id: SharedString::from(comp.id.clone()),
        // r#type: SharedString::from(comp.type_.clone()),
        // x: comp.x as f32,
        // y: comp.y as f32,
        // width: comp.width as f32,
        // height: comp.height as f32,
        // color: parse_color(&comp.color),
        // color_str: SharedString::from(comp.color.clone()),
        // text: SharedString::from(comp.text.clone()),
        // tag_id: SharedString::from(comp.tag_id.map(|u| u.to_string()).unwrap_or_default()),
        // locked: comp.locked,
        // visible: comp.visible,
        // svg_content,
        // properties: ModelRc::new(VecModel::from(ui_properties)),
        // events: ModelRc::new(VecModel::from(ui_events)),
    }
}

// Handler functions
fn handle_open_view_designer(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, view_index: i32) {
    // let pm = state.project_service.lock().unwrap();
    // if let Some(project) = &pm.current_project {
    //     if view_index >= 0 && (view_index as usize) < project.views.len() {
    //         let view = &project.views[view_index as usize];
    //         let components: Vec<Widget> = serde_json::from_str(&view.content).unwrap_or_default();
            
    //         let mut ui_components: Vec<ComponentItem> = Vec::new();
    //         for comp in components {
    //             ui_components.push(convert_to_ui_component(&comp, &state));
    //         }

    //         if let Some(ui) = ui_handle.upgrade() {
    //             let mut device_names: Vec<SharedString> = Vec::new();
    //             device_names.push(SharedString::from("All Devices"));
    //             for device in &project.devices {
    //                 device_names.push(SharedString::from(device.name.clone()));
    //             }
    //             *state.view_tag_device_names.borrow_mut() = device_names.clone();
    //             ui.set_view_tag_device_model(ModelRc::new(VecModel::from(device_names)));
    //             ui.set_current_view_tag_device_index(0);

    //             let mut names: Vec<SharedString> = Vec::new();
    //             let mut ids: Vec<String> = Vec::new();
    //             for device in &project.devices {
    //                 for tag in &device.tags {
    //                     names.push(SharedString::from(format!("{} ({})", tag.name, device.name)));
    //                     ids.push(tag.id.to_string());
    //                 }
    //             }
    //             *state.view_tag_ids.borrow_mut() = ids;
    //             ui.set_view_tag_combo_model(ModelRc::new(VecModel::from(names)));
    //             ui.set_current_editing_view_name(SharedString::from(view.name.clone()));
    //             ui.set_current_components(ModelRc::new(VecModel::from(ui_components)));
    //             ui.set_current_page(10); // Switch to designer view
    //         }
    //     }
    // }
}

fn handle_add_component(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, widget_id: SharedString) {
    // let now = Instant::now();
    // let id_str = widget_id.to_string();
    // let mut is_double_click = false;

    // {
    //     let mut last_click_opt = state.last_click.borrow_mut();
    //     if let Some((last_id, last_time)) = &*last_click_opt {
    //         if last_id == &id_str && now.duration_since(*last_time) < Duration::from_millis(500) {
    //             is_double_click = true;
    //             *last_click_opt = None; // Reset to prevent triple click
    //         } else {
    //             *last_click_opt = Some((id_str.clone(), now));
    //         }
    //     } else {
    //         *last_click_opt = Some((id_str.clone(), now));
    //     }
    // }

    // if !is_double_click {
    //     return;
    // }

    // if let Some(ui) = ui_handle.upgrade() {
    //     let map = state.widget_map.borrow();
    //     // Default values if not found (fallback)
    //     let (mut w, mut h, txt, mut col) = (100.0, 100.0, "", "white");
    //     let mut properties = HashMap::new();
    //     let mut found = false;

    //     if let Some(widget) = map.get(widget_id.as_str()) {
    //         w = widget.default_width;
    //         h = widget.default_height;
    //         col = "white";
            
    //         // Initialize properties with default values
    //         for prop in &widget.properties {
    //             properties.insert(prop.id.clone(), prop.default_value.clone());
    //         }
    //         found = true;
    //     } 
        
    //     if found {
    //          let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //          let new_id = uuid::Uuid::new_v4().to_string();
             
    //          // Create ViewComponent
    //         let comp = Widget {
    //             id: new_id,
    //             type_: widget_id.to_string(),
    //             x: 50.0,
    //             y: 50.0,
    //             width: w,
    //             height: h,
    //             color: col.to_string(),
    //             text: txt.to_string(),
    //             tag_id: None,
    //             locked: false,
    //             visible: true,
    //             properties,
    //             bindings: Vec::new(),
    //             events: Vec::new(),
    //             animations: Vec::new(),
    //         };
            
    //         let item = convert_to_ui_component(&comp, &state);
    //         components.push(item);
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_select_component(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, id: SharedString) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let pm = state.project_service.lock().unwrap();
    //     let components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(item) = components.iter().find(|c| c.id == id) {
    //         ui.set_prop_x(item.x);
    //         ui.set_prop_y(item.y);
    //         ui.set_prop_w(item.width);
    //         ui.set_prop_h(item.height);
    //         ui.set_prop_text(item.text.clone());
    //         ui.set_prop_color(item.color);
    //         ui.set_prop_color_str(item.color_str.clone());

    //         let mut device_idx = 0;
    //         let mut tag_names: Vec<SharedString> = Vec::new();
    //         let mut tag_ids: Vec<String> = Vec::new();
    //         if let Some(project) = &pm.current_project {
    //             if item.tag_id.is_empty() {
    //                 device_idx = 0;
    //                 for device in &project.devices {
    //                     for tag in &device.tags {
    //                         tag_names.push(SharedString::from(format!("{} ({})", tag.name, device.name)));
    //                         tag_ids.push(tag.id.to_string());
    //                     }
    //                 }
    //             } else {
    //                 let mut found_device: Option<usize> = None;
    //                 for (di, device) in project.devices.iter().enumerate() {
    //                     if device.tags.iter().any(|t| t.id.to_string() == item.tag_id.as_str()) {
    //                         found_device = Some(di);
    //                         break;
    //                     }
    //                 }
    //                 if let Some(di) = found_device {
    //                     device_idx = (di as i32) + 1;
    //                     let device = &project.devices[di];
    //                     for tag in &device.tags {
    //                         tag_names.push(SharedString::from(tag.name.clone()));
    //                         tag_ids.push(tag.id.to_string());
    //                     }
    //                 } else {
    //                      // Tag not found in any device, fallback to All Devices
    //                      device_idx = 0;
    //                      for device in &project.devices {
    //                          for tag in &device.tags {
    //                              tag_names.push(SharedString::from(format!("{} ({})", tag.name, device.name)));
    //                              tag_ids.push(tag.id.to_string());
    //                          }
    //                      }
    //                 }
    //             }
    //         }
    //         *state.view_tag_ids.borrow_mut() = tag_ids;
    //         ui.set_view_tag_combo_model(ModelRc::new(VecModel::from(tag_names)));
    //         ui.set_current_view_tag_device_index(device_idx);
    //         let ids = state.view_tag_ids.borrow();
    //         let idx = if item.tag_id.is_empty() {
    //             -1
    //         } else {
    //             ids.iter().position(|x| x == item.tag_id.as_str()).map(|p| p as i32).unwrap_or(-1)
    //         };
    //         ui.set_current_view_tag_index(idx);
    //     }
    // }
}

fn handle_update_component(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, id: SharedString, x: f32, y: f32, w: f32, h: f32, color_str: SharedString, text: SharedString) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(item) = components.iter_mut().find(|c| c.id == id) {
    //         item.x = x;
    //         item.y = y;
    //         item.width = w;
    //         item.height = h;
    //         item.color = parse_color(&color_str);
    //         item.color_str = color_str;
    //         item.text = text;
    //     }
    //     ui.set_current_components(ModelRc::new(VecModel::from(components)));
    // }
}

fn handle_select_tag_for_component(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, index: i32) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let selected_id = ui.get_selected_component_id();
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if index >= 0 {
    //         let ids = state.view_tag_ids.borrow();
    //         if (index as usize) < ids.len() {
    //             let tag_id = &ids[index as usize];
    //             if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
    //                 item.tag_id = SharedString::from(tag_id.clone());
    //             }
    //             ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //         }
    //     } else {
    //         if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
    //             item.tag_id = SharedString::from("");
    //         }
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_select_tag_device_for_component(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, index: i32) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let pm = state.project_service.lock().unwrap();
    //     let mut names: Vec<SharedString> = Vec::new();
    //     let mut ids: Vec<String> = Vec::new();
    //     if let Some(project) = &pm.current_project {
    //         if index <= 0 {
    //             for device in &project.devices {
    //                 for tag in &device.tags {
    //                     names.push(SharedString::from(format!("{} ({})", tag.name, device.name)));
    //                     ids.push(tag.id.to_string());
    //                 }
    //             }
    //         } else {
    //             let di = (index - 1) as usize;
    //             if di < project.devices.len() {
    //                 let device = &project.devices[di];
    //                 for tag in &device.tags {
    //                     names.push(SharedString::from(tag.name.clone()));
    //                     ids.push(tag.id.to_string());
    //                 }
    //             }
    //         }
    //     }
    //     *state.view_tag_ids.borrow_mut() = ids.clone();
    //     ui.set_view_tag_combo_model(ModelRc::new(VecModel::from(names)));

    //     let selected_id = ui.get_selected_component_id();
    //     let comps = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(item) = comps.iter().find(|c| c.id == selected_id) {
    //         let idx = if item.tag_id.is_empty() {
    //             -1
    //         } else {
    //             ids.iter().position(|x| x == item.tag_id.as_str()).map(|p| p as i32).unwrap_or(-1)
    //         };
    //         ui.set_current_view_tag_index(idx);
    //     } else {
    //         ui.set_current_view_tag_index(-1);
    //     }
    // }
}

fn handle_save_current_view(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let view_name = ui.get_current_editing_view_name();
    //     let components = ui.get_current_components().iter().collect::<Vec<_>>();
        
    //     let mut domain_components: Vec<Widget> = Vec::new();
    //     for comp in components {
    //         domain_components.push(Widget {
    //             id: comp.id.to_string(),
    //             type_: comp.r#type.to_string(),
    //             x: comp.x as f64,
    //             y: comp.y as f64,
    //             width: comp.width as f64,
    //             height: comp.height as f64,
    //             color: comp.color_str.to_string(),
    //             text: comp.text.to_string(),
    //             tag_id: if comp.tag_id.is_empty() { None } else { uuid::Uuid::parse_str(comp.tag_id.as_str()).ok() },
    //             locked: comp.locked,
    //             visible: comp.visible,
    //             properties: {
    //                 let mut props = HashMap::new();
    //                 for p in comp.properties.iter() {
    //                     props.insert(p.id.to_string(), p.value.to_string());
    //                 }
    //                 props
    //             },
    //             bindings: Vec::new(),
    //             events: {
    //                 let mut events = Vec::new();
    //                 for e in comp.events.iter() {
    //                      let et = match e.event_type.as_str() {
    //                          "click" => rscada_core::domain::svg::SvgEventType::Click,
    //                          "mousedown" => rscada_core::domain::svg::SvgEventType::MouseDown,
    //                          "mouseup" => rscada_core::domain::svg::SvgEventType::MouseUp,
    //                          "mouseenter" => rscada_core::domain::svg::SvgEventType::MouseEnter,
    //                          "mouseleave" => rscada_core::domain::svg::SvgEventType::MouseLeave,
    //                          _ => continue,
    //                      };
    //                      let action = format!("{}:{}:{}", e.action_type, e.target, e.value);
    //                      events.push(rscada_core::domain::svg::SvgEvent {
    //                          event_type: et,
    //                          action,
    //                      });
    //                 }
    //                 events
    //             },
    //             animations: Vec::new(),
    //         });
    //     }
        
    //     let json_content = serde_json::to_string(&domain_components).unwrap_or("[]".to_string());
        
    //     let mut pm = state.project_service.lock().unwrap();
    //     if let Some(project) = &mut pm.current_project {
    //         if let Some(view) = project.views.iter_mut().find(|v| v.name == view_name.as_str()) {
    //             view.content = json_content;
    //             ui.set_status_text(SharedString::from("View saved"));
    //         }
    //     }
    // }
}

fn handle_update_widget_property(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, id: SharedString, prop_id: SharedString, value: SharedString) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(item) = components.iter_mut().find(|c| c.id == id) {
    //         let mut current_props: Vec<WidgetProperty> = item.properties.iter().collect();
    //         let mut prop_map = HashMap::new();
            
    //         // Update the property value
    //         for p in &mut current_props {
    //             if p.id == prop_id {
    //                 p.value = value.clone();
    //             }
    //             prop_map.insert(p.id.to_string(), p.value.to_string());
    //         }
    //         item.properties = ModelRc::new(VecModel::from(current_props));

    //         // Re-render SVG
    //         let map = state.widget_map.borrow();
    //         if let Some(widget) = map.get(item.r#type.as_str()) {
    //             if let Ok(raw_svg) = std::fs::read_to_string(&widget.file_path) {
    //                 // Ensure all defaults are present for rendering
    //                 for prop in &widget.properties {
    //                     if !prop_map.contains_key(&prop.id) {
    //                         prop_map.insert(prop.id.clone(), prop.default_value.clone());
    //                     }
    //                 }
                    
    //                 let rendered_svg = SvgRenderer::render(&raw_svg, &prop_map);
    //                 if let Ok(img) = slint::Image::load_from_svg_data(rendered_svg.as_bytes()) {
    //                     item.svg_content = img;
    //                 }
    //             }
    //         }
    //     }
    //     ui.set_current_components(ModelRc::new(VecModel::from(components)));
    // }
}

fn handle_move_layer_up(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, index: i32) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     if index > 0 {
    //         let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //         let i = index as usize;
    //         if i < components.len() {
    //             let item = components.remove(i);
    //             components.insert(i - 1, item);
    //             ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //         }
    //     }
    // }
}

fn handle_move_layer_down(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, index: i32) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     let i = index as usize;
    //     if components.len() >= 2 && i < components.len() - 1 {
    //         let item = components.remove(i);
    //         components.insert(i + 1, item);
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_bring_layer_to_front(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, index: i32) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     let i = index as usize;
    //     if i < components.len() {
    //         let item = components.remove(i);
    //         components.push(item);
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_send_layer_to_back(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, index: i32) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     let i = index as usize;
    //     if i < components.len() {
    //         let item = components.remove(i);
    //         components.insert(0, item);
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_toggle_layer_lock(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, index: i32) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     let i = index as usize;
    //     if i < components.len() {
    //         if let Some(item) = components.get_mut(i) {
    //             item.locked = !item.locked;
    //         }
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_toggle_layer_visible(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, index: i32) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     let i = index as usize;
    //     if i < components.len() {
    //         if let Some(item) = components.get_mut(i) {
    //             item.visible = !item.visible;
    //         }
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_duplicate_component(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, id: SharedString) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(orig) = components.iter().find(|c| c.id == id).cloned() {
    //         let new_id = uuid::Uuid::new_v4().to_string();
    //         let mut dup = orig;
    //         dup.id = SharedString::from(new_id);
    //         dup.x = dup.x + 10.0;
    //         dup.y = dup.y + 10.0;
    //         components.push(dup);
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_align_center_h(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let selected_id = ui.get_selected_component_id();
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
    //         item.x = (800.0 - item.width) / 2.0;
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_update_event(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, id: SharedString, event_type: SharedString, action_type: SharedString, target: SharedString, value: SharedString) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(item) = components.iter_mut().find(|c| c.id == id) {
    //         let mut current_events: Vec<ComponentEvent> = item.events.iter().collect();
            
    //         // Find existing event with same type, or add new
    //         if let Some(evt) = current_events.iter_mut().find(|e| e.event_type == event_type) {
    //             evt.action_type = action_type;
    //             evt.target = target;
    //             evt.value = value;
    //         } else {
    //             current_events.push(ComponentEvent {
    //                 event_type,
    //                 action_type,
    //                 target,
    //                 value,
    //             });
    //         }
    //         item.events = ModelRc::new(VecModel::from(current_events));
    //     }
    //     ui.set_current_components(ModelRc::new(VecModel::from(components)));
    // }
}

fn handle_align_center_v(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let selected_id = ui.get_selected_component_id();
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
    //         item.y = (600.0 - item.height) / 2.0;
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_align_left(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let selected_id = ui.get_selected_component_id();
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
    //         item.x = 0.0;
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_align_right(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let selected_id = ui.get_selected_component_id();
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
    //         item.x = 800.0 - item.width;
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_align_top(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let selected_id = ui.get_selected_component_id();
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
    //         item.y = 0.0;
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_align_bottom(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let selected_id = ui.get_selected_component_id();
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     if let Some(item) = components.iter_mut().find(|c| c.id == selected_id) {
    //         item.y = 600.0 - item.height;
    //         ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     }
    // }
}

fn handle_delete_component(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, id: SharedString) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     let mut components = ui.get_current_components().iter().collect::<Vec<_>>();
    //     components.retain(|c| c.id != id);
    //     ui.set_current_components(ModelRc::new(VecModel::from(components)));
    //     let selected = ui.get_selected_component_id();
    //     if selected == id {
    //         ui.set_selected_component_id(SharedString::from(""));
    //         ui.set_current_view_tag_index(-1);
    //     }
    // }
}

fn handle_new_project(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // let mut pm = state.project_service.lock().unwrap();
    // pm.new_project();
    // if let Some(ui) = ui_handle.upgrade() {
    //     if let Some(project) = &pm.current_project {
    //         ui.set_has_project(true);
    //         ui.set_project_name(SharedString::from(project.name.clone()));
    //         ui.set_project_description(SharedString::from(project.description.clone().unwrap_or_default()));
    //         ui.set_auth_require_login(project.auth_policy.require_login);
    //         ui.set_auth_auto_login_user(SharedString::from(project.auth_policy.auto_login_user.clone().unwrap_or_default()));
    //         ui.set_auth_session_timeout(project.auth_policy.session_timeout as i32);
    //         ui.set_status_text(SharedString::from("New project created"));
    //         update_device_list(&ui, &project);
    //         update_tag_list(&ui, &project, "");
    //             update_view_list(&ui, &project);
    //         update_alarm_list(&ui, &project);
    //         update_user_list(&ui, &project);
    //         update_total_tag_count(&ui, &project);
    //         ui.set_current_page(0); // Go to Dashboard
    //     }
    // }
}

fn handle_open_project(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
    //     let path_str = path.to_string_lossy().to_string();
    //     let mut pm = state.project_service.lock().unwrap();
    //     match pm.load_project(&path_str) {
    //         Ok(_) => {
    //             if let Some(ui) = ui_handle.upgrade() {
    //                 if let Some(project) = &pm.current_project {
    //                     ui.set_has_project(true);
    //                     ui.set_project_name(SharedString::from(project.name.clone()));
    //                     ui.set_project_description(SharedString::from(project.description.clone().unwrap_or_default()));
    //                     ui.set_auth_require_login(project.auth_policy.require_login);
    //                     ui.set_auth_auto_login_user(SharedString::from(project.auth_policy.auto_login_user.clone().unwrap_or_default()));
    //                     ui.set_auth_session_timeout(project.auth_policy.session_timeout as i32);
    //                     let msg = format!("{} {}", state.i18n_service.t("status.loaded"), path_str);
    //                     ui.set_status_text(SharedString::from(msg));
    //                     update_device_list(&ui, &project);
    //                     update_tag_list(&ui, &project, "");
    //                     update_view_list(&ui, &project);
    //                     update_alarm_list(&ui, &project);
    //                     update_user_list(&ui, &project);
    //                     update_total_tag_count(&ui, &project);
    //                     ui.set_current_page(0); // Go to Dashboard
    //                 }
    //             }
    //         },
    //         Err(e) => {
    //             if let Some(ui) = ui_handle.upgrade() {
    //                 let msg = format!("{} {}", state.i18n_service.t("status.load_error"), e);
    //                 ui.set_status_text(SharedString::from(msg));
    //             }
    //         }
    //     }
    // }
}

fn handle_save_project(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // let current_path = {
    //     let pm = state.project_service.lock().unwrap();
    //     pm.current_path.clone()
    // };

    // let path_opt = if let Some(p) = current_path {
    //     Some(p)
    // } else {
    //     rfd::FileDialog::new().add_filter("JSON", &["json"]).save_file().map(|p| p.to_string_lossy().to_string())
    // };

    // if let Some(path) = path_opt {
    //     let mut pm = state.project_service.lock().unwrap();
    //     match pm.save_project(&path) {
    //         Ok(_) => {
    //             if let Some(ui) = ui_handle.upgrade() {
    //                 ui.set_status_text(SharedString::from(state.i18n_service.t("status.saved")));
    //             }
    //         },
    //         Err(e) => {
    //             if let Some(ui) = ui_handle.upgrade() {
    //                 let msg = format!("{} {}", state.i18n_service.t("status.save_error"), e);
    //                 ui.set_status_text(SharedString::from(msg));
    //             }
    //         }
    //     }
    // }
}

fn handle_publish_project(_state: Rc<AppState>, _ui_handle: slint::Weak<MainWindow>) {
    // Implementation for publishing
}

fn handle_run_project(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // let path = state.last_published_path.borrow().clone();
    
    // if let Some(path_str) = path {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         let msg = format!("{} {}", state.i18n_service.t("status.running"), path_str);
    //         ui.set_status_text(SharedString::from(msg));
    //     }

    //     let exe_name = if cfg!(target_os = "windows") { "rscada-runtime.exe" } else { "rscada-runtime" };
    //     let mut runtime_path = std::env::current_exe().unwrap_or_default().parent().unwrap_or(std::path::Path::new(".")).join(exe_name);
        
    //     if !runtime_path.exists() {
    //         let cwd = std::env::current_dir().unwrap_or_default();
    //         let p = cwd.join("target").join("debug").join(exe_name);
    //         if p.exists() {
    //             runtime_path = p;
    //         }
    //     }

    //     if runtime_path.exists() {
    //         match std::process::Command::new(runtime_path)
    //         .arg(&path_str)
    //         .spawn() {
    //             Ok(_) => {
    //                 if let Some(ui) = ui_handle.upgrade() {
    //                     ui.set_status_text(SharedString::from(state.i18n_service.t("status.runtime_started")));
    //                 }
    //             },
    //             Err(e) => {
    //                 if let Some(ui) = ui_handle.upgrade() {
    //                     ui.set_status_text(SharedString::from(format!("Failed to start runtime: {}", e)));
    //                 }
    //             }
    //         }
    //     } else {
    //         if let Some(ui) = ui_handle.upgrade() {
    //             ui.set_status_text(SharedString::from("Runtime executable not found"));
    //         }
    //     }
    // } else {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         ui.set_status_text(SharedString::from("Please publish project first"));
    //     }
    // }
}

fn handle_add_device(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // let mut pm = state.project_service.lock().unwrap();
    // if let Some(_) = pm.add_device("New Device".to_string()) {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         if let Some(project) = &pm.current_project {
    //             update_device_list(&ui, project);
    //             ui.set_status_text(SharedString::from("Device added"));
    //         }
    //     }
    // } else {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         ui.set_status_text(SharedString::from("No project open"));
    //     }
    // }
}

fn handle_update_device(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, id: SharedString, name: SharedString, desc: SharedString, proto_index: i32, enabled: bool) {
    // let mut pm = state.project_service.lock().unwrap();
    // let description = if desc.is_empty() { None } else { Some(desc.to_string()) };
    // if let Some(_) = pm.update_device_full_by_id(id.to_string(), name.to_string(), description, proto_index, enabled) {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         if let Some(project) = &pm.current_project {
    //             update_device_list(&ui, project);
    //             ui.set_status_text(SharedString::from("Device updated"));
    //         }
    //     }
    // }
}

fn handle_delete_device(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, id: SharedString) {
    // let mut pm = state.project_service.lock().unwrap();
    // if let Some(_) = pm.delete_device_by_id(id.to_string()) {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         if let Some(project) = &pm.current_project {
    //             update_device_list(&ui, project);
    //             update_alarm_list(&ui, project);
    //             update_total_tag_count(&ui, project);
    //             ui.set_status_text(SharedString::from("Device deleted"));
    //         }
    //     }
    // }
}

fn handle_get_device_tags(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, device_id: SharedString) {
    // let pm = state.project_service.lock().unwrap();
    // if let Some(project) = &pm.current_project {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         update_tag_list(&ui, project, &device_id);
    //     }
    // }
}
/* 
fn handle_add_tag(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, device_id: SharedString, info: TagInfo) {
    // if !device_id.is_empty() {
    //     let mut pm = state.project_service.lock().unwrap();
        
    //     let data_type = match info.data_type_index {
    //         0 => DataType::Boolean,
    //         1 => DataType::Int16,
    //         2 => DataType::UInt16,
    //         3 => DataType::Int32,
    //         4 => DataType::UInt32,
    //         5 => DataType::Float32,
    //         6 => DataType::Float64,
    //         7 => DataType::String,
    //         _ => DataType::Boolean,
    //     };
    //     let access_mode = match info.access_mode_index {
    //         0 => AccessMode::ReadOnly,
    //         1 => AccessMode::WriteOnly,
    //         2 => AccessMode::ReadWrite,
    //         _ => AccessMode::ReadWrite,
    //     };
    //     let scaling = if info.has_scaling {
    //         Some(Scaling {
    //             raw_min: info.raw_min.parse().unwrap_or(0.0),
    //             raw_max: info.raw_max.parse().unwrap_or(100.0),
    //             eng_min: info.eng_min.parse().unwrap_or(0.0),
    //             eng_max: info.eng_max.parse().unwrap_or(100.0),
    //         })
    //     } else {
    //         None
    //     };

    //     if let Some(_) = pm.add_tag_by_device_id(
    //         device_id.to_string(),
    //         info.name.to_string(), 
    //         info.address.to_string(),
    //         data_type,
    //         access_mode,
    //         Some(info.description.to_string()),
    //         scaling
    //     ) {
    //         if let Some(ui) = ui_handle.upgrade() {
    //             if let Some(project) = &pm.current_project {
    //                 update_tag_list(&ui, project, &device_id);
    //                 update_total_tag_count(&ui, project);
    //                 ui.set_status_text(SharedString::from("Tag added"));
    //             }
    //         }
    //     }
    // } else {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         ui.set_status_text(SharedString::from("Please select a device first"));
    //     }
    // }
}

fn handle_update_tag(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, device_id: SharedString, info: TagInfo) {
    // if !device_id.is_empty() {
    //     let mut pm = state.project_service.lock().unwrap();
        
    //     let data_type = match info.data_type_index {
    //         0 => DataType::Boolean,
    //         1 => DataType::Int16,
    //         2 => DataType::UInt16,
    //         3 => DataType::Int32,
    //         4 => DataType::UInt32,
    //         5 => DataType::Float32,
    //         6 => DataType::Float64,
    //         7 => DataType::String,
    //         _ => DataType::Boolean,
    //     };
    //     let access_mode = match info.access_mode_index {
    //         0 => AccessMode::ReadOnly,
    //         1 => AccessMode::WriteOnly,
    //         2 => AccessMode::ReadWrite,
    //         _ => AccessMode::ReadWrite,
    //     };
    //     let scaling = if info.has_scaling {
    //         Some(Scaling {
    //             raw_min: info.raw_min.parse().unwrap_or(0.0),
    //             raw_max: info.raw_max.parse().unwrap_or(100.0),
    //             eng_min: info.eng_min.parse().unwrap_or(0.0),
    //             eng_max: info.eng_max.parse().unwrap_or(100.0),
    //         })
    //     } else {
    //         None
    //     };

    //     if let Some(_) = pm.update_tag_by_device_id(
    //         device_id.to_string(),
    //         info.id.to_string(),
    //         info.name.to_string(), 
    //         info.address.to_string(),
    //         data_type,
    //         access_mode,
    //         Some(info.description.to_string()),
    //         scaling
    //     ) {
    //         if let Some(ui) = ui_handle.upgrade() {
    //             if let Some(project) = &pm.current_project {
    //                 update_tag_list(&ui, project, &device_id);
    //                 ui.set_status_text(SharedString::from("Tag updated"));
    //             }
    //         }
    //     }
    // }
}
*/
fn handle_delete_tag(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, device_id: SharedString, tag_id: SharedString) {
    // if !device_id.is_empty() {
    //     let mut pm = state.project_service.lock().unwrap();
    //     if let Some(_) = pm.delete_tag_by_device_id(device_id.to_string(), tag_id.to_string()) {
    //         if let Some(ui) = ui_handle.upgrade() {
    //             if let Some(project) = &pm.current_project {
    //                 update_tag_list(&ui, project, &device_id);
    //                 update_total_tag_count(&ui, project);
    //                 ui.set_status_text(SharedString::from("Tag deleted"));
    //             }
    //         }
    //     }
    // }
}

fn handle_select_device_for_alarms(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, index: i32) {
    // let pm = state.project_service.lock().unwrap();
    // if let Some(project) = &pm.current_project {
    //     let mut tag_names: Vec<SharedString> = Vec::new();
    //     if index >= 0 && (index as usize) < project.devices.len() {
    //         let device = &project.devices[index as usize];
    //         for tag in &device.tags {
    //             tag_names.push(SharedString::from(tag.name.clone()));
    //         }
    //     }
    //     if let Some(ui) = ui_handle.upgrade() {
    //         ui.set_alarm_tag_combo_model(ModelRc::new(VecModel::from(tag_names)));
    //     }
    // }
}

fn handle_add_view(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, name: SharedString) {
    // let mut pm = state.project_service.lock().unwrap();
    // if let Some(_) = pm.add_view(name.to_string()) {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         if let Some(project) = &pm.current_project {
    //             update_view_list(&ui, project);
    //             ui.set_status_text(SharedString::from("View added"));
    //         }
    //     }
    // }
}

fn handle_add_alarm(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, device_index: i32, tag_index: i32, name: SharedString, level_str: SharedString, cond_str: SharedString, threshold_str: SharedString) {
    // if device_index >= 0 && tag_index >= 0 {
    //     let level = match level_str.as_str() {
    //         "warning" => AlarmLevel::Warning,
    //         "critical" => AlarmLevel::Critical,
    //         _ => AlarmLevel::Info,
    //     };
    //     let val = threshold_str.parse::<f64>().unwrap_or(0.0);
    //     let condition = match cond_str.as_str() {
    //         "HighHigh" => AlarmCondition::HighHigh(val),
    //         "High" => AlarmCondition::High(val),
    //         "Low" => AlarmCondition::Low(val),
    //         "LowLow" => AlarmCondition::LowLow(val),
    //         "Equal" => AlarmCondition::Equal(val),
    //         "NotEqual" => AlarmCondition::NotEqual(val),
    //         "True" => AlarmCondition::True,
    //         "False" => AlarmCondition::False,
    //         "Change" => AlarmCondition::Change,
    //         _ => AlarmCondition::Change,
    //     };
        
    //     let mut pm = state.project_service.lock().unwrap();
    //     if let Some(_) = pm.add_alarm_rule(device_index as usize, tag_index as usize, name.to_string(), level, condition) {
    //         if let Some(ui) = ui_handle.upgrade() {
    //             if let Some(project) = &pm.current_project {
    //                 update_alarm_list(&ui, project);
    //                 ui.set_status_text(SharedString::from("Alarm added"));
    //             }
    //         }
    //     }
    // }
}

fn handle_add_user(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, username: SharedString, password: SharedString, role_str: SharedString) {
    // let role = match role_str.as_str() {
    //     "Admin" => Role::Admin,
    //     "Engineer" => Role::Engineer,
    //     "Supervisor" => Role::Supervisor,
    //     _ => Role::Operator,
    // };
    // let mut pm = state.project_service.lock().unwrap();
    // if let Some(_) = pm.add_user(username.to_string(), password.to_string(), role) {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         if let Some(project) = &pm.current_project {
    //             update_user_list(&ui, project);
    //             ui.set_status_text(SharedString::from("User added"));
    //         }
    //     }
    // }
}

fn handle_update_user(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, id: SharedString, username: SharedString, password: SharedString, role_str: SharedString) {
    // let role = match role_str.as_str() {
    //     "Admin" => Role::Admin,
    //     "Engineer" => Role::Engineer,
    //     "Supervisor" => Role::Supervisor,
    //     _ => Role::Operator,
    // };
    // let mut pm = state.project_service.lock().unwrap();
    // if let Some(_) = pm.update_user(id.to_string(), username.to_string(), password.to_string(), role) {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         if let Some(project) = &pm.current_project {
    //             update_user_list(&ui, project);
    //             ui.set_status_text(SharedString::from("User updated"));
    //         }
    //     }
    // }
}

fn handle_undo(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     ui.set_status_text(SharedString::from("Undo not implemented yet"));
    // }
}

fn handle_redo(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     ui.set_status_text(SharedString::from("Redo not implemented yet"));
    // }
}

fn handle_show_about(_state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>) {
    // if let Some(ui) = ui_handle.upgrade() {
    //     ui.set_status_text(SharedString::from("RScada Editor v0.1.0"));
    // }
}

fn handle_update_project_info(state: Rc<AppState>, ui_handle: slint::Weak<MainWindow>, name: SharedString, description: SharedString, require_login: bool, auto_login_user: SharedString, session_timeout_str: SharedString) {
    // let mut pm = state.project_service.lock().unwrap();
    // let auto_user_str = auto_login_user.to_string();
    // let auto_user = if auto_user_str.is_empty() { None } else { Some(auto_user_str) };
    // let timeout = session_timeout_str.parse::<u32>().unwrap_or(60);
    // pm.update_project_info(name.to_string(), description.to_string(), require_login, auto_user, timeout);
    // if let Some(ui) = ui_handle.upgrade() {
    //     if let Some(project) = &pm.current_project {
    //          ui.set_project_name(SharedString::from(project.name.clone()));
    //          ui.set_project_description(SharedString::from(project.description.clone().unwrap_or_default()));
    //          ui.set_auth_require_login(project.auth_policy.require_login);
    //          ui.set_auth_auto_login_user(SharedString::from(project.auth_policy.auto_login_user.clone().unwrap_or_default()));
    //          ui.set_auth_session_timeout(project.auth_policy.session_timeout as i32);
    //          ui.set_status_text(SharedString::from("Project info updated"));
    //     }
    // }
}
/* 
fn flatten_categories(
    cats: &[rscada_core::domain::widget::ToolCategory], 
    widget_map: &mut HashMap<String, DomainToolWidget>,
    parent_path: &str,
    i18n: &I18nService
) -> Vec<ToolCategory> {
    // let mut result = Vec::new();
    
    // for cat in cats {
    //     let key = format!("tool.category.{}", cat.name);
    //     let translated = i18n.t(&key);
    //     let display_name_segment = if translated == key {
    //         cat.name.clone()
    //     } else {
    //         translated
    //     };

    //     let display_name = if parent_path.is_empty() {
    //         display_name_segment.clone()
    //     } else {
    //         format!("{}/{}", parent_path, display_name_segment)
    //     };
        
    //     let mut widgets: Vec<ToolWidget> = Vec::new();
    //     for w in &cat.widgets {
    //         widget_map.insert(w.id.clone(), w.clone());
    //         let image = slint::Image::load_from_path(std::path::Path::new(&w.file_path)).unwrap_or_default();
    //         widgets.push(ToolWidget {
    //             id: SharedString::from(w.id.clone()),
    //             name: SharedString::from(w.name.clone()),
    //             category: SharedString::from(w.category.clone()),
    //             image,
    //         });
    //     }
        
    //     if !widgets.is_empty() {
    //          result.push(ToolCategory {
    //             name: SharedString::from(display_name.clone()),
    //             widgets: ModelRc::new(VecModel::from(widgets)),
    //         });
    //     }
        
    //     let sub_result = flatten_categories(&cat.sub_categories, widget_map, &display_name, i18n);
    //     result.extend(sub_result);
    // }
    
    // result
}
    */

pub fn init(ui: &MainWindow, service: ProjectService, widget_repo: Arc<dyn WidgetRepo>, i18n_service: Arc<I18nService>) {
    let state = Rc::new(AppState::new(service, widget_repo, i18n_service.clone()));
    
    // I18n Global Callbacks
    {
        let i18n = ui.global::<I18n>();
        let i18n_service = state.i18n_service.clone();
        i18n.on_t(move |key, _| {
             SharedString::from(i18n_service.t(key.as_str()))
        });
        
        let i18n = ui.global::<I18n>();
        let i18n_service = state.i18n_service.clone();
        let ui_handle = ui.as_weak();
        let state_for_locale = state.clone();
        i18n.on_set_locale(move |locale_str| {
            if let Ok(locale) = locale_str.parse() {
                if let Err(e) = i18n_service.set_locale(locale) {
                    tracing::error!("Failed to set locale: {}", e);
                } else {
                     if let Some(ui) = ui_handle.upgrade() {
                         let i18n = ui.global::<I18n>();
                         i18n.set_locale_version(i18n.get_locale_version() + 1);

                        //  let mut map = state_for_locale.widget_map.borrow_mut();
                        //  if let Ok(categories) = state_for_locale.widget_repo.load_all() {
                        //      let tool_categories = flatten_categories(&categories, &mut map, "", &i18n_service);
                        //      ui.set_tool_categories(ModelRc::new(VecModel::from(tool_categories)));
                        //  }
                     }
                }
            }
        });
    }

    // Load Tools
    {
        // let mut map = state.widget_map.borrow_mut();
        // if let Ok(categories) = state.widget_repo.load_all() {
        //     let tool_categories = flatten_categories(&categories, &mut map, "", &state.i18n_service);
        //     ui.set_tool_categories(ModelRc::new(VecModel::from(tool_categories)));
        // }
    }

    // Initialize protocol combo model
    {
        // let protocols = vec![
        //     SharedString::from("Simulation"),
        //     SharedString::from("ModbusTcp"),
        //     SharedString::from("ModbusRtu"),
        // ];
        // ui.set_device_protocol_model(ModelRc::new(VecModel::from(protocols)));
    }

    // Open View Designer
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_open_view_designer(move |index| handle_open_view_designer(state.clone(), ui_handle.clone(), index));
    }

    // Add Component
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_add_component(move |comp_type| handle_add_component(state.clone(), ui_handle.clone(), comp_type));
    }

    // Select Component
    {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_select_component(move |id| handle_select_component(state.clone(), ui_handle.clone(), id));
    }

    // Update Component
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_update_component(move |id, x, y, w, h, color, text| handle_update_component(state.clone(), ui_handle.clone(), id, x, y, w, h, color, text));
    }

    // Update Widget Property
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_update_widget_property(move |id, prop_id, val| handle_update_widget_property(state.clone(), ui_handle.clone(), id, prop_id, val));
    }

    // Update Event
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_update_event(move |id, type_, action, target, value| handle_update_event(state.clone(), ui_handle.clone(), id, type_, action, target, value));
    }

    // Select Tag for Component
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_select_tag_for_component(move |index| handle_select_tag_for_component(state.clone(), ui_handle.clone(), index));
    }

    // Select Tag Device for Component
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_select_tag_device_for_component(move |index| handle_select_tag_device_for_component(state.clone(), ui_handle.clone(), index));
    }

    // Save View 
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_save_current_view(move || handle_save_current_view(state.clone(), ui_handle.clone()));
    }

    // Layer Management
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_move_layer_up(move |index| handle_move_layer_up(state.clone(), ui_handle.clone(), index));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_move_layer_down(move |index| handle_move_layer_down(state.clone(), ui_handle.clone(), index));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_bring_layer_to_front(move |index| handle_bring_layer_to_front(state.clone(), ui_handle.clone(), index));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_send_layer_to_back(move |index| handle_send_layer_to_back(state.clone(), ui_handle.clone(), index));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_toggle_layer_lock(move |index| handle_toggle_layer_lock(state.clone(), ui_handle.clone(), index));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_toggle_layer_visible(move |index| handle_toggle_layer_visible(state.clone(), ui_handle.clone(), index));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_duplicate_component(move |id| handle_duplicate_component(state.clone(), ui_handle.clone(), id));
    }

    // Alignment
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_align_center_h(move || handle_align_center_h(state.clone(), ui_handle.clone()));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_align_center_v(move || handle_align_center_v(state.clone(), ui_handle.clone()));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_align_left(move || handle_align_left(state.clone(), ui_handle.clone()));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_align_right(move || handle_align_right(state.clone(), ui_handle.clone()));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_align_top(move || handle_align_top(state.clone(), ui_handle.clone()));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_align_bottom(move || handle_align_bottom(state.clone(), ui_handle.clone()));
    }

    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_delete_component(move |id| handle_delete_component(state.clone(), ui_handle.clone(), id));
    }

    // New Project
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_new_project(move || handle_new_project(state.clone(), ui_handle.clone()));
    }

    // Open Project
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_open_project(move || handle_open_project(state.clone(), ui_handle.clone()));
    }

    // Save Project
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_save_project(move || handle_save_project(state.clone(), ui_handle.clone()));
    }

    // Publish Project
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_publish_project(move || handle_publish_project(state.clone(), ui_handle.clone()));
    }

    // Run Project
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_run_project(move || handle_run_project(state.clone(), ui_handle.clone()));
    }

    // Add Device
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_add_device(move || handle_add_device(state.clone(), ui_handle.clone()));
    }

    // Update Device
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_update_device(move |id, name, desc, proto, enabled| handle_update_device(state.clone(), ui_handle.clone(), id, name, desc, proto, enabled));
    }
    
    // Delete Device
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_delete_device(move |id| handle_delete_device(state.clone(), ui_handle.clone(), id));
    }

    // Select Device for editing
    // No backend handler needed for request_device_details as info is now in DeviceInfo


    // Get Device Tags
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_get_device_tags(move |id| handle_get_device_tags(state.clone(), ui_handle.clone(), id));
    }

    // Add Tag
    {
        // let state = state.clone();
        // let ui_handle = ui.as_weak();
        // ui.on_add_tag(move |device_id, info| handle_add_tag(state.clone(), ui_handle.clone(), device_id, info));
    }

    // // Update Tag
    // {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_update_tag(move |device_id, info| handle_update_tag(state.clone(), ui_handle.clone(), device_id, info));
    // }

    // // Delete Tag
    // {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_delete_tag(move |device_id, id| handle_delete_tag(state.clone(), ui_handle.clone(), device_id, id));
    // }

    // // Select Device for Alarms
    // {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_select_device_for_alarms(move |index| handle_select_device_for_alarms(state.clone(), ui_handle.clone(), index));
    // }

    // // Add View
    // {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_add_view(move |name| handle_add_view(state.clone(), ui_handle.clone(), name));
    // }

    // // Add Alarm
    // {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_add_alarm(move |device_index, tag_index, name, level, cond, thresh| handle_add_alarm(state.clone(), ui_handle.clone(), device_index, tag_index, name, level, cond, thresh));
    // }

    // // Add User
    // {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_add_user(move |username, password, role| handle_add_user(state.clone(), ui_handle.clone(), username, password, role));
    // }

    // // Update User
    // {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_update_user(move |id, username, password, role| handle_update_user(state.clone(), ui_handle.clone(), id, username, password, role));
    // }

    // // Undo/Redo/About
    // {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_undo(move || handle_undo(state.clone(), ui_handle.clone()));
    // }
    // {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_redo(move || handle_redo(state.clone(), ui_handle.clone()));
    // }
    // {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_show_about(move || handle_show_about(state.clone(), ui_handle.clone()));
    // }

    // // Update Project Info
    // {
    //     let state = state.clone();
    //     let ui_handle = ui.as_weak();
    //     ui.on_update_project_info(move |name, desc, req_login, auto_user, timeout| handle_update_project_info(state.clone(), ui_handle.clone(), name, desc, req_login, auto_user, timeout));
    // }
}
