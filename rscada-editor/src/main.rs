mod application {
    pub mod project_service;
}

// UI 初始化逻辑直接在 main.rs 中处理

use std::env;
use dotenv::dotenv;
use std::sync::{Arc, Mutex};
use crate::application::project_service::ProjectService;
use rscada_core::infra::project_repo_fs::ProjectRepoFS;
use rscada_core::repo::project_repo::ProjectRepo;
use rscada_core::infra::widget_repo_fs::WidgetRepoFs;
use rscada_core::repo::widget_repo::WidgetRepo;
use rscada_core::domain::i18n::I18nService;
use rscada_core::infra::language_repo_fs::LanguageRepoFs;
use slint::ComponentHandle;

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

    // I18n 全局桥接
    {
        let i18n = ui.global::<crate::I18n>();
        let service = i18n_service.clone();
        i18n.on_t(move |key, _| {
            slint::SharedString::from(service.t(key.as_str()))
        });

        let i18n = ui.global::<crate::I18n>();
        let service = i18n_service.clone();
        let ui_handle = ui.as_weak();
        i18n.on_set_locale(move |locale_str| {
            let locale = match locale_str.as_str() {
                "zh-CN" | "zh" | "中文" | "简体中文" => rscada_core::domain::i18n::Locale::ZhCN,
                "en-US" | "en" | "English" | "英文" => rscada_core::domain::i18n::Locale::EnUS,
                _ => match locale_str.parse() {
                    Ok(l) => l,
                    Err(_) => rscada_core::domain::i18n::Locale::ZhCN,
                }
            };

            if let Err(e) = service.set_locale(locale) {
                tracing::error!("Failed to set locale: {}", e);
            } else if let Some(ui) = ui_handle.upgrade() {
                let i18n = ui.global::<crate::I18n>();
                i18n.set_locale_version(i18n.get_locale_version() + 1);
            }
        });
    }

    ui.run()
}
