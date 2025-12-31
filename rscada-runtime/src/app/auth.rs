use anyhow::{Result, anyhow};
use rscada_core::domain::user::{User, Role};
use std::sync::RwLock;
use once_cell::sync::Lazy;

static USERS: Lazy<RwLock<Vec<User>>> = Lazy::new(|| RwLock::new(Vec::new()));

pub struct AuthService;

impl AuthService {
    pub fn init(users: Vec<User>) {
        let mut u = USERS.write().unwrap();
        *u = users;
        
        // Ensure admin exists
        if !u.iter().any(|x| x.username == "admin") {
            u.push(User {
                id: uuid::Uuid::new_v4(),
                username: "admin".to_string(),
                password_hash: "admin".to_string(),
                role: Role::Admin,
                enabled: true,
            });
            tracing::info!("Created default admin user (admin/admin)");
        }
    }

    pub async fn login(username: &str, password: &str) -> Result<User> {
        let users = USERS.read().unwrap();
        
        if let Some(user) = users.iter().find(|u| u.username == username) {
            if !user.enabled {
                return Err(anyhow!("User is disabled"));
            }
            
            // Simple password check for prototype
            if user.password_hash == password {
                 return Ok(user.clone());
            } else {
                 return Err(anyhow!("Invalid password"));
            }
        }
        
        Err(anyhow!("User not found"))
    }

    pub fn check_role(user: &User, required_role: Role) -> bool {
        match required_role {
            Role::Admin => user.role == Role::Admin,
            Role::Supervisor => matches!(user.role, Role::Admin | Role::Supervisor),
            Role::Engineer => matches!(user.role, Role::Admin | Role::Supervisor | Role::Engineer),
            Role::Operator => true, 
        }
    }
}
