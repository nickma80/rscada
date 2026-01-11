pub mod infra;
pub mod app;
pub mod engine;

use engine::{RuntimeEngine, RuntimeCommand};
// use rscada_core::domain::project::Project; // Unused
use std::path::Path;
// use tokio::fs; // Unused
use tracing::{info, error}; // Removed warn
use std::sync::Arc;
use slint::{ModelRc, VecModel, SharedString, ComponentHandle, StandardListViewItem, Model};
use rscada_core::domain::acquisition::Value;
use rscada_core::repo::project_repo::ProjectRepo;
use rscada_core::infra::project_repo_fs::ProjectRepoFS;
use rscada_core::repo::i18n_service::I18nService;
use rscada_core::infra::language_repo_fs::LanguageRepoFs;
use rscada_core::infra::svg_renderer::SvgRenderer;
use rscada_core::domain::svg::SvgEventType;
use std::collections::HashMap;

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

    // Init I18n
    let mut i18n_path = Path::new("assets/i18n").to_path_buf();
    
    let i18n_repo = Box::new(LanguageRepoFs::new(i18n_path));
    let i18n_service = Arc::new(I18nService::new(i18n_repo));
    
    // Default locale
    let _ = i18n_service.set_locale("zh-CN".parse().unwrap());

    // 2. Load project using ProjectRepoFS
    // Determine project file path
    // let mut project_path = "project.json".to_string();
    // if args.len() > 1 {
    //     let arg_path = Path::new(&args[1]);
    //     if arg_path.is_file() {
    //         project_path = args[1].clone();
    //     } else if arg_path.is_dir() {
    //         project_path = arg_path.join("project.json").to_string_lossy().to_string();
    //     }
    // }

    // info!("Loading project from: {}", project_path);
    // let repo = ProjectRepoFS {};
    // let project = match repo.load(&project_path) {
    //     Ok(p) => p,
    //     Err(e) => {
    //          error!("Failed to load project from {}: {}", project_path, e);
    //          let ui = MainWindow::new()?;
    //          ui.set_status_text(SharedString::from(format!("Failed to load project: {}", e)));
    //          ui.run()?;
    //          return Ok(());
    //     }
    // };

    // info!("Loaded project: {}", project.name);
    // // 3. Initialize Global DB based on StorageConfig
    // let storage_cfg = project
    //     .storage_config
    //     .clone()
    //     .unwrap_or(rscada_core::domain::storage::StorageConfig::Embedded { file_path: ":memory:".to_string() });
    // let _db = infra::database::DatabaseClient::init(&storage_cfg).await?;
    // info!("Database connected.");

    // Init UI
    let ui = MainWindow::new()?;
    let ui_handle = ui.as_weak();
    
    

    

    // Setup Auth
    {
        let ui_handle = ui.as_weak();
        ui.on_login(move || {
            let ui_weak = ui_handle.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_current_page(SharedString::from("hmi"));
                }
            });
        });
        let ui_handle = ui.as_weak();
        ui.on_navigate(move |page| {
            let p = page.to_string();
            let ui_weak = ui_handle.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_current_page(SharedString::from(p));
                }
            });
        });
        let ui_handle = ui.as_weak();
        ui.on_logout(move || {
            let ui_weak = ui_handle.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_current_page(SharedString::from("login"));
                }
            });
        });
    }

    

    

    

    

    // 4. Start Engine
    let mut engine = RuntimeEngine::new();
    // engine.init_drivers().await;
    
    let engine = Arc::new(engine);
    let engine_clone = engine.clone();
    

    tokio::spawn(async move {
        engine_clone.start(move |_device_id, _values| {
             let ui_handle = ui_handle.clone();
             
             let _ = slint::invoke_from_event_loop(move || {
                 if let Some(ui) = ui_handle.upgrade() {
                     // Update View Components
                    //  let mut view_items: Vec<ViewComponentItem> = ui.get_view_items().iter().collect();
                    //  let mut view_changed = false;
                     
                    //  for (tag, tv) in values {
                    //      let tag_id_str = tag.id.to_string();
                    //      let val_display = match &tv.value {
                    //          Value::Bool(b) => b.to_string(),
                    //          Value::Int64(i) => i.to_string(),
                    //          Value::UInt64(u) => u.to_string(),
                    //          Value::Float64(f) => format!("{:.2}", f),
                    //          Value::String(s) => s.clone(),
                    //          Value::Null => "null".to_string(),
                    //      };

                    //      for item in view_items.iter_mut() {
                    //          if item.tag_id == tag_id_str.as_str() {
                    //              view_changed = true;
                    //              item.text = SharedString::from(val_display.clone());
                                
                    //             // Update state/value for animation
                    //             match tv.value {
                    //                 Value::Bool(b) => {
                    //                     item.state_bool = b;
                    //                     item.value_num = if b { 100.0 } else { 0.0 };
                    //                     item.color = if b {
                    //                         slint::Color::from_rgb_u8(0, 255, 0)
                    //                     } else {
                    //                         slint::Color::from_rgb_u8(128, 128, 128)
                    //                     };
                    //                 },
                    //                 Value::Int64(i) => {
                    //                     item.value_num = i as f32;
                    //                     item.state_bool = i > 0;
                    //                 },
                    //                 Value::UInt64(u) => {
                    //                     item.value_num = u as f32;
                    //                     item.state_bool = u > 0;
                    //                 },
                    //                 Value::Float64(f) => {
                    //                     item.value_num = f as f32;
                    //                     item.state_bool = f > 0.0;
                    //                 },
                    //                 _ => {}
                    //             }
                    //         }
                        // }

                        // Apply new bindings
                        // if let Some(bindings) = bindings_map.get(&tag_id_str) {
                        //     for (widget_id, prop) in bindings {
                        //         if let Some(item) = view_items.iter_mut().find(|i| i.id == widget_id.as_str()) {
                        //             view_changed = true;
                        //             match prop.as_str() {
                        //                 "visible" => {
                        //                     item.visible = tv.value.as_f64().unwrap_or(0.0) > 0.0;
                        //                 },
                        //                 "text" => {
                        //                     item.text = SharedString::from(val_display.clone());
                        //                 },
                        //                 "color" => {
                        //                     // Basic color mapping
                        //                     if let Value::String(s) = &tv.value {
                        //                         item.color = parse_color(s);
                        //                     } else if let Some(f) = tv.value.as_f64() {
                        //                         // 0 -> Red, >0 -> Green
                        //                         if f > 0.0 {
                        //                             item.color = slint::Color::from_rgb_u8(0, 255, 0);
                        //                         } else {
                        //                             item.color = slint::Color::from_rgb_u8(255, 0, 0);
                        //                         }
                        //                     }
                        //                 },
                        //                 _ => {}
                        //             }
                        //         }
                        //     }
                        // }
                     // }
                     
                     // if view_changed {
                     //     ui.set_view_items(ModelRc::new(VecModel::from(view_items)));
                     // }
                 }
             });
        }, tokio::sync::mpsc::channel::<RuntimeCommand>(1).1).await;
    });
    
    // mock data
    // 初始化显示登录页面
    ui.set_current_page("login".into());
    
    // 登录按钮逻辑
    let ui_handle = ui.as_weak();
    ui.on_login(move || {
        let ui = ui_handle.unwrap();
        ui.set_current_page("hmi".into());
    });
    
    // 导航逻辑
    let ui_handle = ui.as_weak();
    ui.on_navigate(move |page| {
        let ui = ui_handle.unwrap();
        ui.set_current_page(page);
    });
    
    // 退出登录
    let ui_handle = ui.as_weak();
    ui.on_logout(move || {
        let ui = ui_handle.unwrap();
        ui.set_current_page("login".into());
    });
    
    // 初始化设备数据
    let devices = std::rc::Rc::new(slint::VecModel::<DeviceItem>::from(vec![
        DeviceItem {
            name: "PLC_Main_Line".into(),
            ip: "192.168.1.10".into(),
            status: "online".into(),
            device_type: "Siemens S7-1500".into(),
            ping: "12ms".into(),
        },
        DeviceItem {
            name: "Remote_IO_Box_1".into(),
            ip: "192.168.1.11".into(),
            status: "online".into(),
            device_type: "Wago IO".into(),
            ping: "15ms".into(),
        },
        DeviceItem {
            name: "Energy_Meter_Gateway".into(),
            ip: "192.168.1.20".into(),
            status: "offline".into(),
            device_type: "Modbus Gateway".into(),
            ping: "Timeout".into(),
        },
        DeviceItem {
            name: "Robot_Controller_A".into(),
            ip: "192.168.1.30".into(),
            status: "online".into(),
            device_type: "Fanuc".into(),
            ping: "5ms".into(),
        },
        DeviceItem {
            name: "Robot_Controller_A1".into(),
            ip: "192.168.1.30".into(),
            status: "online".into(),
            device_type: "Fanuc".into(),
            ping: "5ms".into(),
        },
        DeviceItem {
            name: "Robot_Controller_A2".into(),
            ip: "192.168.1.30".into(),
            status: "online".into(),
            device_type: "Fanuc".into(),
            ping: "5ms".into(),
        },
        DeviceItem {
            name: "Robot_Controller_A3".into(),
            ip: "192.168.1.30".into(),
            status: "online".into(),
            device_type: "Fanuc".into(),
            ping: "5ms".into(),
        },
        DeviceItem {
            name: "Robot_Controller_A4".into(),
            ip: "192.168.1.30".into(),
            status: "online".into(),
            device_type: "Fanuc".into(),
            ping: "5ms".into(),
        },
        // DeviceItem {
        //     name: "Robot_Controller_A5".into(),
        //     ip: "192.168.1.30".into(),
        //     status: "online".into(),
        //     device_type: "Fanuc".into(),
        //     ping: "5ms".into(),
        // },
    ]));
    ui.set_devices(devices.into());
    
    // 初始化报警数据
    let alarms = std::rc::Rc::new(slint::VecModel::<AlarmItem>::from(vec![
        AlarmItem {
            time: "2023-10-24 14:32:05".into(),
            level: "critical".into(),
            tag: "Tank_Level_High".into(),
            message: "Mixing Tank Level > 90%".into(),
            status: "active".into(),
        },
        AlarmItem {
            time: "2023-10-24 14:30:12".into(),
            level: "warning".into(),
            tag: "Temp_Warn".into(),
            message: "Core Temperature deviation > 5%".into(),
            status: "ack".into(),
        },
        AlarmItem {
            time: "2023-10-24 12:15:00".into(),
            level: "info".into(),
            tag: "System".into(),
            message: "User Operator_01 login".into(),
            status: "cleared".into(),
        },
        AlarmItem {
            time: "2023-10-24 10:00:22".into(),
            level: "critical".into(),
            tag: "Pump_Fail".into(),
            message: "Feed Pump A Overload".into(),
            status: "cleared".into(),
        },
    ]));
    ui.set_alarms(alarms.into());
    
    // 初始化配方列表
    let recipes = std::rc::Rc::new(slint::VecModel::<RecipeItem>::from(vec![
        RecipeItem {
            name: "Product_Type_A".into(),
            is_active: true,
        },
        RecipeItem {
            name: "Product_Type_B".into(),
            is_active: false,
        },
        RecipeItem {
            name: "Cleaning_Cycle_C".into(),
            is_active: false,
        },
        RecipeItem {
            name: "Maintenance_Mode".into(),
            is_active: false,
        },
    ]));
    ui.set_recipes(recipes.into());
    
    // 初始化配方参数
    let recipe_params = std::rc::Rc::new(slint::VecModel::<RecipeParam>::from(vec![
        RecipeParam {
            label: "Mixer Speed".into(),
            value: 1200.0,
            unit: "RPM".into(),
        },
        RecipeParam {
            label: "Target Temp".into(),
            value: 85.0,
            unit: "°C".into(),
        },
        RecipeParam {
            label: "Fill Level".into(),
            value: 2500.0,
            unit: "L".into(),
        },
        RecipeParam {
            label: "Duration".into(),
            value: 45.0,
            unit: "min".into(),
        },
    ]));
    ui.set_recipe_params(recipe_params.into());
    
    // 时钟更新
    let ui_handle = ui.as_weak();
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(1), move || {
        if let Some(ui) = ui_handle.upgrade() {
            let now = chrono::Local::now();
            ui.set_current_time(now.format("%H:%M:%S").to_string().into());
            ui.set_current_date(now.format("%Y-%m-%d").to_string().into());
        }
    });
    
    ui.run()?;
    info!("RScada Runtime stopping...");

    Ok(())
}
