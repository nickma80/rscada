use std::rc::Rc;
use slint::{Weak, ComponentHandle};
use crate::MainWindow;
use crate::presentation::view_model::AppState;
use crate::presentation::handlers::project_handler::update_ui_with_project;

pub fn init(state: Rc<AppState>, ui: Weak<MainWindow>) {
    if let Some(ui) = ui.upgrade() {
        // Add Device
        let state_for_add = state.clone();
        let ui_for_add = ui.as_weak();
        ui.on_request_add_device(move |name, protocol, ip, port, enabled| {
             let mut pm = state_for_add.project_service.lock().unwrap();
             if let Some(_) = pm.add_device_with_details(name.to_string(), protocol.to_string(), ip.to_string(), port.to_string(), enabled) {
                 if let Some(ui) = ui_for_add.upgrade() {
                    if let Some(project) = &pm.current_project {
                        let path = pm.current_path.clone().unwrap_or_default();
                        update_ui_with_project(&ui, project, &path);
                    }
                 }
             }
        });

        // Update Device
        let state_for_update = state.clone();
        let ui_for_update = ui.as_weak();
        ui.on_request_update_device(move |id, name, protocol, ip, port, enabled| {
            let mut pm = state_for_update.project_service.lock().unwrap();
            if let Some(_) = pm.update_device_with_details(id.to_string(), name.to_string(), protocol.to_string(), ip.to_string(), port.to_string(), enabled) {
                if let Some(ui) = ui_for_update.upgrade() {
                    if let Some(project) = &pm.current_project {
                        let path = pm.current_path.clone().unwrap_or_default();
                        update_ui_with_project(&ui, project, &path);
                    }
                }
            }
        });

        // Delete Device
        let state_for_delete = state.clone();
        let ui_for_delete = ui.as_weak();
        ui.on_request_delete_device(move |id| {
            let mut pm = state_for_delete.project_service.lock().unwrap();
            if let Some(_) = pm.delete_device_by_id(id.to_string()) {
                if let Some(ui) = ui_for_delete.upgrade() {
                    if let Some(project) = &pm.current_project {
                        let path = pm.current_path.clone().unwrap_or_default();
                        update_ui_with_project(&ui, project, &path);
                    }
                }
            }
        });
    }
}
