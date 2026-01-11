pub mod application;
pub mod presentation;

// UI 初始化逻辑直接在 main.rs 中处理

use std::env;
use dotenv::dotenv;
use std::sync::{Arc, Mutex};
use crate::application::project_service::ProjectService;
use rscada_core::infra::project_repo_fs::ProjectRepoFS;
use rscada_core::repo::project_repo::ProjectRepo;
use rscada_core::infra::widget_repo_fs::WidgetRepoFs;
use rscada_core::repo::widget_repo::WidgetRepo;
use rscada_core::repo::i18n_service::I18nService;
use rscada_core::infra::language_repo_fs::LanguageRepoFs;
use slint::ComponentHandle;
use crate::presentation::view_model::{AppState, ViewModel};

slint::include_modules!();

#[tokio::main]
async fn main() -> Result<(), slint::PlatformError> {
    dotenv().ok();
    let ui = MainWindow::new()?;

    // Initialize Service Layer
    let repo: Arc<Mutex<dyn ProjectRepo>> = Arc::new(Mutex::new(ProjectRepoFS {}));
    let project_service = ProjectService::new(repo);

    let svg_path = env::var("SVG_WIDGETS_PATH").unwrap_or_else(|_| "svg-widgets".to_string());
    let widget_repo: Arc<dyn WidgetRepo> = Arc::new(WidgetRepoFs::new(svg_path));

    let mut i18n_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/i18n");
    if !i18n_path.exists() {
        i18n_path = std::path::PathBuf::from("assets/i18n");
    }
    let lang_repo = Box::new(LanguageRepoFs::new(i18n_path));
    let i18n_service = Arc::new(I18nService::new(lang_repo));
    // Load default locale
    if let Err(e) = i18n_service.set_locale(rscada_core::domain::i18n::Locale::default()) {
        tracing::error!("Failed to load default locale: {}", e);
    }

    // Initialize View Model
    let app_state = AppState::new(project_service, widget_repo, i18n_service);
    let view_model = ViewModel::new(app_state);
    view_model.init(&ui);

    ui.run()
}
