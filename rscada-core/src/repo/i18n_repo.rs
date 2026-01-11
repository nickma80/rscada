
use crate::domain::i18n::Locale;
use std::collections::HashMap;
use std::sync::RwLock;
use crate::error::CoreError;

pub trait LanguageRepo: Send + Sync {
    fn load_bundle(&self, locale: &Locale) -> Result<HashMap<String, String>, CoreError>;
}
