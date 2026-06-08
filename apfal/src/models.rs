use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 项目类型（对应设计稿 typeRow: Empty / React / Python）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProjectType {
    #[serde(rename = "empty")]
    Empty,
    #[serde(rename = "react")]
    React,
    #[serde(rename = "python")]
    Python,
}

impl ProjectType {
    pub fn label(&self, lang: &Language) -> &'static str {
        match (self, lang) {
            (Self::Empty, Language::Zh) => "空白项目",
            (Self::React, Language::Zh) => "React",
            (Self::Python, Language::Zh) => "Python",
            (Self::Empty, Language::En) => "Empty Project",
            (Self::React, Language::En) => "React",
            (Self::Python, Language::En) => "Python",
        }
    }
}

/// 项目实例
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub root_path: PathBuf,
    pub project_type: ProjectType,
    pub created_at: DateTime<Utc>,
    pub last_opened_at: DateTime<Utc>,
    pub is_active: bool,
}

/// 最近项目条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentProjectEntry {
    pub name: String,
    pub path: PathBuf,
    pub last_opened_at: DateTime<Utc>,
}

/// 最近项目列表
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RecentProjects {
    pub projects: Vec<RecentProjectEntry>,
}

/// 语言偏好（对应设计稿 lang-toggle "EN 中"）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Language {
    #[serde(rename = "zh")]
    Zh,
    #[serde(rename = "en")]
    En,
}

impl Default for Language {
    fn default() -> Self {
        let sys_locale = std::env::var("LANG").unwrap_or_default();
        if sys_locale.starts_with("zh") {
            Self::Zh
        } else {
            Self::En
        }
    }
}

impl Language {
    pub fn toggle(&self) -> Self {
        match self {
            Self::Zh => Self::En,
            Self::En => Self::Zh,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Zh => "zh",
            Self::En => "en",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Zh => "中",
            Self::En => "EN",
        }
    }
}

/// 新建项目参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProjectParams {
    pub name: String,
    pub parent_path: String,
    pub project_type: ProjectType,
}

/// 打开项目参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenProjectParams {
    pub path: String,
}

/// 打开项目的结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OpenProjectResult {
    Success(Project),
    Duplicate {
        existing_project: Project,
        requested_path: PathBuf,
    },
}

/// 应用全局状态快照（序列化给前端）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStateSnapshot {
    pub open_projects: Vec<Project>,
    pub active_project_id: Option<String>,
    pub recent_projects: Vec<RecentProjectEntry>,
    pub language: Language,
}
