use std::rc::Rc;
use slint::{Weak, ComponentHandle};
use crate::MainWindow;
use crate::presentation::view_model::AppState;
use crate::presentation::handlers::project_handler::update_ui_with_project;

pub fn init(state: Rc<AppState>, ui: Weak<MainWindow>) {
    if let Some(ui) = ui.upgrade() {
        // Add Tag
        let state_for_add = state.clone();
        let ui_for_add = ui.as_weak();
        ui.on_request_add_tag(move |name, device, address, type_str, access| {
             let mut pm = state_for_add.project_service.lock().unwrap();
             pm.add_tag_with_details(name.to_string(), device.to_string(), address.to_string(), type_str.to_string(), access.to_string());
             if let Some(ui) = ui_for_add.upgrade() {
                if let Some(project) = &pm.current_project {
                    let path = pm.current_path.clone().unwrap_or_default();
                    update_ui_with_project(&ui, project, &path);
                }
             }
        });

        // Update Tag
        let state_for_update = state.clone();
        let ui_for_update = ui.as_weak();
        ui.on_request_update_tag(move |id, name, device, address, type_str, access| {
            let mut pm = state_for_update.project_service.lock().unwrap();
            pm.update_tag_with_details(id.to_string(), name.to_string(), device.to_string(), address.to_string(), type_str.to_string(), access.to_string());
            if let Some(ui) = ui_for_update.upgrade() {
                if let Some(project) = &pm.current_project {
                    let path = pm.current_path.clone().unwrap_or_default();
                    update_ui_with_project(&ui, project, &path);
                }
            }
        });

        // Delete Tag
        let state_for_delete = state.clone();
        let ui_for_delete = ui.as_weak();
        ui.on_request_delete_tag(move |id| {
            let mut pm = state_for_delete.project_service.lock().unwrap();
            pm.delete_tag_by_id(id.to_string());
            if let Some(ui) = ui_for_delete.upgrade() {
                if let Some(project) = &pm.current_project {
                    let path = pm.current_path.clone().unwrap_or_default();
                    update_ui_with_project(&ui, project, &path);
                }
            }
        });
    }
}
