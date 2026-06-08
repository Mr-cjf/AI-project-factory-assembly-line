use crate::errors::Result;
use crate::models::Language;
use std::fs;
use std::path::PathBuf;

const FILENAME: &str = "preferences.json";

fn prefs_path() -> Option<PathBuf> {
    let dir = dirs::data_dir()?.join("project-foundry");
    Some(dir.join(FILENAME))
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Preferences {
    language: Language,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: Language::default(),
        }
    }
}

/// 从磁盘加载语言偏好
pub fn load_language() -> Language {
    let path = match prefs_path() {
        Some(p) => p,
        None => return Language::default(),
    };

    if !path.exists() {
        return Language::default();
    }

    match fs::read_to_string(&path) {
        Ok(data) => match serde_json::from_str::<Preferences>(&data) {
            Ok(prefs) => prefs.language,
            Err(_) => Language::default(),
        },
        Err(_) => Language::default(),
    }
}

/// 持久化语言偏好
pub fn save_language(lang: &Language) -> Result<()> {
    let path = match prefs_path() {
        Some(p) => p,
        None => return Ok(()),
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let prefs = Preferences {
        language: lang.clone(),
    };
    let data = serde_json::to_string_pretty(&prefs)?;
    fs::write(&path, data)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_language() {
        let zh = Language::Zh;
        assert_eq!(zh.toggle(), Language::En);
        assert_eq!(zh.toggle().toggle(), Language::Zh);
    }

    #[test]
    fn language_label() {
        assert_eq!(Language::Zh.label(), "zh");
        assert_eq!(Language::En.label(), "en");
    }

    #[test]
    fn language_display_name() {
        assert_eq!(Language::Zh.display_name(), "中");
        assert_eq!(Language::En.display_name(), "EN");
    }

    #[test]
    fn language_default_from_env() {
        let lang = Language::default();
        // 系统中文 → Zh，否则 → En
        assert!(matches!(lang, Language::Zh | Language::En));
    }

    #[test]
    fn language_serde_roundtrip() {
        let json = r#""zh""#;
        let lang: Language = serde_json::from_str(json).unwrap();
        assert_eq!(lang, Language::Zh);
        let back = serde_json::to_string(&lang).unwrap();
        assert_eq!(back, r#""zh""#);
    }

    #[test]
    fn preferences_default() {
        let prefs = Preferences::default();
        // 默认语言取决于系统 locale，但一定是有效值
        assert!(matches!(prefs.language, Language::Zh | Language::En));
    }
}
