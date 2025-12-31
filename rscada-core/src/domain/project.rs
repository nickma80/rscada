use super::alarm::AlarmRule;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use super::device::Device;
use super::scene::Scene;
use super::user::User;

/// 工程聚合根
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub version: String, 
    pub devices: Vec<Device>,
    pub scenes: Vec<Scene>,
    pub users: Vec<User>,
    pub alarm_rules: Vec<AlarmRule>,
    pub auth_policy: AuthPolicy,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Project {
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            description: None,
            version: "1.0.0".to_string(),
            devices: Vec::new(),
            scenes: Vec::new(),
            users: Vec::new(),
            alarm_rules: Vec::new(),
            auth_policy: AuthPolicy::default(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }
}

/// 认证策略
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthPolicy {
    /// 是否强制要求登录
    pub require_login: bool,
    /// 自动登录的用户名 (若不要求登录，或作为默认用户)
    pub auto_login_user: Option<String>,
    /// 会话超时时间 (分钟)
    pub session_timeout: u32,
}

impl Default for AuthPolicy {
    fn default() -> Self {
        Self {
            require_login: true,
            auto_login_user: None,
            session_timeout: 60,
        }
    }
}

