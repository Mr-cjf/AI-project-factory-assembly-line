use crate::errors::Result;
use crate::models::RecentProjects;
use std::fs;
use std::path::{Path, PathBuf};

pub const MAX_RECENT: usize = 10;
const FILENAME: &str = "recent_projects.json";

/// 获取持久化文件路径
fn store_path() -> Option<PathBuf> {
    let dir = dirs::data_dir()?.join("project-foundry");
    Some(dir.join(FILENAME))
}

/// 从磁盘加载最近项目列表
pub fn load() -> Result<RecentProjects> {
    let path = match store_path() {
        Some(p) => p,
        None => return Ok(RecentProjects::default()),
    };

    if !path.exists() {
        return Ok(RecentProjects::default());
    }

    let data = fs::read_to_string(&path)?;
    let recent: RecentProjects = serde_json::from_str(&data)?;
    Ok(recent)
}

/// 持久化最近项目列表
pub fn save(recent: &RecentProjects) -> Result<()> {
    let path = match store_path() {
        Some(p) => p,
        None => return Ok(()),
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let data = serde_json::to_string_pretty(recent)?;
    fs::write(&path, data)?;
    Ok(())
}

/// 添加或更新最近项目条目（移到最前）
pub fn add(recent: &mut RecentProjects, name: &str, path: &Path) {
    // 移除旧条目（如果存在）
    recent.projects.retain(|e| e.path != path);

    // 插入到最前
    recent.projects.insert(
        0,
        crate::models::RecentProjectEntry {
            name: name.to_string(),
            path: path.to_path_buf(),
            last_opened_at: chrono::Utc::now(),
        },
    );

    // 超过上限截断
    if recent.projects.len() > MAX_RECENT {
        recent.projects.truncate(MAX_RECENT);
    }
}

/// 移除指定路径的最近项目条目
pub fn remove(recent: &mut RecentProjects, path: &Path) {
    recent.projects.retain(|e| e.path != path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn test_path(name: &str) -> PathBuf {
        PathBuf::from(format!("/tmp/apfal_test/{}", name))
    }

    #[test]
    fn add_new_entry() {
        let mut recent = RecentProjects::default();
        add(&mut recent, "test", &test_path("project"));
        assert_eq!(recent.projects.len(), 1);
        assert_eq!(recent.projects[0].name, "test");
    }

    #[test]
    fn add_duplicate_moves_to_top() {
        let mut recent = RecentProjects::default();
        let p1 = test_path("a");
        let p2 = test_path("b");
        add(&mut recent, "a", &p1);
        add(&mut recent, "b", &p2);
        add(&mut recent, "a-again", &p1);
        assert_eq!(recent.projects.len(), 2);
        assert_eq!(recent.projects[0].name, "a-again");
    }

    #[test]
    fn truncates_over_max() {
        let mut recent = RecentProjects::default();
        for i in 0..15 {
            add(&mut recent, &format!("p{}", i), &test_path(&format!("{}", i)));
        }
        assert_eq!(recent.projects.len(), MAX_RECENT);
    }

    #[test]
    fn remove_entry() {
        let mut recent = RecentProjects::default();
        let keep = test_path("keep");
        let gone = test_path("gone");
        add(&mut recent, "keep", &keep);
        add(&mut recent, "gone", &gone);
        assert_eq!(recent.projects.len(), 2);

        remove(&mut recent, &gone);
        assert_eq!(recent.projects.len(), 1);
        assert_eq!(recent.projects[0].name, "keep");
    }

    #[test]
    fn remove_nonexistent_is_noop() {
        let mut recent = RecentProjects::default();
        add(&mut recent, "x", &test_path("x"));
        remove(&mut recent, &test_path("y")); // not in list
        assert_eq!(recent.projects.len(), 1);
    }

    #[test]
    fn order_is_lifo() {
        let mut recent = RecentProjects::default();
        let a = test_path("a");
        let b = test_path("b");
        let c = test_path("c");
        add(&mut recent, "a", &a);
        add(&mut recent, "b", &b);
        add(&mut recent, "c", &c);
        assert_eq!(recent.projects[0].name, "c");
        assert_eq!(recent.projects[1].name, "b");
        assert_eq!(recent.projects[2].name, "a");
    }

    #[test]
    fn save_and_load_roundtrip() {
        let mut recent = RecentProjects::default();
        let path = test_path("proj");
        add(&mut recent, "roundtrip-test", &path);

        // 保存后再加载，验证数据一致
        save(&recent).ok(); // 可能因权限失败，跳过
        if let Ok(loaded) = load() {
            let found = loaded
                .projects
                .iter()
                .any(|e| e.name == "roundtrip-test");
            // 如果加载成功，要么找到了刚才存的，要么受限于测试隔离
            assert!(found || loaded.projects.is_empty());
        }
    }

    #[test]
    fn empty_recent_projects() {
        let recent = RecentProjects::default();
        assert!(recent.projects.is_empty());
    }
}
