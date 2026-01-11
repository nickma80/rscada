use std::rc::Rc;
use slint::{ComponentHandle, Weak};
use crate::MainWindow;
use crate::presentation::view_model::AppState;

pub fn init(_state: Rc<AppState>, ui: Weak<MainWindow>) {
    if let Some(ui) = ui.upgrade() {
        let utils = ui.global::<crate::Utils>();
        utils.on_contains(|text, search| {
            if search.is_empty() {
                return true;
            }
            text.as_str().to_lowercase().contains(&search.as_str().to_lowercase())
        });
    }
}
