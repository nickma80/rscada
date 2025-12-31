pub mod infra;
pub mod app;
pub mod engine;

use engine::RuntimeEngine;
use rscada_core::domain::project::Project;
use std::path::Path;
use tokio::fs;
use tracing::{info, warn, error};
use std::sync::Arc;
use slint::{ModelRc, VecModel, SharedString, ComponentHandle, StandardListViewItem, Model};
use rscada_core::domain::acquisition::Value;
use rscada_core::repo::project_repo::ProjectRepo;
use rscada_core::infra::project_repo_fs::ProjectRepoFS;

slint::include_modules!();

fn parse_color(color: &str) -> slint::Color {
    match color {
        "red" => slint::Color::from_rgb_u8(255, 0, 0),
        "green" => slint::Color::from_rgb_u8(0, 255, 0),
        "blue" => slint::Color::from_rgb_u8(0, 0, 255),
        "white" => slint::Color::from_rgb_u8(255, 255, 255),
        "black" => slint::Color::from_rgb_u8(0, 0, 0),
        "gray" => slint::Color::from_rgb_u8(128, 128, 128),
        _ => {
            if color.starts_with("#") {
                let hex = color.trim_start_matches('#');
                if let Ok(c) = u32::from_str_radix(hex, 16) {
                     return slint::Color::from_argb_encoded(0xFF000000 | c);
                }
            }
            slint::Color::from_rgb_u8(128, 128, 128)
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Initialize Logger
    infra::logging::init_tracing();
    info!("RScada Runtime starting...");

    // 0. Parse Args and Set Working Directory
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        let path = Path::new(&args[1]);
        if path.exists() && path.is_dir() {
            std::env::set_current_dir(path)?;
            info!("Working directory set to: {:?}", path);
        }
    }

    // 2. Load project using ProjectRepoFS
    // Determine project file path
    let mut project_path = "project.json".to_string();
    if args.len() > 1 {
        let arg_path = Path::new(&args[1]);
        if arg_path.is_file() {
            project_path = args[1].clone();
        } else if arg_path.is_dir() {
            project_path = arg_path.join("project.json").to_string_lossy().to_string();
        }
    }

    info!("Loading project from: {}", project_path);
    let repo = ProjectRepoFS {};
    let project = match repo.load(&project_path) {
        Ok(p) => p,
        Err(e) => {
             error!("Failed to load project from {}: {}", project_path, e);
             let ui = RuntimeWindow::new()?;
             ui.set_status_text(SharedString::from(format!("Failed to load project: {}", e)));
             ui.run()?;
             return Ok(());
        }
    };

    info!("Loaded project: {}", project.name);

    // 3. Initialize Global DB (Skip for now as we are file-based, or maybe we need it for history?)
    // For now we assume no complex DB requirement for runtime unless specified.
    // infra::database::DatabaseClient::init(&final_config).await?;
    // info!("Database connected.");

    // Ensure Admin Exists (Skip or Mock?)
    // app::auth::AuthService::ensure_admin_exists().await?;

    // Init UI
    let ui = RuntimeWindow::new()?;
    let ui_handle = ui.as_weak();
    
    ui.set_project_name(SharedString::from(project.name.clone()));
    ui.set_status_text("Running".into());

    // Setup Auth
    app::auth::AuthService::init(project.users.clone());
    let auth_policy = project.auth_policy.clone();
    {
        let ui_handle = ui.as_weak();
        ui.on_login(move |username, password| {
             let u = username.to_string();
             let p = password.to_string();
             let ui_weak = ui_handle.clone();
             
             tokio::spawn(async move {
                 match app::auth::AuthService::login(&u, &p).await {
                     Ok(user) => {
                         let _ = slint::invoke_from_event_loop(move || {
                             if let Some(ui) = ui_weak.upgrade() {
                                 ui.set_login_visible(false);
                                 ui.set_status_text(SharedString::from(format!("Logged in as {}", user.username)));
                                 ui.set_login_error("".into());
                             }
                         });
                     },
                     Err(e) => {
                         let _ = slint::invoke_from_event_loop(move || {
                             if let Some(ui) = ui_weak.upgrade() {
                                 ui.set_login_error(SharedString::from(e.to_string()));
                             }
                         });
                     }
                 }
             });
        });
    }

    if auth_policy.require_login {
        ui.set_login_visible(true);
    }

    // Load first scene
    if let Some(scene) = project.scenes.first() {
        let components: Vec<rscada_core::domain::scene::ViewComponent> = serde_json::from_str(&scene.content).unwrap_or_default();
        let mut ui_components = Vec::new();
        for comp in components {
            ui_components.push(ViewComponentItem {
                id: SharedString::from(comp.id),
                r#type: SharedString::from(comp.type_),
                x: comp.x as f32,
                y: comp.y as f32,
                width: comp.width as f32,
                height: comp.height as f32,
                color: parse_color(&comp.color),
                color_str: SharedString::from(comp.color),
                text: SharedString::from(comp.text),
                tag_id: SharedString::from(comp.tag_id.unwrap_or_default()),
                locked: comp.locked,
                visible: comp.visible,
                value_num: 0.0,
                state_bool: false,
            });
        }
        ui.set_view_items(ModelRc::new(VecModel::from(ui_components)));
    }

    // Load Devices List
    let mut device_rows = Vec::new();
    // Keep a copy of project devices for selection handling
    let project_devices = Arc::new(project.devices.clone());
    
    for device in &project.devices {
        let row_data = vec![
            StandardListViewItem::from(SharedString::from(device.name.clone())),
        ];
        device_rows.push(ModelRc::new(VecModel::from(row_data)));
    }
    ui.set_device_rows(ModelRc::new(VecModel::from(device_rows)));

    // Handle Device Selection
    {
        let ui_handle = ui.as_weak();
        let devices = project_devices.clone();
        ui.on_select_device(move |index| {
            if let Some(ui) = ui_handle.upgrade() {
                if index >= 0 && (index as usize) < devices.len() {
                    let device = &devices[index as usize];
                    ui.set_selected_device_name(SharedString::from(device.name.clone()));
                    ui.set_selected_device_protocol(SharedString::from(format!("{:?}", device.protocol)));
                    ui.set_selected_device_status(SharedString::from(if device.enabled { "Enabled" } else { "Disabled" }));
                    
                    // Populate Tags
                    let mut tag_rows = Vec::new();
                    for tag in &device.tags {
                        let row_data = vec![
                            StandardListViewItem::from(SharedString::from(tag.name.clone())),
                            StandardListViewItem::from(SharedString::from(tag.address.clone())),
                            StandardListViewItem::from(SharedString::from("-")), // Value
                            StandardListViewItem::from(SharedString::from("Good")), // Quality
                            StandardListViewItem::from(SharedString::from("-")), // Timestamp
                        ];
                        tag_rows.push(ModelRc::new(VecModel::from(row_data)));
                    }
                    ui.set_selected_device_tags(ModelRc::new(VecModel::from(tag_rows)));
                } else {
                    ui.set_selected_device_name("".into());
                    ui.set_selected_device_protocol("".into());
                    ui.set_selected_device_status("".into());
                    ui.set_selected_device_tags(ModelRc::new(VecModel::from(Vec::new())));
                }
            }
        });
    }

    // Load Alarms List
    let mut alarm_rows = Vec::new();
    for alarm in &project.alarm_rules {
        let row_data = vec![
            StandardListViewItem::from(SharedString::from(alarm.name.clone())),
            StandardListViewItem::from(SharedString::from(format!("{:?}", alarm.level))),
            StandardListViewItem::from(SharedString::from(alarm.message.clone())),
            StandardListViewItem::from(SharedString::from(if alarm.enabled { "Enabled" } else { "Disabled" })),
        ];
        alarm_rows.push(ModelRc::new(VecModel::from(row_data)));
    }
    ui.set_alarm_rows(ModelRc::new(VecModel::from(alarm_rows)));

    // 4. Start Engine
    let mut engine = RuntimeEngine::new();
    engine.load_project(project);
    engine.init_drivers().await;
    
    let engine = Arc::new(engine);
    let engine_clone = engine.clone();
    let devices_for_update = project_devices.clone();

    tokio::spawn(async move {
        engine_clone.start(move |device_id, values| {
             let ui_handle = ui_handle.clone();
             let devices = devices_for_update.clone();
             let _ = slint::invoke_from_event_loop(move || {
                 if let Some(ui) = ui_handle.upgrade() {
                     // Check if this device is selected
                     let selected_idx = ui.get_selected_device_index();
                     let mut update_tags = false;
                     if selected_idx >= 0 && (selected_idx as usize) < devices.len() {
                         let selected_device = &devices[selected_idx as usize];
                         if selected_device.id == device_id {
                             update_tags = true;
                         }
                     }

                     let mut view_items: Vec<ViewComponentItem> = ui.get_view_items().iter().collect();
                     let mut view_changed = false;
                     
                     // Get current tag rows if we need to update them
                     let mut tag_rows: Vec<ModelRc<StandardListViewItem>> = if update_tags {
                        ui.get_selected_device_tags().iter().collect()
                     } else {
                        Vec::new()
                     };

                     for (tag, tv) in &values {
                         // Update View Components
                         let tag_id_str = tag.id.to_string();
                         let val_display = match &tv.value {
                             Value::Bool(b) => b.to_string(),
                             Value::Int64(i) => i.to_string(),
                             Value::UInt64(u) => u.to_string(),
                             Value::Float64(f) => format!("{:.2}", f),
                             Value::String(s) => s.clone(),
                             Value::Null => "null".to_string(),
                         };

                         for item in view_items.iter_mut() {
                             if item.tag_id == tag_id_str.as_str() {
                                 view_changed = true;
                                 item.text = SharedString::from(val_display.clone());
                                
                                // Update state/value for animation
                                match tv.value {
                                    Value::Bool(b) => {
                                        item.state_bool = b;
                                        item.value_num = if b { 100.0 } else { 0.0 };
                                        item.color = if b {
                                            slint::Color::from_rgb_u8(0, 255, 0)
                                        } else {
                                            slint::Color::from_rgb_u8(128, 128, 128)
                                        };
                                    },
                                    Value::Int64(i) => {
                                        item.value_num = i as f32;
                                        item.state_bool = i > 0;
                                    },
                                    Value::UInt64(u) => {
                                        item.value_num = u as f32;
                                        item.state_bool = u > 0;
                                    },
                                    Value::Float64(f) => {
                                        item.value_num = f as f32;
                                        item.state_bool = f > 0.0;
                                    },
                                    _ => {}
                                }
                            }
                        }

                        // Update Tag List if this device is selected
                        if update_tags {
                            // First pass just to verify we can find things? 
                            // Actually we do the update in the second pass block below.
                            // So this block inside the loop is redundant if we do it later.
                            // But wait, the previous code had logic here.
                            // Let's remove the unused loop/logic here to avoid warnings and confusion.
                        }
                     }
                     
                     // Second pass for tag updates to avoid borrow issues
                     if update_tags {
                         for (tag, tv) in &values {
                             let val_display = match &tv.value {
                                 Value::Bool(b) => b.to_string(),
                                 Value::Int64(i) => i.to_string(),
                                 Value::UInt64(u) => u.to_string(),
                                 Value::Float64(f) => format!("{:.2}", f),
                                 Value::String(s) => s.clone(),
                                 Value::Null => "null".to_string(),
                             };
                             
                             for i in 0..tag_rows.len() {
                                 let row_model = &tag_rows[i];
                                 let row_vec: Vec<StandardListViewItem> = row_model.iter().collect();
                                 if row_vec[0].text == tag.name.as_str() {
                                     let mut new_row = row_vec.clone();
                                     new_row[2] = StandardListViewItem::from(SharedString::from(val_display.clone()));
                                     new_row[3] = StandardListViewItem::from(SharedString::from(format!("{:?}", tv.quality)));
                                     new_row[4] = StandardListViewItem::from(SharedString::from(tv.timestamp.format("%H:%M:%S").to_string()));
                                     tag_rows[i] = ModelRc::new(VecModel::from(new_row));
                                     break; 
                                 }
                             }
                         }
                         ui.set_selected_device_tags(ModelRc::new(VecModel::from(tag_rows)));
                     }
                     
                     if view_changed {
                         ui.set_view_items(ModelRc::new(VecModel::from(view_items)));
                     }
                 }
             });
        }).await;
    });
    
    ui.run()?;
    info!("RScada Runtime stopping...");

    Ok(())
}
