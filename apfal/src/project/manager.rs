use crate::errors::Result;
use crate::models::*;
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// 创建新项目——在磁盘上创建文件夹 + 返回 Project
pub fn create_project(params: CreateProjectParams) -> Result<Project> {
    let parent = PathBuf::from(&params.parent_path);

    if !parent.exists() {
        return Err(crate::errors::AppError::PathNotFound(
            params.parent_path,
        ));
    }
    if !parent.is_dir() {
        return Err(crate::errors::AppError::NotADirectory(
            params.parent_path,
        ));
    }

    let project_dir = parent.join(&params.name);
    if project_dir.exists() {
        return Err(crate::errors::AppError::ProjectAlreadyExists(
            project_dir.display().to_string(),
        ));
    }

    fs::create_dir_all(&project_dir)?;

    let now = Utc::now();
    Ok(Project {
        id: Uuid::new_v4().to_string(),
        name: params.name,
        root_path: dunce::canonicalize(project_dir)?,
        project_type: params.project_type,
        created_at: now,
        last_opened_at: now,
        is_active: true,
    })
}

/// 打开项目——先做重复检测，返回结果供前端决定
pub fn open_project(requested: &Path, open_projects: &[Project]) -> Result<OpenProjectResult> {
    if !requested.exists() {
        return Err(crate::errors::AppError::PathNotFound(
            requested.display().to_string(),
        ));
    }
    if !requested.is_dir() {
        return Err(crate::errors::AppError::NotADirectory(
            requested.display().to_string(),
        ));
    }

    let canonical = dunce::canonicalize(requested)?;

    // 1. 检查是否已在其他 IDE 窗口中打开
    if let Some(existing) = super::duplicate::check(&canonical, open_projects) {
        return Ok(OpenProjectResult::Duplicate {
            existing_project: existing.clone(),
            requested_path: canonical,
        });
    }

    // 2. 新建 Project 记录
    let name = canonical
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    let now = Utc::now();
    let project = Project {
        id: Uuid::new_v4().to_string(),
        name,
        root_path: canonical,
        project_type: ProjectType::Empty, // 打开已有目录默认 Empty
        created_at: now,
        last_opened_at: now,
        is_active: true,
    };

    Ok(OpenProjectResult::Success(project))
}

/// 关闭项目——从 open_projects 中移除
pub fn close_project(id: &str, open_projects: &mut Vec<Project>) -> Result<()> {
    let idx = open_projects
        .iter()
        .position(|p| p.id == id)
        .ok_or_else(|| crate::errors::AppError::ProjectNotFound(id.to_string()))?;
    open_projects.remove(idx);
    Ok(())
}

/// 通过路径查找已打开的项目（用于 focus 操作）
pub fn find_by_path<'a>(path: &Path, open_projects: &'a [Project]) -> Option<&'a Project> {
    let canonical = dunce::canonicalize(path).ok()?;
    open_projects.iter().find(|p| {
        dunce::canonicalize(&p.root_path)
            .map(|c| c == canonical)
            .unwrap_or(false)
    })
}

/// 通过 ID 查找已打开的项目
pub fn find_by_id<'a>(id: &str, open_projects: &'a [Project]) -> Option<&'a Project> {
    open_projects.iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn dummy_project(id: &str, path: &Path, name: &str) -> Project {
        Project {
            id: id.to_string(),
            name: name.to_string(),
            root_path: path.to_path_buf(),
            project_type: ProjectType::Empty,
            created_at: Utc::now(),
            last_opened_at: Utc::now(),
            is_active: true,
        }
    }

    // === create_project ===

    #[test]
    fn create_project_success() {
        let tmp = std::env::temp_dir().join("apfal_test_create");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let result = create_project(CreateProjectParams {
            name: "my-test-project".into(),
            parent_path: tmp.display().to_string(),
            project_type: ProjectType::React,
        });
        assert!(result.is_ok(), "创建失败: {:?}", result.err());
        let p = result.unwrap();
        assert_eq!(p.name, "my-test-project");
        assert_eq!(p.project_type, ProjectType::React);
        assert!(p.root_path.exists());
        assert!(p.root_path.is_dir());
        assert!(p.is_active);

        // clean
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn create_project_parent_not_found() {
        let result = create_project(CreateProjectParams {
            name: "test".into(),
            parent_path: "/nonexistent/path/xyz_12345".into(),
            project_type: ProjectType::Empty,
        });
        assert!(result.is_err());
        match result.unwrap_err() {
            crate::errors::AppError::PathNotFound(_) => {}
            e => panic!("Expected PathNotFound, got {:?}", e),
        }
    }

    #[test]
    fn create_project_parent_is_file() {
        let tmp = std::env::temp_dir().join("apfal_test_file.txt");
        std::fs::write(&tmp, "data").unwrap();
        let result = create_project(CreateProjectParams {
            name: "test".into(),
            parent_path: tmp.display().to_string(),
            project_type: ProjectType::Empty,
        });
        assert!(result.is_err());
        std::fs::remove_file(&tmp).ok();
    }

    #[test]
    fn create_project_already_exists() {
        let tmp = std::env::temp_dir().join("apfal_test_existing");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp.join("existing-dir")).unwrap();

        let result = create_project(CreateProjectParams {
            name: "existing-dir".into(),
            parent_path: tmp.display().to_string(),
            project_type: ProjectType::Empty,
        });
        assert!(result.is_err());

        let _ = std::fs::remove_dir_all(&tmp);
    }

    // === open_project ===

    #[test]
    fn open_project_existing_dir() {
        let tmp = std::env::temp_dir().join("apfal_test_open");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let result = open_project(&tmp, &[]);
        assert!(result.is_ok());
        match result.unwrap() {
            OpenProjectResult::Success(p) => {
                assert_eq!(p.name, tmp.file_name().unwrap().to_str().unwrap());
                assert!(p.is_active);
            }
            _ => panic!("Expected Success"),
        }

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn open_project_nonexistent() {
        let result = open_project(
            &std::path::PathBuf::from("/nonexistent/folder_abc_12345"),
            &[],
        );
        assert!(result.is_err());
    }

    #[test]
    fn open_project_duplicate_detected() {
        let tmp = std::env::temp_dir().join("apfal_test_dup");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let canonical = dunce::canonicalize(&tmp).unwrap();

        let existing = dummy_project("p1", &canonical, "already-open");

        let result = open_project(&tmp, &[existing.clone()]);
        assert!(result.is_ok());
        match result.unwrap() {
            OpenProjectResult::Duplicate { existing_project, .. } => {
                assert_eq!(existing_project.id, "p1");
            }
            other => panic!("Expected Duplicate, got {:?}", other),
        }

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn open_project_not_a_directory() {
        let tmp = std::env::temp_dir().join("apfal_test_f.txt");
        std::fs::write(&tmp, "hello").unwrap();
        let result = open_project(&tmp, &[]);
        assert!(result.is_err());
        std::fs::remove_file(&tmp).ok();
    }

    // === close_project ===

    #[test]
    fn close_project_success() {
        let tmp = std::env::temp_dir().join("apfal_test_close");
        let p = dummy_project("p-close", &tmp, "to-close");
        let mut open = vec![p.clone()];
        assert_eq!(open.len(), 1);

        let result = close_project("p-close", &mut open);
        assert!(result.is_ok());
        assert!(open.is_empty());
    }

    #[test]
    fn close_project_not_found() {
        let tmp = std::env::temp_dir().join("apfal_test_nf");
        let mut open = vec![dummy_project("a", &tmp, "a")];
        let result = close_project("non-existent-id", &mut open);
        assert!(result.is_err());
        assert_eq!(open.len(), 1);
    }

    // === find_by_path ===

    #[test]
    fn find_by_path_found() {
        let tmp = std::env::temp_dir().join("apfal_test_find_p");
        std::fs::create_dir_all(&tmp).unwrap();
        let canonical = dunce::canonicalize(&tmp).unwrap();
        let p = dummy_project("fp", &canonical, "find-me");
        let list = vec![p.clone()];
        let found = find_by_path(&tmp, &list);
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, "fp");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn find_by_path_not_found() {
        let tmp = std::env::temp_dir().join("apfal_test_find_nf");
        std::fs::create_dir_all(&tmp).unwrap();
        let other = std::env::temp_dir().join("apfal_test_other_nf");
        std::fs::create_dir_all(&other).unwrap();

        let p = dummy_project("x", &tmp, "x");
        let list = vec![p];
        let found = find_by_path(&other, &list);
        assert!(found.is_none());
        let _ = std::fs::remove_dir_all(&tmp);
        let _ = std::fs::remove_dir_all(&other);
    }

    // === find_by_id ===

    #[test]
    fn find_by_id_found() {
        let tmp = std::env::temp_dir().join("apfal_find_id");
        let p = dummy_project("abc123", &tmp, "x");
        let list = vec![p];
        let found = find_by_id("abc123", &list);
        assert!(found.is_some());
    }

    #[test]
    fn find_by_id_not_found() {
        let found = find_by_id("nothing", &[]);
        assert!(found.is_none());
    }

    // === 中文路径兼容 ===

    #[test]
    fn create_project_chinese_path() {
        let tmp = std::env::temp_dir().join("apfal_中文测试");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let result = create_project(CreateProjectParams {
            name: "我的项目".into(),
            parent_path: tmp.display().to_string(),
            project_type: ProjectType::Empty,
        });
        assert!(result.is_ok(), "中文路径创建失败: {:?}", result.err());
        let p = result.unwrap();
        assert_eq!(p.name, "我的项目");

        let _ = std::fs::remove_dir_all(&tmp);
    }

    // === 跨类型创建 ===

    #[test]
    fn create_project_all_types() {
        let tmp = std::env::temp_dir().join("apfal_types");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        for (name, ptype) in [
            ("empty-proj", ProjectType::Empty),
            ("react-app", ProjectType::React),
            ("py-app", ProjectType::Python),
        ] {
            let result = create_project(CreateProjectParams {
                name: name.into(),
                parent_path: tmp.display().to_string(),
                project_type: ptype.clone(),
            });
            assert!(result.is_ok(), "{name}: {:?}", result.err());
            let p = result.unwrap();
            assert_eq!(p.project_type, ptype);
            // 验证文件夹已创建
            assert!(p.root_path.exists());
        }

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
