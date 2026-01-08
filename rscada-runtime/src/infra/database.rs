use surrealdb::engine::any::{connect, Any};
use surrealdb::Surreal;
use anyhow::Result;
use std::sync::Arc;
use once_cell::sync::OnceCell;

// Global DB instance
pub static DB: OnceCell<Arc<Surreal<Any>>> = OnceCell::new();

pub struct DatabaseClient;

impl DatabaseClient {
    pub async fn init(config: &rscada_core::domain::storage::StorageConfig) -> Result<Arc<Surreal<Any>>> {
        let db = match config {
            rscada_core::domain::storage::StorageConfig::Embedded { file_path } => {
                if file_path == ":memory:" || file_path.is_empty() {
                    connect("mem://").await?
                } else {
                    if let Some(parent) = std::path::Path::new(file_path).parent() {
                        if !parent.exists() {
                            std::fs::create_dir_all(parent)?;
                        }
                    }
                    connect(format!("surrealkv://{}", file_path)).await?
                }
            },
            rscada_core::domain::storage::StorageConfig::Service { endpoint, username, password, namespace, database } => {
                let db = connect(endpoint).await?;
                if let (Some(u), Some(p)) = (username, password) {
                    db.signin(surrealdb::opt::auth::Root { username: u, password: p }).await?;
                }
                db.use_ns(namespace).use_db(database).await?;
                db
            }
        };

        if let rscada_core::domain::storage::StorageConfig::Embedded { .. } = config {
            db.use_ns("rscada").use_db("core").await?;
        }

        let db_arc = Arc::new(db);
        DB.set(db_arc.clone()).map_err(|_| anyhow::anyhow!("Database already initialized"))?;
        Self::define_schema(&db_arc).await?;
        Ok(db_arc)
    }
    // pub async fn init(config: &StorageConfig) -> Result<Arc<Surreal<Any>>> {
    //     let db = match config {
    //         StorageConfig::Embedded { file_path } => {
    //             // If file_path is empty or ":memory:", use memory
    //             if file_path == ":memory:" || file_path.is_empty() {
    //                 connect("mem://").await?
    //             } else {
    //                 // Use SurrealKV for local file
    //                 // Ensure the directory exists
    //                 if let Some(parent) = std::path::Path::new(file_path).parent() {
    //                     if !parent.exists() {
    //                          std::fs::create_dir_all(parent)?;
    //                     }
    //                 }
    //                 connect(format!("surrealkv://{}", file_path)).await?
    //             }
    //         },
    //         StorageConfig::Service { endpoint, username, password, namespace, database } => {
    //             let db = connect(endpoint).await?;
    //             if let (Some(u), Some(p)) = (username, password) {
    //                 db.signin(surrealdb::opt::auth::Root {
    //                     username: u,
    //                     password: p,
    //                 }).await?;
    //             }
    //             db.use_ns(namespace).use_db(database).await?;
    //             db
    //         }
    //     };

    //     // For embedded, we also need to select ns/db, or is it implicit?
    //     // Embedded usually needs ns/db too.
    //     if let StorageConfig::Embedded { .. } = config {
    //          db.use_ns("rscada").use_db("core").await?;
    //     }
        
    //     let db_arc = Arc::new(db);
    //     DB.set(db_arc.clone()).map_err(|_| anyhow::anyhow!("Database already initialized"))?;
        
    //     // Define schema only if we are initializing it (idempotent)
    //     Self::define_schema(&db_arc).await?;
        
    //     Ok(db_arc)
    // }

    pub fn get() -> Arc<Surreal<Any>> {
        DB.get().expect("Database not initialized").clone()
    }

    async fn define_schema(db: &Surreal<Any>) -> Result<()> {
        // Define tables and fields
        let queries = [
            // Project
            "DEFINE TABLE project SCHEMAFULL",
            "DEFINE FIELD name ON TABLE project TYPE string",
            
            // Device
            "DEFINE TABLE device SCHEMAFULL",
            "DEFINE FIELD name ON TABLE device TYPE string",
            "DEFINE FIELD protocol ON TABLE device TYPE object",
            
            // Tag
            "DEFINE TABLE tag SCHEMAFULL",
            "DEFINE FIELD device ON TABLE tag TYPE record(device)",
            "DEFINE FIELD address ON TABLE tag TYPE string",
            
            // History
            "DEFINE TABLE history SCHEMAFULL",
            "DEFINE FIELD tag_id ON TABLE history TYPE record(tag)",
            "DEFINE FIELD val ON TABLE history TYPE any",
            "DEFINE FIELD ts ON TABLE history TYPE datetime",
            
            // User
            "DEFINE TABLE user SCHEMAFULL",
            "DEFINE FIELD username ON TABLE user TYPE string",
            "DEFINE FIELD password_hash ON TABLE user TYPE string",
            "DEFINE FIELD role ON TABLE user TYPE string",
            "DEFINE FIELD enabled ON TABLE user TYPE bool",
        ];

        for query in queries {
            db.query(query).await?;
        }

        Ok(())
    }
}
