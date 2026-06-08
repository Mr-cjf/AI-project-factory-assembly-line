use crate::errors::Result;
use crate::lang;
use crate::models::*;
use crate::project::{duplicate, manager, recent};
use chrono::Utc;
use std::path::Path;
use uuid::Uuid;

/// 纯 Rust API——不依赖 Tauri，可直接单元测试
pub struct ProjectService {
    open_projects: Vec<Project>,
    active_project_id: Option<String>,
    recent_projects: RecentProjects,
    language: Language,
}

impl ProjectService {
    pub fn new() -> Self {
        let mut recent = recent::load().unwrap_or_default();
        // 清理测试/临时遗留数据
        recent.projects.retain(|e| e.path.exists());
        let language = lang::load_language();
        Self {
            open_projects: Vec::new(),
            active_project_id: None,
            recent_projects: recent,
            language,
        }
    }

    /// 空状态构造（测试用，不从磁盘加载）
    pub fn new_empty() -> Self {
        Self {
            open_projects: Vec::new(),
            active_project_id: None,
            recent_projects: RecentProjects::default(),
            language: Language::Zh,
        }
    }

    // ── 状态快照 ──

    pub fn snapshot(&self) -> AppStateSnapshot {
        AppStateSnapshot {
            open_projects: self.open_projects.clone(),
            active_project_id: self.active_project_id.clone(),
            recent_projects: self.recent_projects.projects.clone(),
            language: self.language.clone(),
        }
    }

    // ── 项目管理 ──

    /// 新建项目——在磁盘创建文件夹 + 返回 Project
    pub fn create_project(&mut self, params: CreateProjectParams) -> Result<Project> {
        let project = manager::create_project(params)?;
        self.open_projects.push(project.clone());
        self.active_project_id = Some(project.id.clone());
        self.recent_add(&project.name, &project.root_path);
        Ok(project)
    }

    /// 打开项目——先做重复检测
    pub fn open_project(&mut self, raw_path: &str) -> Result<OpenProjectResult> {
        let path = duplicate::expand_tilde(raw_path);
        let result = manager::open_project(&path, &self.open_projects)?;

        match &result {
            OpenProjectResult::Success(project) => {
                self.open_projects.push(project.clone());
                self.active_project_id = Some(project.id.clone());
                self.recent_add(&project.name, &project.root_path);
            }
            OpenProjectResult::Duplicate { .. } => {
                // 前端弹出对话框，不修改状态
            }
        }

        Ok(result)
    }

    /// 切换到已打开的项目（Duplicate 对话框中"切换"）
    pub fn switch_to_project(&mut self, project_id: &str) -> Result<()> {
        if !self.open_projects.iter().any(|p| p.id == project_id) {
            return Err(crate::errors::AppError::ProjectNotFound(
                project_id.to_string(),
            ));
        }
        self.active_project_id = Some(project_id.to_string());
        Ok(())
    }

    /// 强制打开（忽略重复警告）
    pub fn open_anyway(&mut self, raw_path: &str) -> Result<Project> {
        let path = duplicate::expand_tilde(raw_path);
        let canonical = dunce::canonicalize(&path)?;
        let name = canonical
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let project = Project {
            id: Uuid::new_v4().to_string(),
            name,
            root_path: canonical,
            project_type: ProjectType::Empty,
            created_at: Utc::now(),
            last_opened_at: Utc::now(),
            is_active: true,
        };

        self.open_projects.push(project.clone());
        self.active_project_id = Some(project.id.clone());
        self.recent_add(&project.name, &project.root_path);
        Ok(project)
    }

    /// 关闭项目
    pub fn close_project(&mut self, project_id: &str) -> Result<()> {
        manager::close_project(project_id, &mut self.open_projects)?;
        if self.active_project_id.as_deref() == Some(project_id) {
            self.active_project_id = self.open_projects.first().map(|p| p.id.clone());
        }
        Ok(())
    }

    /// 当前活跃项目
    pub fn active_project(&self) -> Option<&Project> {
        self.active_project_id
            .as_ref()
            .and_then(|id| self.open_projects.iter().find(|p| &p.id == id))
    }

    // ── 最近项目 ──

    fn recent_add(&mut self, name: &str, path: &Path) {
        recent::add(&mut self.recent_projects, name, path);
        let _ = recent::save(&self.recent_projects);
    }

    pub fn get_recent_projects(&self) -> Vec<RecentProjectEntry> {
        // 过滤掉磁盘上已不存在的路径
        self.recent_projects
            .projects
            .iter()
            .filter(|e| e.path.exists())
            .cloned()
            .collect()
    }

    /// 清理不再存在的最近项目条目
    pub fn cleanup_recent(&mut self) {
        self.recent_projects
            .projects
            .retain(|e| e.path.exists());
        let _ = recent::save(&self.recent_projects);
    }

    pub fn remove_recent_project(&mut self, path: &Path) -> Result<()> {
        recent::remove(&mut self.recent_projects, path);
        recent::save(&self.recent_projects)?;
        Ok(())
    }

    // ── 语言 ──

    pub fn toggle_language(&mut self) -> Language {
        self.language = self.language.toggle();
        let _ = lang::save_language(&self.language);
        self.language.clone()
    }

    pub fn language(&self) -> &Language {
        &self.language
    }

    // ── 只读查询 ──

    pub fn open_project_count(&self) -> usize {
        self.open_projects.len()
    }

    pub fn is_empty(&self) -> bool {
        self.open_projects.is_empty()
    }

    pub fn find_by_id(&self, id: &str) -> Option<&Project> {
        self.open_projects.iter().find(|p| p.id == id)
    }

    pub fn find_by_path(&self, path: &Path) -> Option<&Project> {
        manager::find_by_path(path, &self.open_projects)
    }
}

impl Default for ProjectService {
    fn default() -> Self {
        Self::new()
    }
}

// ===== API 集成测试 =====
// 这些测试不依赖 Tauri、不依赖 GUI，
// 直接测试 ProjectService API

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn test_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("apfal_api_{}", name))
    }

    fn clean(dir: &PathBuf) {
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn api_create_project_flow() {
        let parent = test_dir("api_create");
        clean(&parent);
        fs::create_dir_all(&parent).unwrap();

        let mut svc = ProjectService::new_empty();

        // 创建项目
        let p = svc
            .create_project(CreateProjectParams {
                name: "my-api-project".into(),
                parent_path: parent.display().to_string(),
                project_type: ProjectType::React,
            })
            .expect("API 创建失败");

        assert_eq!(p.name, "my-api-project");
        assert!(p.root_path.exists());
        assert_eq!(svc.open_project_count(), 1);
        assert!(svc.active_project().is_some());
        assert_eq!(svc.get_recent_projects().len(), 1);

        clean(&parent);
    }

    #[test]
    fn api_open_then_duplicate() {
        let parent = test_dir("api_dup");
        clean(&parent);
        fs::create_dir_all(&parent).unwrap();

        let mut svc = ProjectService::new();

        // 创建 A
        let pa = svc
            .create_project(CreateProjectParams {
                name: "api-a".into(),
                parent_path: parent.display().to_string(),
                project_type: ProjectType::Empty,
            })
            .expect("创建A失败");

        let path_str = pa.root_path.to_string_lossy().to_string();

        // 再次打开同一路径 → Duplicate
        let result = svc.open_project(&path_str).expect("打开失败");
        match result {
            OpenProjectResult::Duplicate { existing_project, .. } => {
                assert_eq!(existing_project.id, pa.id);
            }
            _ => panic!("应该返回 Duplicate"),
        }

        // 计数不变（重复不开新窗口）
        assert_eq!(svc.open_project_count(), 1);

        clean(&parent);
    }

    #[test]
    fn api_switch_and_close() {
        let parent = test_dir("api_switch");
        clean(&parent);
        fs::create_dir_all(&parent).unwrap();

        let mut svc = ProjectService::new();

        let pa = svc
            .create_project(CreateProjectParams {
                name: "api-a".into(),
                parent_path: parent.display().to_string(),
                project_type: ProjectType::Empty,
            })
            .expect("A");

        let pb = svc
            .create_project(CreateProjectParams {
                name: "api-b".into(),
                parent_path: parent.display().to_string(),
                project_type: ProjectType::Python,
            })
            .expect("B");

        assert_eq!(svc.open_project_count(), 2);

        // 活跃的是最后创建的 B
        assert_eq!(svc.active_project().unwrap().id, pb.id);

        // 切换到 A
        svc.switch_to_project(&pa.id).expect("切换失败");
        assert_eq!(svc.active_project().unwrap().id, pa.id);

        // 关闭 A → 活跃自动变为 B
        svc.close_project(&pa.id).expect("关闭A");
        assert_eq!(svc.open_project_count(), 1);
        assert_eq!(svc.active_project().unwrap().id, pb.id);

        // 关闭 B → 无活跃
        svc.close_project(&pb.id).expect("关闭B");
        assert!(svc.is_empty());
        assert!(svc.active_project().is_none());

        clean(&parent);
    }

    #[test]
    fn api_open_anyway() {
        let parent = test_dir("api_anyway");
        clean(&parent);
        fs::create_dir_all(&parent).unwrap();

        let mut svc = ProjectService::new();

        let pa = svc
            .create_project(CreateProjectParams {
                name: "api-a".into(),
                parent_path: parent.display().to_string(),
                project_type: ProjectType::Empty,
            })
            .expect("A");

        // 强制打开同一路径
        let p2 = svc
            .open_anyway(&pa.root_path.to_string_lossy())
            .expect("强制打开失败");

        assert_ne!(pa.id, p2.id); // 不同 ID
        assert_eq!(pa.root_path, p2.root_path); // 同一路径
        assert_eq!(svc.open_project_count(), 2);

        clean(&parent);
    }

    #[test]
    fn api_language_toggle() {
        let mut svc = ProjectService::new();
        let initial = svc.language().clone();

        let new_lang = svc.toggle_language();
        assert_ne!(new_lang, initial);

        let back = svc.toggle_language();
        assert_eq!(back, initial);
    }

    #[test]
    fn api_recent_lifecycle() {
        let parent = test_dir("api_recent");
        clean(&parent);
        fs::create_dir_all(&parent).unwrap();

        let mut svc = ProjectService::new();

        // 创建 3 个项目
        for name in &["ccc", "bbb", "aaa"] {
            svc.create_project(CreateProjectParams {
                name: name.to_string(),
                parent_path: parent.display().to_string(),
                project_type: ProjectType::Empty,
            })
            .expect(name);
        }

        let recent = svc.get_recent_projects();
        // LIFO: aaa → bbb → ccc
        assert_eq!(recent[0].name, "aaa");
        assert_eq!(recent[1].name, "bbb");
        assert_eq!(recent[2].name, "ccc");

        clean(&parent);
    }

    #[test]
    fn api_error_path_not_found() {
        let mut svc = ProjectService::new();
        let err = svc.create_project(CreateProjectParams {
            name: "x".into(),
            parent_path: "/bad_path_12345".into(),
            project_type: ProjectType::Empty,
        });
        assert!(err.is_err());
    }

    #[test]
    fn api_error_close_nonexistent() {
        let mut svc = ProjectService::new();
        let err = svc.close_project("no-such-id");
        assert!(err.is_err());
    }

    #[test]
    fn api_chinese_path() {
        let parent = test_dir("api_中文");
        clean(&parent);
        fs::create_dir_all(&parent).unwrap();

        let mut svc = ProjectService::new();
        let p = svc
            .create_project(CreateProjectParams {
                name: "我的应用".into(),
                parent_path: parent.display().to_string(),
                project_type: ProjectType::React,
            })
            .expect("中文路径失败");

        assert_eq!(p.name, "我的应用");
        assert!(p.root_path.exists());
        clean(&parent);
    }

    #[test]
    fn api_snapshot_includes_all() {
        let parent = test_dir("api_snap");
        clean(&parent);
        fs::create_dir_all(&parent).unwrap();

        let mut svc = ProjectService::new_empty();
        svc.create_project(CreateProjectParams {
            name: "snap-test".into(),
            parent_path: parent.display().to_string(),
            project_type: ProjectType::Empty,
        })
        .expect("ok");

        let snap = svc.snapshot();
        assert_eq!(snap.open_projects.len(), 1);
        assert!(snap.active_project_id.is_some());
        assert_eq!(snap.recent_projects.len(), 1);

        clean(&parent);
    }
}
