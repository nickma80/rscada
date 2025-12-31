use uuid::Uuid;
use serde::{Deserialize, Serialize};

/// 用户实体
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub password_hash: String,
    pub role: Role,
    pub enabled: bool,
}

/// 角色枚举
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Operator,   // 操作员
    Engineer,   // 工程师
    Admin,      // 管理员
    Supervisor, // 管理人员
}

impl Role {
    /// 检查是否有权限
    pub fn can_write_data(&self) -> bool {
        match self {
            Role::Operator => true, // 操作员可以操作指定控件
            Role::Engineer => true,
            Role::Admin => false,   // 管理员无直接控制权
            Role::Supervisor => false,
        }
    }

    pub fn can_modify_config(&self) -> bool {
        match self {
            Role::Operator => false,
            Role::Engineer => true, // 工程师可以修改参数
            Role::Admin => true,    // 管理员可以系统配置
            Role::Supervisor => false,
        }
    }

    pub fn can_manage_users(&self) -> bool {
        match self {
            Role::Admin => true,
            _ => false,
        }
    }
}

