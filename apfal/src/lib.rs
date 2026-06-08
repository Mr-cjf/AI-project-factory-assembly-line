use crate::service::ProjectService;
use crate::windows::WindowManager;
use std::sync::Mutex;
use tauri::{Emitter, Manager};

mod errors;
pub mod lang;
pub mod models;
pub mod project;
mod service;
mod theme;
mod windows;

type ServiceState = Mutex<ProjectService>;
type WindowState = Mutex<WindowManager>;

// ═══════════════════════════════════════════
// Tauri Commands — ProjectService + WindowManager 的薄壳
// ═══════════════════════════════════════════

fn emit_snapshot(app: &tauri::AppHandle, svc: &ServiceState) {
    let snapshot = svc.lock().unwrap().snapshot();
    // 广播到所有窗口（前端通过 listen('state-update') 接收）
    let _ = app.emit("state-update", &snapshot);
}

#[tauri::command]
fn get_state(svc: tauri::State<ServiceState>) -> models::AppStateSnapshot {
    svc.lock().unwrap().snapshot()
}

#[tauri::command]
fn create_project(
    params: models::CreateProjectParams,
    svc: tauri::State<ServiceState>,
    win_mgr: tauri::State<WindowState>,
    app: tauri::AppHandle,
) -> Result<models::Project, String> {
    let project = svc.lock().unwrap().create_project(params).map_err(|e| e.to_string())?;

    let pid = project.id.clone();
    let pname = project.name.clone();
    let _ = win_mgr.lock().unwrap().open_project_window(&app, &pid, &pname);

    emit_snapshot(&app, &svc);
    Ok(project)
}

#[tauri::command]
fn open_project(
    params: models::OpenProjectParams,
    svc: tauri::State<ServiceState>,
    win_mgr: tauri::State<WindowState>,
    app: tauri::AppHandle,
) -> Result<models::OpenProjectResult, String> {
    let result = svc.lock().unwrap().open_project(&params.path).map_err(|e| e.to_string())?;

    if let models::OpenProjectResult::Success(ref project) = result {
        let pid = project.id.clone();
        let pname = project.name.clone();
        let _ = win_mgr.lock().unwrap().open_project_window(&app, &pid, &pname);
    }

    emit_snapshot(&app, &svc);
    Ok(result)
}

#[tauri::command]
fn switch_to_project(
    project_id: String,
    svc: tauri::State<ServiceState>,
    win_mgr: tauri::State<WindowState>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    svc.lock().unwrap().switch_to_project(&project_id).map_err(|e| e.to_string())?;
    let _ = win_mgr.lock().unwrap().focus_project_window(&app, &project_id);
    emit_snapshot(&app, &svc);
    Ok(())
}

#[tauri::command]
fn open_anyway(
    path: String,
    svc: tauri::State<ServiceState>,
    win_mgr: tauri::State<WindowState>,
    app: tauri::AppHandle,
) -> Result<models::Project, String> {
    let project = svc.lock().unwrap().open_anyway(&path).map_err(|e| e.to_string())?;

    let pid = project.id.clone();
    let pname = project.name.clone();
    let _ = win_mgr.lock().unwrap().open_project_window(&app, &pid, &pname);

    emit_snapshot(&app, &svc);
    Ok(project)
}

#[tauri::command]
fn close_project(
    project_id: String,
    svc: tauri::State<ServiceState>,
    win_mgr: tauri::State<WindowState>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    svc.lock().unwrap().close_project(&project_id).map_err(|e| e.to_string())?;
    let _ = win_mgr.lock().unwrap().close_project_window(&app, &project_id);
    emit_snapshot(&app, &svc);
    Ok(())
}

#[tauri::command]
fn toggle_language(
    svc: tauri::State<ServiceState>,
    app: tauri::AppHandle,
) -> Result<models::Language, String> {
    let lang = svc.lock().unwrap().toggle_language();
    emit_snapshot(&app, &svc);
    Ok(lang)
}

#[tauri::command]
fn get_recent_projects(svc: tauri::State<ServiceState>) -> Vec<models::RecentProjectEntry> {
    svc.lock().unwrap().get_recent_projects()
}

#[tauri::command]
fn remove_recent_project(path: String, svc: tauri::State<ServiceState>) -> Result<(), String> {
    svc.lock().unwrap()
        .remove_recent_project(&std::path::PathBuf::from(&path))
        .map_err(|e| e.to_string())
}

/// 读取文件内容（给前端编辑器用）
#[tauri::command]
fn read_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| format!("读取文件失败: {}", e))
}

#[tauri::command]
fn write_file(path: String, content: String) -> Result<(), String> {
    if let Some(parent) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {}", e))?;
    }
    std::fs::write(&path, &content).map_err(|e| format!("写入文件失败: {}", e))
}

/// 读取目录内容（给前端文件树用）
#[derive(serde::Serialize)]
struct DirEntry {
    name: String,
    is_dir: bool,
}

#[tauri::command]
fn read_dir(path: String) -> Result<Vec<DirEntry>, String> {
    let p = std::path::Path::new(&path);
    if !p.is_dir() {
        return Err("不是有效目录".into());
    }
    let mut entries: Vec<DirEntry> = std::fs::read_dir(p)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                return None;
            }
            Some(DirEntry {
                is_dir: e.file_type().ok()?.is_dir(),
                name,
            })
        })
        .collect();
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
    Ok(entries)
}

#[tauri::command]
async fn pick_folder(app: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let path = app.dialog().file().blocking_pick_folder();
    Ok(path.map(|p| p.to_string()))
}

// ═══════════════════════════════════════════
// 入口
// ═══════════════════════════════════════════

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(ServiceState::new(ProjectService::new()))
        .manage(WindowState::new(WindowManager::new()))
        .invoke_handler(tauri::generate_handler![
            get_state,
            create_project,
            open_project,
            switch_to_project,
            open_anyway,
            close_project,
            toggle_language,
            get_recent_projects,
            remove_recent_project,
            read_file,
            write_file,
            read_dir,
            pick_folder,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            app.state::<WindowState>().lock().unwrap().show_welcome(&handle)
        })
        .run(tauri::generate_context!())
        .expect("启动 Project Foundry 失败");
}
