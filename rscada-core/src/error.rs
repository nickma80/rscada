use thiserror::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    /// 项目不存在
    #[error("project not found")]
    ProjectNotFound,
    /// 设备库不存在
    #[error("device library not found")]
    DeviceLibraryNotFound,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serde json error: {0}")]
    SerdeJson(#[from] serde_json::Error),

    #[error("language bundle not found for locale: {0}")]
    BundleNotFound(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;
