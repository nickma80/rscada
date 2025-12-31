use crate::domain::device::DeviceLibrary;
use crate::error::CoreError;

pub trait DeviceLibraryRepo {
    fn load(&self, file_path: &str) -> Result<DeviceLibrary, CoreError>;
    fn save(&self, device_library: &DeviceLibrary, file_path: &str) -> Result<(), CoreError>;
}
