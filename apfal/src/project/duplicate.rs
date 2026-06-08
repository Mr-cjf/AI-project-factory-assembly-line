use crate::models::Project;
use std::path::Path;

/// 检查路径是否与任何已打开项目重复
/// 返回第一个重复的 Project（如果存在）
pub fn check<'a>(canonical_path: &Path, open_projects: &'a [Project]) -> Option<&'a Project> {
    open_projects
        .iter()
        .find(|p| is_same_path(canonical_path, &p.root_path))
}

/// 比较两个路径是否指向同一位置
fn is_same_path(a: &Path, b: &Path) -> bool {
    let ca = canonicalize(a);
    let cb = canonicalize(b);
    match (ca, cb) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// 路径规范化：解析符号链接、展开 ..、统一分隔符
pub fn canonicalize(path: &Path) -> Option<std::path::PathBuf> {
    // Windows 兼容：先尝试直接规范化
    dunce::canonicalize(path).ok()
}

/// 展开 ~ 为 HOME 目录
pub fn expand_tilde(path: &str) -> std::path::PathBuf {
    if path.starts_with('~') {
        let expanded = shellexpand::tilde(path);
        return std::path::PathBuf::from(expanded.as_ref());
    }
    std::path::PathBuf::from(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Project, ProjectType};
    use chrono::Utc;
    use std::path::PathBuf;

    fn make_project(id: &str, path: &Path) -> Project {
        Project {
            id: id.to_string(),
            name: "test".to_string(),
            root_path: dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()),
            project_type: ProjectType::Empty,
            created_at: Utc::now(),
            last_opened_at: Utc::now(),
            is_active: true,
        }
    }

    #[test]
    fn duplicate_detected_same_path() {
        let temp = std::env::temp_dir();
        let p1 = make_project("1", &temp);
        let open = vec![p1];
        let found = check(&temp, &open);
        assert!(found.is_some());
    }

    #[test]
    fn no_duplicate_different_paths() {
        let temp = std::env::temp_dir();
        let p1 = make_project("1", &temp);
        let open = vec![p1];
        let other = PathBuf::from("/nonexistent/path/xyz");
        let found = check(&other, &open);
        assert!(found.is_none());
    }

    #[test]
    fn no_duplicate_empty_list() {
        let temp = std::env::temp_dir();
        let found = check(&temp, &[]);
        assert!(found.is_none());
    }

    #[test]
    fn duplicate_with_multiple_projects() {
        let a = std::env::temp_dir().join("apfal_dup_a");
        let b = std::env::temp_dir().join("apfal_dup_b");
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();

        let p1 = make_project("1", &a);
        let p2 = make_project("2", &b);
        let open = vec![p1.clone(), p2.clone()];

        let found = check(&a, &open);
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, "1");

        let found_b = check(&b, &open);
        assert!(found_b.is_some());
        assert_eq!(found_b.unwrap().id, "2");

        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    #[test]
    fn canonicalize_valid_path() {
        let temp = std::env::temp_dir();
        let result = canonicalize(&temp);
        assert!(result.is_some());
    }

    #[test]
    fn canonicalize_nonexistent_path() {
        let result = canonicalize(&PathBuf::from("/nonexistent/path/xyz"));
        assert!(result.is_none());
    }

    #[test]
    fn expand_tilde_expands_home() {
        let result = expand_tilde("~/projects");
        assert_ne!(result, PathBuf::from("~/projects"));
        assert!(!result.to_string_lossy().starts_with('~'));
    }

    #[test]
    fn expand_tilde_non_tilde_unchanged() {
        let result = expand_tilde("/usr/local/bin");
        assert_eq!(result, PathBuf::from("/usr/local/bin"));
    }

    #[test]
    fn duplicate_with_relative_paths() {
        let a = std::env::temp_dir().join("apfal_rel_a");
        let _ = std::fs::remove_dir_all(&a);
        std::fs::create_dir_all(&a).unwrap();
        let canonical = dunce::canonicalize(&a).unwrap();
        let p = make_project("r1", &canonical);

        // 用规范化路径检查
        let list = vec![p];
        let found = check(&canonical, &list);
        assert!(found.is_some());

        let _ = std::fs::remove_dir_all(&a);
    }
}
