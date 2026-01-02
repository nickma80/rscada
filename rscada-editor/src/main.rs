mod application {
    pub mod project_service;
}

mod presentation {
    pub mod view_model;
}

use std::sync::{Arc, Mutex};
use crate::application::project_service::ProjectService;
use rscada_core::infra::project_repo_fs::ProjectRepoFS;
use rscada_core::repo::project_repo::ProjectRepo;
use slint::ComponentHandle;

slint::include_modules!();

#[tokio::main]
async fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;

    // Initialize Service Layer
    let repo: Arc<Mutex<dyn ProjectRepo>> = Arc::new(Mutex::new(ProjectRepoFS {}));
    let project_service = ProjectService::new(repo);

    // Initialize Presentation Layer (ViewModel)
    presentation::view_model::init(&ui, project_service);

    ui.run()
}
