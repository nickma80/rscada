use crate::repo::widget_repo::WidgetRepo;
use crate::domain::widget::{ToolCategory, ToolWidget, WidgetProperty, WidgetPropertyType};
use crate::error::CoreError;
use std::path::Path;
use std::fs;
use regex::Regex;
use std::sync::OnceLock;

static PROPERTY_REGEX: OnceLock<Regex> = OnceLock::new();

pub struct WidgetRepoFs {
    root_path: String,
}

impl WidgetRepoFs {
    pub fn new(root_path: String) -> Self {
        Self { root_path }
    }

    fn parse_properties(&self, file_path: &Path) -> Vec<WidgetProperty> {
        let mut properties = Vec::new();
        if let Ok(content) = fs::read_to_string(file_path) {
            let re = PROPERTY_REGEX.get_or_init(|| {
                // Regex to capture: let _type_name = value; // optional comment
                Regex::new(r"let\s+_([p][bns c])_(\w+)\s*=\s*(.*?);(?:\s*//\s*(.*))?").unwrap()
            });

            // Find export block (simple check for now, can be improved)
            let mut in_export = false;
            for line in content.lines() {
                if line.contains("//!export-start") {
                    in_export = true;
                    continue;
                }
                if line.contains("//!export-end") {
                    break;
                }

                if in_export {
                    if let Some(caps) = re.captures(line) {
                        let type_code = caps.get(1).map_or("", |m| m.as_str());
                        let name = caps.get(2).map_or("", |m| m.as_str());
                        let value = caps.get(3).map_or("", |m| m.as_str()).trim();
                        let desc = caps.get(4).map(|m| m.as_str().trim().to_string());

                        let prop_type = match type_code {
                            "pb" => WidgetPropertyType::Bool,
                            "pn" => WidgetPropertyType::Number,
                            "ps" => WidgetPropertyType::String,
                            "pc" => WidgetPropertyType::Color,
                            _ => continue,
                        };

                        let full_id = format!("_{}_{}", type_code, name);
                        // Clean up value (remove quotes for strings/colors if needed, though raw string might be safer)
                        let clean_value = value.trim_matches('\'').trim_matches('"').to_string();

                        properties.push(WidgetProperty {
                            id: full_id,
                            name: name.to_string(),
                            property_type: prop_type,
                            default_value: clean_value,
                            description: desc,
                        });
                    }
                }
            }
        }
        properties
    }

    fn scan_dir(&self, dir: &Path) -> Result<Option<ToolCategory>, CoreError> {
        let dir_name = dir.file_name().unwrap_or_default().to_string_lossy().to_string();
        let mut category = ToolCategory::new(dir_name);

        let root = Path::new(&self.root_path);
        let relative_path = dir.strip_prefix(root).unwrap_or(dir);
        let category_path = relative_path.to_string_lossy().to_string().replace("\\", "/");

        if dir.is_dir() {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                
                if path.is_dir() {
                    if let Some(sub_cat) = self.scan_dir(&path)? {
                        category.sub_categories.push(sub_cat);
                    }
                } else if let Some(ext) = path.extension() {
                    if ext == "svg" {
                        let name = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
                        // Use full path as ID to ensure uniqueness
                        let id = path.to_string_lossy().to_string();
                        
                        let properties = self.parse_properties(&path);

                        let widget = ToolWidget {
                            id,
                            name,
                            category: category_path.clone(),
                            file_path: path.to_string_lossy().to_string(),
                            default_width: 50.0, // Default
                            default_height: 50.0, // Default
                            properties,
                        };
                        category.widgets.push(widget);
                    }
                }
            }
        }
        
        if category.widgets.is_empty() && category.sub_categories.is_empty() {
            return Ok(None);
        }

        // Sort for consistent display
        category.sub_categories.sort_by(|a, b| a.name.cmp(&b.name));
        category.widgets.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(Some(category))
    }
}

impl WidgetRepo for WidgetRepoFs {
    fn load_all(&self) -> Result<Vec<ToolCategory>, CoreError> {
        let root = Path::new(&self.root_path);
        if !root.exists() {
            return Ok(Vec::new());
        }

        let mut categories = Vec::new();
        
        // We want the top-level folders to be the main categories.
        // If the root contains SVGs directly, they go into a "General" or similar, or just attached to a root node?
        // The prompt says "each sub directory can be treated as a ToolWidget category".
        
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                if let Some(category) = self.scan_dir(&path)? {
                    categories.push(category);
                }
            }
        }
        
        categories.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(categories)
    }

    fn get_widget_content(&self, file_path: &str) -> Result<String, CoreError> {
        let content = fs::read_to_string(file_path)?;
        Ok(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scan_dir() -> Result<(), CoreError> {
        let root_str = "D:\\ws\\rsws\\rscada\\svg-widgets";
        let repo = WidgetRepoFs::new(root_str.to_string());
        
        if !Path::new(root_str).exists() {
            println!("Skipping test: {} not found", root_str);
            return Ok(());
        }

        // Test scanning "Electrical" directly
        let electrical_path = Path::new(root_str).join("Electrical");
        if !electrical_path.exists() {
            println!("Skipping test: {} not found in {}", electrical_path.display(), root_str);
            return Ok(());
        }
        let result = repo.scan_dir(&electrical_path)?;
        assert!(result.is_some());
        let category = result.unwrap();
        
        assert_eq!(category.name, "Electrical");
        
        // Check for sub-category "Electrical Audio"
        let audio = category.sub_categories.iter().find(|c| c.name == "Electrical Audio");
        assert!(audio.is_some());
        let audio = audio.unwrap();
        
        // Check for widget "01_Dipole" in Audio
        let dipole = audio.widgets.iter().find(|w| w.name == "01_Dipole");
        assert!(dipole.is_some());
        
        // Check category path
        assert_eq!(dipole.unwrap().category, "Electrical/Electrical Audio");

        Ok(())
    }
}
