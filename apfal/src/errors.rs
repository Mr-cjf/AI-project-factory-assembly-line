use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("项目已存在: {0}")]
    ProjectAlreadyExists(String),

    #[error("项目未找到: {0}")]
    ProjectNotFound(String),

    #[error("无法创建项目目录: {0}")]
    DirectoryCreationFailed(String),

    #[error("路径不存在: {0}")]
    PathNotFound(String),

    #[error("路径不是目录: {0}")]
    NotADirectory(String),

    #[error("文件夹已在项目中打开: {0}")]
    DuplicateFolder(String),

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("序列化错误: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Tauri 错误: {0}")]
    Tauri(String),
}

impl From<tauri::Error> for AppError {
    fn from(e: tauri::Error) -> Self {
        AppError::Tauri(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
