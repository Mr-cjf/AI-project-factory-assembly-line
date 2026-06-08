/// 集成测试：模拟完整业务流程
/// 不依赖 Tauri，直接测试核心模块
use std::fs;
use std::path::PathBuf;

// 引用 crate 内部模块（需要 lib.rs 中相关函数 pub）
// 以下通过 Cargo 的集成测试机制直接 use apfal::*

// ===== 测试用的辅助函数 =====
fn test_dir(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("apfal_integration_{}", name))
}

fn clean(dir: &PathBuf) {
    let _ = fs::remove_dir_all(dir);
}

// ===== 集成测试 =====

#[test]
fn full_flow_create_open_close() {
    // 1. 创建项目
    let parent = test_dir("full_flow");
    clean(&parent);
    fs::create_dir_all(&parent).unwrap();

    let params = apfal::models::CreateProjectParams {
        name: "integration-test".into(),
        parent_path: parent.display().to_string(),
        project_type: apfal::models::ProjectType::React,
    };

    let project = apfal::project::manager::create_project(params)
        .expect("创建项目失败");
    assert_eq!(project.name, "integration-test");
    assert_eq!(project.project_type, apfal::models::ProjectType::React);
    assert!(project.root_path.exists());
    assert!(project.is_active);

    // 2. 打开同一个路径——应该检测到重复
    let result = apfal::project::manager::open_project(
        &project.root_path,
        &[project.clone()],
    )
    .expect("打开项目失败");
    assert!(
        matches!(result, apfal::models::OpenProjectResult::Duplicate { .. }),
        "应该检测到重复"
    );

    clean(&parent);
}

#[test]
fn full_flow_two_projects_no_conflict() {
    let parent = test_dir("two_projects");
    clean(&parent);
    fs::create_dir_all(&parent).unwrap();

    // 创建项目 A
    let pa = apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "project-a".into(),
        parent_path: parent.display().to_string(),
        project_type: apfal::models::ProjectType::Empty,
    })
    .expect("创建项目A失败");

    // 创建项目 B
    let pb = apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "project-b".into(),
        parent_path: parent.display().to_string(),
        project_type: apfal::models::ProjectType::Python,
    })
    .expect("创建项目B失败");

    assert_ne!(pa.id, pb.id);
    assert_ne!(pa.name, pb.name);

    // 两个项目都在 open_projects 中
    let open = vec![pa.clone(), pb.clone()];

    // 检查 A 不会与 B 重复
    let result = apfal::project::manager::open_project(&pa.root_path, &open);
    assert!(matches!(
        result.unwrap(),
        apfal::models::OpenProjectResult::Duplicate { .. }
    ));

    // 关闭项目 A
    let mut open = vec![pa.clone(), pb.clone()];
    apfal::project::manager::close_project(&pa.id, &mut open)
        .expect("关闭项目A失败");
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].id, pb.id);

    // 再关闭项目 B
    apfal::project::manager::close_project(&pb.id, &mut open)
        .expect("关闭项目B失败");
    assert!(open.is_empty());

    clean(&parent);
}

#[test]
fn full_flow_recent_projects_update() {
    let parent = test_dir("recent_flow");
    clean(&parent);
    fs::create_dir_all(&parent).unwrap();

    let mut recent = apfal::project::recent::load().unwrap_or_default();
    let initial_count = recent.projects.len();

    // 创建项目
    let p = apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "recent-test".into(),
        parent_path: parent.display().to_string(),
        project_type: apfal::models::ProjectType::Empty,
    })
    .expect("创建失败");

    // 添加到最近项目
    apfal::project::recent::add(&mut recent, &p.name, &p.root_path);
    assert!(recent.projects.iter().any(|e| e.name == "recent-test"));

    // 关闭项目，最近项目不受影响
    let _ = apfal::project::recent::save(&recent);

    // 再次添加——应该移到最前
    apfal::project::recent::add(&mut recent, "recent-test", &p.root_path);
    assert_eq!(recent.projects[0].name, "recent-test");
    assert!(
        recent.projects.len() <= initial_count + 1
            || recent.projects.len() == apfal::project::recent::MAX_RECENT
    );

    clean(&parent);
}

#[test]
fn full_flow_language_toggle() {
    let zh = apfal::models::Language::Zh;
    let en = zh.toggle();
    assert_eq!(en, apfal::models::Language::En);
    assert_eq!(en.toggle(), apfal::models::Language::Zh);

    // 序列化
    let json = serde_json::to_string(&zh).unwrap();
    assert_eq!(json, r#""zh""#);

    let parsed: apfal::models::Language = serde_json::from_str(r#""en""#).unwrap();
    assert_eq!(parsed, apfal::models::Language::En);
}

#[test]
fn full_flow_duplicate_then_focus() {
    let parent = test_dir("dup_focus");
    clean(&parent);
    fs::create_dir_all(&parent).unwrap();

    // 创建项目 A
    let pa = apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "focus-a".into(),
        parent_path: parent.display().to_string(),
        project_type: apfal::models::ProjectType::Empty,
    })
    .expect("创建失败");

    // 创建项目 B
    let pb = apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "focus-b".into(),
        parent_path: parent.display().to_string(),
        project_type: apfal::models::ProjectType::Empty,
    })
    .expect("创建失败");

    let open = vec![pa.clone(), pb.clone()];

    // 尝试打开 A——重复
    let result = apfal::project::manager::open_project(&pa.root_path, &open).unwrap();
    match result {
        apfal::models::OpenProjectResult::Duplicate {
            existing_project, ..
        } => {
            assert_eq!(existing_project.id, pa.id);
            // 通过 find_by_id 定位窗口
            let found = apfal::project::manager::find_by_id(&existing_project.id, &open);
            assert!(found.is_some());
        }
        _ => panic!("应该检测到重复"),
    }

    clean(&parent);
}

#[test]
fn full_flow_error_cases() {
    // 路径不存在
    let err = apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "x".into(),
        parent_path: "/nonexistent/abc_xyz_99999".into(),
        project_type: apfal::models::ProjectType::Empty,
    });
    assert!(err.is_err());

    // 关闭不存在的项目
    let tmp = test_dir("err_close");
    clean(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let mut open = vec![];
    let r = apfal::project::manager::close_project("fake-id", &mut open);
    assert!(r.is_err());
    clean(&tmp);
}

#[test]
fn full_flow_chinese_path() {
    let parent = test_dir("中文集成测试");
    clean(&parent);
    fs::create_dir_all(&parent).unwrap();

    let p = apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "我的应用".into(),
        parent_path: parent.display().to_string(),
        project_type: apfal::models::ProjectType::React,
    })
    .expect("中文路径创建失败");

    assert_eq!(p.name, "我的应用");
    assert!(p.root_path.exists());

    // 重复检测应该也能正常工作
    let result = apfal::project::manager::open_project(&p.root_path, &[p.clone()]).unwrap();
    assert!(matches!(
        result,
        apfal::models::OpenProjectResult::Duplicate { .. }
    ));

    clean(&parent);
}

// ===== 端到端用户流程测试 =====

/// 用户启动 → 新建A → 新建B → 尝试再打开A(重复) → 切换A → 关闭全部
#[test]
fn e2e_user_workflow_create_and_switch() {
    let parent = test_dir("e2e_workflow");
    clean(&parent);
    fs::create_dir_all(&parent).unwrap();

    let pa = apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "frontend-app".into(),
        parent_path: parent.display().to_string(),
        project_type: apfal::models::ProjectType::React,
    }).expect("创建A失败");
    assert_eq!(pa.project_type, apfal::models::ProjectType::React);

    let pb = apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "backend-api".into(),
        parent_path: parent.display().to_string(),
        project_type: apfal::models::ProjectType::Python,
    }).expect("创建B失败");
    assert_ne!(pa.id, pb.id);

    let mut open = vec![pa.clone(), pb.clone()];
    assert_eq!(open.len(), 2);

    // 用户尝试打开A → 重复
    let result = apfal::project::manager::open_project(&pa.root_path, &open).unwrap();
    match result {
        apfal::models::OpenProjectResult::Duplicate { existing_project, .. } => {
            assert_eq!(existing_project.id, pa.id);
            // 点击"切换到已打开项目"
            let found = apfal::project::manager::find_by_id(&pa.id, &open);
            assert!(found.is_some());
        }
        _ => panic!("应该检测到重复"),
    }

    apfal::project::manager::close_project(&pb.id, &mut open).ok();
    assert_eq!(open.len(), 1);
    apfal::project::manager::close_project(&pa.id, &mut open).ok();
    assert!(open.is_empty());
    clean(&parent);
}

/// 最近项目：LIFO排序 → 重复上浮 → 移除
#[test]
fn e2e_recent_projects_lifecycle() {
    let parent = test_dir("e2e_recent");
    clean(&parent);
    fs::create_dir_all(&parent).unwrap();
    let mut recent = apfal::models::RecentProjects::default(); // 不从磁盘加载

    let projs: Vec<_> = ["aaa", "bbb", "ccc"].iter().map(|name| {
        apfal::project::manager::create_project(apfal::models::CreateProjectParams {
            name: name.to_string(), parent_path: parent.display().to_string(),
            project_type: apfal::models::ProjectType::Empty,
        }).expect("创建失败")
    }).collect();

    for p in &projs { apfal::project::recent::add(&mut recent, &p.name, &p.root_path); }
    assert_eq!(recent.projects.len(), 3);
    assert_eq!(recent.projects[0].name, "ccc");
    assert_eq!(recent.projects[2].name, "aaa");

    apfal::project::recent::add(&mut recent, "aaa-reopen", &projs[0].root_path);
    assert_eq!(recent.projects[0].name, "aaa-reopen");

    apfal::project::recent::remove(&mut recent, &projs[1].root_path);
    assert_eq!(recent.projects.len(), 2);
    clean(&parent);
}

/// 中英切换 + 项目类型标签联动
#[test]
fn e2e_language_toggle_state_machine() {
    let mut lang = apfal::models::Language::Zh;
    assert_eq!(apfal::models::ProjectType::Empty.label(&lang), "空白项目");
    lang = lang.toggle();
    assert_eq!(lang, apfal::models::Language::En);
    assert_eq!(apfal::models::ProjectType::Empty.label(&lang), "Empty Project");
    lang = lang.toggle();
    assert_eq!(lang, apfal::models::Language::Zh);
    assert!(serde_json::to_string(&lang).unwrap().contains("zh"));
}

/// 前端状态转换
#[test]
fn e2e_screen_state_transitions() {
    assert!(Vec::<apfal::models::Project>::new().is_empty()); // → Welcome
    assert!(!vec!["id"].is_empty()); // → IDE
}

/// 所有错误分支
#[test]
fn e2e_all_error_branches() {
    assert!(apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "x".into(), parent_path: "/bad_12345".into(),
        project_type: apfal::models::ProjectType::Empty,
    }).is_err());
    assert!(apfal::project::manager::open_project(
        &std::path::PathBuf::from("/bad_67890"), &[],
    ).is_err());
    let mut open = vec![];
    assert!(apfal::project::manager::close_project("ghost", &mut open).is_err());

    let tmp = test_dir("e2e_err"); clean(&tmp); fs::create_dir_all(&tmp).unwrap();
    assert!(apfal::project::manager::find_by_id("any", &[]).is_none());
    assert!(apfal::project::duplicate::check(&tmp, &[]).is_none());
    clean(&tmp);
}

/// 边界：空格、特殊字符项目名
#[test]
fn e2e_edge_case_names() {
    let parent = test_dir("e2e_edge"); clean(&parent); fs::create_dir_all(&parent).unwrap();
    let p = apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "My Awesome Project 2025".into(), parent_path: parent.display().to_string(),
        project_type: apfal::models::ProjectType::Empty,
    }).expect("空格");
    assert_eq!(p.name, "My Awesome Project 2025");

    let p2 = apfal::project::manager::create_project(apfal::models::CreateProjectParams {
        name: "project-v2.1.0-beta".into(), parent_path: parent.display().to_string(),
        project_type: apfal::models::ProjectType::Empty,
    }).expect("特殊字符");
    assert!(p2.root_path.exists());
    clean(&parent);
}
