use serde::{Deserialize, Serialize};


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

