use std::collections::HashMap;
use std::path::PathBuf;
use crate::domain::i18n::Locale;
use crate::repo::i18n_repo::LanguageRepo;
use crate::error::Result;

pub struct LanguageRepoFs {
    root_path: PathBuf,
}

impl LanguageRepoFs {
    pub fn new(root_path: PathBuf) -> Self {
        Self {
            root_path,
        }
    }

    fn load_file(&self, filename: &str) -> HashMap<String, String> {
        let path = self.root_path.join(filename);
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                match serde_json::from_str::<HashMap<String, String>>(&content) {
                    Ok(map) => return map,
                    Err(e) => {
                        tracing::error!("Failed to parse language file {:?}: {}", path, e);
                    }
                }
            } else {
                 tracing::error!("Failed to read language file {:?}", path);
            }
        } else {
             tracing::warn!("Language file not found: {:?}", path);
        }
        HashMap::new()
    }

    fn locale_codes(locale: &Locale) -> (String, String) {
        let long = locale.to_string();
        let short = match locale {
            Locale::EnUS => "en".to_string(),
            Locale::ZhCN => "zh".to_string(),
        };
        (long, short)
    }
}

impl LanguageRepo for LanguageRepoFs {
    fn load_bundle(&self, locale: &Locale) -> Result<HashMap<String, String>> {
        let mut map = HashMap::new();

        let (long, short) = Self::locale_codes(locale);

        // Preferred files: common.<long>.json and <app>.<long>.json
        let common_long = format!("common.{}.json", &long);
        map.extend(self.load_file(&common_long));

        let app_long = format!("{}.json", &long);
        map.extend(self.load_file(&app_long));

        // // Fallback files: common.<short>.json and <app>.<short>.json
        // let common_short = format!("common.{}.json", &short);
        // map.extend(self.load_file(&common_short));

        // let app_short = format!("{}.{}.json", self.app_context, &short);
        // map.extend(self.load_file(&app_short));

        // Ultimate fallback: single-file bundle like zh.json / en.json
        let single = format!("{}.json", &short);
        map.extend(self.load_file(&single));

        Ok(map)
    }
}
