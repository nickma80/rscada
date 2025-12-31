use crate::domain::project::Project;
use crate::error::CoreError;

pub trait ProjectRepo {
    fn load(&self, file_path: &str) -> Result<Project, CoreError>;
    fn save(&self, project: &Project, file_path: &str) -> Result<(), CoreError>;
}
