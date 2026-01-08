use std::collections::HashMap;
use xmltree::{Element, XMLNode};
use regex::Regex;

pub struct SvgRenderer;

struct Assignment {
    variable: String,
    attribute: String,
    is_style: bool,
    suffix: String,
}

impl SvgRenderer {
    pub fn render(svg_content: &str, properties: &HashMap<String, String>) -> String {
        let mut root = match Element::parse(svg_content.as_bytes()) {
            Ok(root) => root,
            Err(_) => return svg_content.to_string(),
        };

        if let Some(script) = Self::find_script(&root) {
            let assignments = Self::parse_assignments(&script);
            
            for (element_id, action) in assignments {
                if let Some(raw_val) = properties.get(&action.variable) {
                    let value = format!("{}{}", raw_val, action.suffix);
                    Self::update_element(&mut root, &element_id, &action.attribute, &value, action.is_style);
                }
            }
        }
        
        let mut buffer = Vec::new();
        if root.write(&mut buffer).is_ok() {
             if let Ok(s) = String::from_utf8(buffer) {
                 return s;
             }
        }

        svg_content.to_string()
    }

    fn find_script(root: &Element) -> Option<String> {
        if root.name == "script" {
             return root.get_text().map(|s| s.to_string());
        }
        for child in &root.children {
            if let XMLNode::Element(e) = child {
                if let Some(s) = Self::find_script(e) {
                    return Some(s);
                }
            }
        }
        None
    }

    fn parse_assignments(script: &str) -> Vec<(String, Assignment)> {
        let mut results = Vec::new();
        
        // 1. style assignment with suffix: ...style.prop = var + 'suffix'
        // Example: document.getElementById('tankText').style.fontSize = _pn_textSize + 'px';
        let re_style_suffix = Regex::new(r#"document\.getElementById\(['"](.+?)['"]\)\.style\.(\w+)\s*=\s*(\w+)\s*\+\s*['"](.+?)['"]"#).unwrap();
        for cap in re_style_suffix.captures_iter(script) {
            results.push((cap[1].to_string(), Assignment {
                variable: cap[3].to_string(),
                attribute: Self::camel_to_kebab(&cap[2]),
                is_style: true,
                suffix: cap[4].to_string(),
            }));
        }

        // 2. simple style assignment: ...style.prop = var
        // Example: document.getElementById('tankBorder').style.stroke = _pc_borderColor;
        let re_style = Regex::new(r#"document\.getElementById\(['"](.+?)['"]\)\.style\.(\w+)\s*=\s*(\w+)\s*(?:;|$)"#).unwrap();
        for cap in re_style.captures_iter(script) {
             // Check if we already have this variable for this element/attr (from suffix regex)
             // But simpler: just add it. If duplicates exist, last one wins or we don't care much.
             // However, regex 2 might match the prefix of regex 1 match.
             // e.g. "var + 'px'" -> regex 2 sees "var" and stops at space? No, \s* matches space, then ; or $.
             // "var + 'px'" does NOT match `(\w+)\s*(?:;|$)` because `+` is not `;` or `$`.
             // So they are mutually exclusive.
             results.push((cap[1].to_string(), Assignment {
                variable: cap[3].to_string(),
                attribute: Self::camel_to_kebab(&cap[2]),
                is_style: true,
                suffix: String::new(),
            }));
        }

        // 3. setAttribute
        let re_attr = Regex::new(r#"document\.getElementById\(['"](.+?)['"]\)\.setAttribute\(['"](.+?)['"]\s*,\s*(\w+)\)"#).unwrap();
        for cap in re_attr.captures_iter(script) {
            results.push((cap[1].to_string(), Assignment {
                variable: cap[3].to_string(),
                attribute: cap[2].to_string(),
                is_style: false,
                suffix: String::new(),
            }));
        }

        results
    }

    fn camel_to_kebab(s: &str) -> String {
        let mut result = String::new();
        for (i, c) in s.char_indices() {
            if c.is_uppercase() {
                if i > 0 {
                    result.push('-');
                }
                result.push(c.to_lowercase().next().unwrap());
            } else {
                result.push(c);
            }
        }
        result
    }

    fn update_element(root: &mut Element, target_id: &str, attr: &str, value: &str, is_style: bool) {
        if let Some(id) = root.attributes.get("id") {
            if id == target_id {
                if is_style {
                    let mut style = root.attributes.get("style").cloned().unwrap_or_default();
                    let re = Regex::new(&format!(r"{}:\s*[^;]+", regex::escape(attr))).unwrap();
                    if re.is_match(&style) {
                        style = re.replace(&style, format!("{}: {}", attr, value)).to_string();
                    } else {
                        if !style.is_empty() && !style.ends_with(';') {
                            style.push(';');
                        }
                        style.push_str(&format!("{}: {}", attr, value));
                    }
                    root.attributes.insert("style".to_string(), style);
                } else {
                    root.attributes.insert(attr.to_string(), value.to_string());
                }
                return;
            }
        }
        
        for child in &mut root.children {
            if let XMLNode::Element(e) = child {
                Self::update_element(e, target_id, attr, value, is_style);
            }
        }
    }
}
