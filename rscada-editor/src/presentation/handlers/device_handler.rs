use std::rc::Rc;
use slint::SharedString;
use crate::MainWindow;
use crate::presentation::view_model::AppState;

pub fn handle_add_device(_state: Rc<AppState>, _ui_handle: slint::Weak<MainWindow>) {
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
pub fn handle_update_device(_state: Rc<AppState>, _ui_handle: slint::Weak<MainWindow>, _id: SharedString, _name: SharedString, _desc: SharedString, _proto_index: i32, _enabled: bool) {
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

pub fn handle_delete_device(_state: Rc<AppState>, _ui_handle: slint::Weak<MainWindow>, _id: SharedString) {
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

pub fn handle_get_device_tags(_state: Rc<AppState>, _ui_handle: slint::Weak<MainWindow>, _device_id: SharedString) {
    // let pm = state.project_service.lock().unwrap();
    // if let Some(project) = &pm.current_project {
    //     if let Some(ui) = ui_handle.upgrade() {
    //         update_tag_list(&ui, project, &device_id);
    //     }
    // }
}
