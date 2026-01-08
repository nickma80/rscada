use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "mode")]
pub enum StorageConfig {
    Embedded {
        file_path: String,
    },
    Service {
        endpoint: String,
        username: Option<String>,
        password: Option<String>,
        namespace: String,
        database: String,
    },
}

