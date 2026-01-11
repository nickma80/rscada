use std::rc::Rc;
use slint::{ComponentHandle, Weak};
use crate::MainWindow;
use crate::presentation::view_model::AppState;

pub fn init(state: Rc<AppState>, ui: Weak<MainWindow>) {
    if let Some(ui) = ui.upgrade() {
        // on_t
        let i18n = ui.global::<crate::I18n>();
        let service = state.i18n_service.clone();
        i18n.on_t(move |key, _| {
            slint::SharedString::from(service.t(key.as_str()))
        });

        // on_set_locale
        let i18n = ui.global::<crate::I18n>();
        let service = state.i18n_service.clone();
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
}
