use crate::domain::device::DeviceLibrary;
use crate::error::CoreError;
use std::fs;
use crate::repo::device_library_repo::DeviceLibraryRepo;

pub struct DeviceLibraryRepoFS {

}

impl DeviceLibraryRepo for DeviceLibraryRepoFS {
    fn load(&self, file_path: &str) -> Result<DeviceLibrary, CoreError> {
        let device_library = fs::read_to_string(file_path)?;
        let device_library: DeviceLibrary = serde_json::from_str(&device_library)?;
        Ok(device_library)
    }

    fn save(&self, device_library: &DeviceLibrary, file_path: &str) -> Result<(), CoreError> {
        let device_library = serde_json::to_string(device_library)?;
        fs::write(file_path, device_library)?;
        Ok(())
    }
}
 
#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;
    
    #[test]
    fn save_and_load_device_library_fs() {
        let repo = DeviceLibraryRepoFS {};
        let tmp = std::env::temp_dir().join(format!("rscada-core-device-lib-{}.json", Uuid::new_v4()));
        let path = tmp.to_string_lossy().to_string();
        
        let library = DeviceLibrary {
            id: Uuid::new_v4(),
            name: "TestLib".to_string(),
            description: None,
            category: "General".to_string(),
            version: "1.0.0".to_string(),
            devices: Vec::new(),
        };
        repo.save(&library, &path).unwrap();
        let loaded = repo.load(&path).unwrap();
        assert_eq!(loaded, library);
        let _ = std::fs::remove_file(&path);
    }
}
