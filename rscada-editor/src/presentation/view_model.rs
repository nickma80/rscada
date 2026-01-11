use std::time::Instant;
use std::rc::Rc;
use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use slint::{SharedString, ComponentHandle};
use crate::MainWindow;
use crate::application::project_service::ProjectService;
use rscada_core::domain::widget::ToolWidget as DomainToolWidget;
use rscada_core::repo::widget_repo::WidgetRepo;
use rscada_core::repo::i18n_service::I18nService;
use crate::presentation::handlers;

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

pub struct ViewModel {
    pub state: Rc<AppState>,
}

impl ViewModel {
    pub fn new(state: AppState) -> Self {
        Self {
            state: Rc::new(state),
        }
    }

    pub fn init(&self, ui: &MainWindow) {
        handlers::i18n_handler::init(self.state.clone(), ui.as_weak());
        handlers::utils_handler::init(self.state.clone(), ui.as_weak());
        handlers::project_handler::init(self.state.clone(), ui.as_weak());
        handlers::device_handler::init(self.state.clone(), ui.as_weak());
        handlers::tag_handler::init(self.state.clone(), ui.as_weak());
        handlers::view_handler::init(self.state.clone(), ui.as_weak());
    }
}
