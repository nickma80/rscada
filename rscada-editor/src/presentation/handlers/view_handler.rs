use std::rc::Rc;
use slint::Weak;
use crate::MainWindow;
use crate::presentation::view_model::AppState;

pub fn init(_state: Rc<AppState>, ui: Weak<MainWindow>) {
   if let Some(ui) = ui.upgrade() {
       ui.on_open_view_designer(|_index| {
           println!("Open View Designer not implemented yet");
       });
   }
}
