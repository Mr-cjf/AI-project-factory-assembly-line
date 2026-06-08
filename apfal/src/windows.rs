use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use std::collections::HashMap;

/// 多窗口管理器
pub struct WindowManager {
    /// 项目 IDE 窗口：project_id → window_label
    project_labels: HashMap<String, String>,
}

impl WindowManager {
    pub fn new() -> Self {
        Self {
            project_labels: HashMap::new(),
        }
    }

    /// 显示 Welcome 窗口（如果不存在则创建，否则聚焦）
    pub fn show_welcome(&mut self, app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(window) = app.get_webview_window("welcome") {
            window.set_focus()?;
        } else {
            WebviewWindowBuilder::new(app, "welcome", WebviewUrl::App("index.html".into()))
                .title("Project Foundry")
                .inner_size(1440.0, 900.0)
                .center()
                .build()?;
        }
        Ok(())
    }

    /// 为项目打开新 IDE 窗口，返回窗口 label
    pub fn open_project_window(
        &mut self,
        app: &AppHandle,
        project_id: &str,
        project_name: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let label = format!("project-{}", project_id);

        if let Some(window) = app.get_webview_window(&label) {
            window.set_focus()?;
            return Ok(label);
        }

        let window = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("index.html".into()))
            .title(&format!("{} — Project Foundry", project_name))
            .inner_size(1440.0, 900.0)
            .center()
            .build()?;

        self.project_labels.insert(project_id.to_string(), label.clone());

        // 关闭 Welcome 窗口
        if let Some(welcome_win) = app.get_webview_window("welcome") {
            let _ = welcome_win.close();
        }

        let _ = window.emit("project-opened", project_id);
        Ok(label)
    }

    /// 聚焦已存在的项目窗口
    pub fn focus_project_window(
        &self,
        app: &AppHandle,
        project_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let fallback = format!("project-{}", project_id);
        let label = self
            .project_labels
            .get(project_id)
            .map(|s| s.as_str())
            .unwrap_or(&fallback);

        if let Some(window) = app.get_webview_window(label) {
            window.set_focus()?;
        }
        Ok(())
    }

    /// 关闭项目窗口
    pub fn close_project_window(
        &mut self,
        app: &AppHandle,
        project_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let label = format!("project-{}", project_id);
        if let Some(window) = app.get_webview_window(&label) {
            window.close()?;
        }
        self.project_labels.remove(project_id);

        if self.project_labels.is_empty() {
            let _ = self.show_welcome(app);
        }

        Ok(())
    }

    /// 广播状态快照到所有窗口
    pub fn broadcast_state(&self, app: &AppHandle, snapshot: &crate::models::AppStateSnapshot) {
        let _ = app.emit("state-update", snapshot);
    }
}
