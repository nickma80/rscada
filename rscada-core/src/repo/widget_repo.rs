use crate::domain::widget::ToolCategory;
use crate::error::CoreError;

pub trait WidgetRepo: Send + Sync {
    fn load_all(&self) -> Result<Vec<ToolCategory>, CoreError>;
    fn get_widget_content(&self, file_path: &str) -> Result<String, CoreError>;
}
