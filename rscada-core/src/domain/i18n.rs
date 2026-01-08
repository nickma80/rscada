use std::collections::HashMap;
use std::sync::RwLock;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Locale {
    #[serde(rename = "en-US")]
    EnUS,
    #[serde(rename = "zh-CN")]
    ZhCN,
}

impl Default for Locale {
    fn default() -> Self {
        Locale::ZhCN
    }
}

impl ToString for Locale {
    fn to_string(&self) -> String {
        match self {
            Locale::EnUS => "en-US".to_string(),
            Locale::ZhCN => "zh-CN".to_string(),
        }
    }
}

impl std::str::FromStr for Locale {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "en-US" | "en" => Ok(Locale::EnUS),
            "zh-CN" | "zh" => Ok(Locale::ZhCN),
            _ => Err(format!("Invalid locale: {}", s)),
        }
    }
}

pub trait LanguageRepo: Send + Sync {
    fn load_bundle(&self, locale: &Locale) -> Result<HashMap<String, String>, CoreError>;
}

pub struct I18nService {
    current_locale: RwLock<Locale>,
    bundles: RwLock<HashMap<Locale, HashMap<String, String>>>,
    repo: Box<dyn LanguageRepo>,
}

impl I18nService {
    pub fn new(repo: Box<dyn LanguageRepo>) -> Self {
        Self {
            current_locale: RwLock::new(Locale::default()),
            bundles: RwLock::new(HashMap::new()),
            repo,
        }
    }

    pub fn set_locale(&self, locale: Locale) -> Result<(), CoreError> {
        {
            let mut current = self.current_locale.write().unwrap();
            *current = locale.clone();
        }
        
        // Load if not exists
        let needs_load = {
            let bundles = self.bundles.read().unwrap();
            !bundles.contains_key(&locale)
        };

        if needs_load {
            let bundle = self.repo.load_bundle(&locale)?;
            let mut bundles = self.bundles.write().unwrap();
            bundles.insert(locale, bundle);
        }

        Ok(())
    }

    pub fn get_locale(&self) -> Locale {
        self.current_locale.read().unwrap().clone()
    }

    pub fn t(&self, key: &str) -> String {
        let locale = self.current_locale.read().unwrap();
        let bundles = self.bundles.read().unwrap();
        
        if let Some(bundle) = bundles.get(&*locale) {
            if let Some(val) = bundle.get(key) {
                return val.clone();
            }
        }
        
        // Fallback logic could go here (e.g. check default locale or return key)
        // For now, return key if not found
        key.to_string()
    }

    pub fn t_args(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut template = self.t(key);
        for (k, v) in args {
            let placeholder = format!("{{{}}}", k);
            template = template.replace(&placeholder, v);
        }
        template
    }
}
