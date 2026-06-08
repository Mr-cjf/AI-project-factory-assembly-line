# Project Foundry — Rust 实现计划

> **设计稿**: `pencil/ide-app.pen`（5 屏 / 8 组件 / 20 个设计 Token）
> **技术栈**: Tauri 2.x + Rust + React 18 + TypeScript
> **目标**: 跨平台桌面 IDE 应用（类 IntelliJ IDEA），以文件夹为项目起点，禁止重复打开同名文件夹

---

## 一、UI 设计稿对照

| 屏幕 | Pencil Frame ID | 尺寸 | 功能 |
|------|-----------------|------|------|
| Welcome Screen | `Wrj7e` | 1440×900 | 入口页，打开/新建项目，最近项目列表 |
| Main IDE Window | `eZD7W` | 1440×900 | 菜单栏+工具栏+项目面板+编辑区+状态栏 |
| New Project Dialog | `xEku9` | Modal | 项目名称+路径+类型选择 |
| Open Project Dialog | `uSFbG` | Modal | 路径输入+文件夹浏览 |
| Duplicate Warning | `XDVj5` | Modal | 重复项目警告 |

### 设计 Token（从 .pen 提取，写入 `tailwind.config.ts`）

```
颜色: accent(#7aa2f7), bg(#1a1b26), panel(#16161e), card(#24283b),
      border(#414868), text-primary(#a9b1d6), text-muted(#787c99),
      red(#f7768e), green(#73daca), yellow(#e0af68), purple(#bb9af7), cyan(#7dcfff)
间距: xs=4, sm=8, md=12, lg=16, xl=24, 2xl=32
圆角: sm=4, md=8, lg=12
字体: sans('Segoe UI','Microsoft YaHei'), mono('Consolas','JetBrains Mono')
主题: dark / light 双模式
```

---

## 二、技术架构

```
┌─────────────────────────────────────────────────┐
│                  Tauri Shell                      │
│  ┌──────────────────┐  ┌──────────────────────┐ │
│  │   React Frontend  │  │    Rust Backend       │ │
│  │   (TypeScript)    │◄─┤    (Tauri Commands)   │ │
│  │                   │  │                       │ │
│  │  • Welcome Page   │  │  • project_manager    │ │
│  │  • Main IDE       │  │  • folder_watcher     │ │
│  │  • Dialog Modals  │  │  • recent_projects    │ │
│  │  • Language i18n  │  │  • lang_prefs         │ │
│  └──────────────────┘  └──────────────────────┘ │
└─────────────────────────────────────────────────┘
```

前端用 React + Tailwind CSS，后端用 Tauri Command 暴露 Rust API。
前后端通过 Tauri IPC（`invoke`）通信。

---

## 三、Rust 后端 Crate 设计

在 `agent-deck-backend/` workspace 新增 1 个 crate：

### `crates/project-manager/`

```
crates/project-manager/
├── Cargo.toml
└── src/
    ├── lib.rs              # crate 入口，注册 Tauri commands
    ├── models.rs           # 数据模型
    ├── manager.rs          # 项目管理核心逻辑
    ├── recent.rs           # 最近项目持久化
    ├── duplicate.rs        # 重复检测
    ├── lang.rs             # 语言偏好管理
    └── errors.rs           # 错误类型定义
```

**依赖**: `serde`, `serde_json`, `thiserror`, `chrono`, `tauri`（仅 command 层）
**可选**: `shellexpand`（路径展开）, `dunce`（路径规范化）

---

## 四、核心数据模型 (`models.rs`)

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 项目实例
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    /// 唯一标识 (UUID v4)
    pub id: String,
    /// 项目名称（默认取文件夹名）
    pub name: String,
    /// 项目根目录（绝对路径，规范化）
    pub root_path: PathBuf,
    /// 项目类型
    pub project_type: ProjectType,
    /// 创建时间
    pub created_at: DateTime<Utc>,
    /// 最后打开时间
    pub last_opened_at: DateTime<Utc>,
    /// 是否为当前活跃项目
    pub is_active: bool,
}

/// 项目类型（对应 UI 选择器：空白 / React / Python）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProjectType {
    Empty,
    React,
    Python,
    // 可扩展: Rust, Go, Node 等
}

impl ProjectType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::React => "react",
            Self::Python => "python",
        }
    }

    pub fn display_name(&self, lang: &Language) -> &'static str {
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

/// 最近项目记录（持久化到磁盘）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentProjects {
    pub projects: Vec<RecentProjectEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentProjectEntry {
    pub name: String,
    pub path: PathBuf,
    pub last_opened_at: DateTime<Utc>,
}

/// 语言偏好
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Language {
    #[serde(rename = "zh")]
    Zh,
    #[serde(rename = "en")]
    En,
}

impl Default for Language {
    fn default() -> Self {
        // 根据系统 locale 自动检测，默认中文
        Self::Zh
    }
}

/// 新建项目参数（前端 → 后端）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProjectParams {
    pub name: String,
    pub parent_path: String,    // 父目录
    pub project_type: ProjectType,
}

/// 打开项目参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenProjectParams {
    pub path: String,
}

/// 打开项目结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OpenProjectResult {
    /// 成功打开
    Success(Project),
    /// 检测到重复
    Duplicate {
        existing_project: Project,
        requested_path: PathBuf,
    },
}

/// 项目管理器状态（全局状态）
#[derive(Debug, Clone, Default)]
pub struct ProjectManagerState {
    /// 当前打开的所有项目
    pub open_projects: Vec<Project>,
    /// 当前活跃项目（在 IDE 主窗口显示的那个）
    pub active_project_id: Option<String>,
}
```

---

## 五、核心业务逻辑

### 5.1 项目管理器 (`manager.rs`)

```rust
pub struct ProjectManager {
    /// 已打开项目列表（内存中）
    open_projects: Vec<Project>,
    /// 最大同时打开项目数
    max_open: usize,
}
```

**核心方法**：

| 方法 | 功能 |
|------|------|
| `create_project(params) -> Result<Project>` | 创建新项目文件夹 + 返回 Project |
| `open_project(path) -> OpenProjectResult` | 打开项目，含重复检测 |
| `close_project(id)` | 关闭指定项目 |
| `switch_to_project(id)` | 切换到已打开的项目（用于重复警告对话框） |
| `list_open_projects() -> Vec<&Project>` | 列出所有已打开项目 |
| `get_active_project() -> Option<&Project>` | 获取当前活跃项目 |

### 5.2 重复检测 (`duplicate.rs`)

```rust
/// 检查文件夹是否已被任何已打开项目使用
/// 使用路径规范化比较（而非字符串比较）
pub fn check_duplicate(
    requested_path: &Path,
    open_projects: &[Project],
) -> Option<&Project> {
    let canonical_requested = canonicalize_path(requested_path);
    open_projects.iter().find(|p| {
        canonicalize_path(&p.root_path) == canonical_requested
    })
}

/// 路径规范化：
/// 1. 展开 ~ 为用户目录
/// 2. 转为绝对路径
/// 3. Windows: 统一大小写和分隔符
/// 4. 解析符号链接
fn canonicalize_path(path: &Path) -> PathBuf {
    // 先用 shellexpand 展开 ~，再 canonicalize
    // 跨平台兼容: Windows 用 \\ 转 /
}
```

**关键约束**：
- 禁止同一文件夹打开两次（核心需求）
- 大小写不敏感比较（Windows/macOS）
- 支持符号链接解析后的真实路径比较

### 5.3 最近项目 (`recent.rs`)

存储位置：`{app_data_dir}/recent_projects.json`

```rust
pub struct RecentProjectsStore {
    data_dir: PathBuf,
    max_entries: usize,  // 默认 10
}

impl RecentProjectsStore {
    /// 从磁盘加载
    pub fn load() -> Result<RecentProjects>;
    /// 添加或更新条目（移到最前），超过上限删最旧
    pub fn add_or_update(&mut self, name: &str, path: &Path);
    /// 移除条目
    pub fn remove(&mut self, path: &Path);
    /// 持久化到磁盘
    pub fn save(&self) -> Result<()>;
    /// 获取最近列表（按时间倒序）
    pub fn list(&self) -> &[RecentProjectEntry];
}
```

### 5.4 语言管理 (`lang.rs`)

```rust
pub struct LanguageManager {
    current: Language,
    prefs_file: PathBuf,
}

impl LanguageManager {
    pub fn load() -> Result<Self>;
    pub fn toggle(&mut self) -> Language;      // 切换中/英
    pub fn current(&self) -> &Language;
    pub fn save(&self) -> Result<()>;
}
```

**存储**: `{app_data_dir}/preferences.json` 中 `{ "language": "zh" | "en" }`

**前端联动**: 语言变更后 Tauri 发送事件 `language-changed`，React 端 `useI18n()` hook 自动切换。

---

## 六、Tauri Commands（前后端 IPC 接口）

在 `lib.rs` 中注册以下 commands：

```rust
// === 项目管理 ===

#[tauri::command]
async fn create_project(params: CreateProjectParams) -> Result<Project, String>;

#[tauri::command]
async fn open_project(params: OpenProjectParams) -> Result<OpenProjectResult, String>;

#[tauri::command]
async fn close_project(project_id: String) -> Result<(), String>;

#[tauri::command]
async fn switch_to_project(project_id: String) -> Result<(), String>;

#[tauri::command]
async fn list_open_projects() -> Result<Vec<Project>, String>;

#[tauri::command]
async fn get_active_project() -> Result<Option<Project>, String>;

// === 最近项目 ===

#[tauri::command]
async fn get_recent_projects() -> Result<Vec<RecentProjectEntry>, String>;

#[tauri::command]
async fn remove_recent_project(path: String) -> Result<(), String>;

// === 语言偏好 ===

#[tauri::command]
async fn get_language() -> Result<Language, String>;

#[tauri::command]
async fn toggle_language() -> Result<Language, String>;
```

**状态管理**: 使用 `tauri::State<Mutex<ProjectManager>>` 注入全局状态。

---

## 七、前端组件树（React）

```
App
├── WelcomePage                    # 对应 Welcome Screen (Wrj7e)
│   ├── LogoArea
│   ├── ActionButtons
│   │   ├── BtnSecondary ("打开项目")
│   │   └── BtnPrimary ("新建项目")
│   ├── Divider
│   ├── RecentProjectsList
│   │   └── RecentProjectItem[]   # 最多 10 条
│   └── VersionInfo
│
├── MainIDE                        # 对应 Main IDE Window (eZD7W)
│   ├── MenuBar
│   │   ├── MenuItem ("文件")
│   │   └── LangToggle ("EN 中")
│   ├── Toolbar
│   │   └── ToolButton[] (6 个图标按钮)
│   ├── Body
│   │   ├── ProjectPanel           # 左侧栏
│   │   │   ├── PanelHeader ("项目文件")
│   │   │   ├── ProjectHeader (项目名 + 折叠箭头)
│   │   │   └── FileTree
│   │   │       └── TreeItem[]    # 递归组件
│   │   └── EditorArea
│   │       ├── TabBar
│   │       │   └── TabItem[]
│   │       └── EditorBody
│   │           ├── Gutter (行号)
│   │           └── CodeArea
│   └── StatusBar
│       ├── ProjectPath
│       ├── GitBranch
│       ├── Encoding
│       └── CursorPosition
│
├── NewProjectDialog                # Modal (xEku9)
│   ├── DialogCard
│   │   ├── Title ("新建项目")
│   │   ├── InputField (项目名称)
│   │   ├── InputField + BrowseBtn (项目位置)
│   │   ├── ProjectTypeSelector
│   │   └── ActionButtons (取消 + 创建)
│
├── OpenProjectDialog               # Modal (uSFbG)
│   ├── DialogCard
│   │   ├── Title ("打开项目")
│   │   ├── InputField + BrowseBtn (文件夹路径)
│   │   ├── FolderBrowser
│   │   └── ActionButtons (取消 + 打开)
│
└── DuplicateWarningDialog          # Modal (XDVj5)
    ├── DialogCard
    │   ├── WarningIcon (⚠)
    │   ├── Title ("项目重复")
    │   ├── WarningMessage
    │   ├── DuplicateInfoBox
    │   └── ActionButtons (切换/仍然打开/取消)
```

---

## 八、前端状态管理

```typescript
// 全局状态 (React Context + useReducer)
interface AppState {
  // 当前屏幕
  currentScreen: 'welcome' | 'ide';
  // 已打开项目列表
  openProjects: Project[];
  // 活跃项目 ID
  activeProjectId: string | null;
  // 最近项目列表
  recentProjects: RecentProjectEntry[];
  // 当前语言
  language: 'zh' | 'en';
  // 对话框状态
  dialog: {
    newProjectOpen: boolean;
    openProjectOpen: boolean;
    duplicateWarning: {
      open: boolean;
      existingProject?: Project;
      requestedPath?: string;
    };
  };
}
```

**状态流转**：
```
Welcome ──[新建项目]──→ NewProjectDialog ──[创建]──→ MainIDE
Welcome ──[打开项目]──→ OpenProjectDialog
                           ├──[打开]──→ MainIDE
                           └──[重复]──→ DuplicateWarningDialog
                                            ├──[切换]──→ MainIDE (已有项目)
                                            ├──[仍然打开]──→ MainIDE (忽略警告)
                                            └──[取消]──→ OpenProjectDialog
```

---

## 九、实施阶段

### Phase 1: 项目骨架 + 设计系统落地（2-3 天）

1. 在 `agent-deck-backend/` 创建 `crates/project-manager/`
2. 实现 `models.rs` 全部数据模型
3. 实现 `errors.rs` 错误类型
4. 搭建 Tauri 2.x 前端骨架（React + Tailwind）
5. 将设计 Token 写入 `tailwind.config.ts`（dark/light 双主题）
6. 实现基础 UI 组件（Button, InputField, Modal, DialogCard）

**产出**: 可编译运行的空白 Tauri 窗口，基础组件就绪

### Phase 2: 项目管理核心逻辑（2-3 天）

1. 实现 `manager.rs` — 项目 CRUD
2. 实现 `duplicate.rs` — 路径规范化 + 重复检测
3. 实现 `recent.rs` — 最近项目 JSON 持久化
4. 实现 `lang.rs` — 语言偏好
5. 注册全部 Tauri Commands
6. 编写 Rust 单元测试

**产出**: 所有 backend 功能可用，可通过 Tauri IPC 调用

### Phase 3: Welcome Screen + 对话框（2 天）

1. 实现 WelcomePage 组件（对应设计稿 `Wrj7e`）
2. 实现 RecentProjectsList（加载 `get_recent_projects`）
3. 实现 NewProjectDialog（调用 `create_project`）
4. 实现 OpenProjectDialog（调用 `open_project`）
5. 实现 DuplicateWarningDialog（处理重复结果）
6. 前后端联调

**产出**: 完整 Welcome → 新建/打开 → Main IDE 流程

### Phase 4: Main IDE Window（3-4 天）

1. 实现 MenuBar + LangToggle（调用 `toggle_language`）
2. 实现 Toolbar（占位功能按钮）
3. 实现 ProjectPanel + FileTree（基于项目文件夹递归渲染）
4. 实现 EditorArea（TabBar + 基础代码显示）
5. 实现 StatusBar（绑定项目路径/分支/行列号）
6. 语言切换全局联动（中/英即时切换）

**产出**: 完整 IDE 主界面，中英切换可用

### Phase 5: 集成测试 + 跨平台打包（2 天）

1. Rust 单元测试 + 集成测试
2. 前端 e2e 测试（模拟用户操作流程）
3. Windows/macOS/Linux 三平台 Tauri 构建验证
4. 反复打开同一文件夹 → 确认 Duplicate Warning 弹出
5. 路径特殊字符测试（中文路径、空格路径）

**产出**: 可发布的三平台安装包

---

## 十、关键文件路径

```
agent-deck-backend/
└── crates/
    └── project-manager/
        ├── Cargo.toml
        └── src/
            ├── lib.rs           # Tauri command 注册
            ├── models.rs        # Project, ProjectType, Language 等
            ├── manager.rs       # ProjectManager 核心逻辑
            ├── recent.rs        # 最近项目持久化
            ├── duplicate.rs     # 路径规范化 + 重复检测
            ├── lang.rs          # 语言偏好管理
            └── errors.rs        # thiserror 错误定义

agent-deck-frontend/agent-deck-tauri-app-pc/
└── src/
    ├── App.tsx                  # 路由 + 全局状态 Provider
    ├── state/
    │   └── appState.ts         # AppState 类型 + useReducer
    ├── i18n/
    │   ├── zh.ts               # 中文翻译表
    │   ├── en.ts               # 英文翻译表
    │   └── useI18n.ts          # i18n hook (监听 language-changed 事件)
    ├── screens/
    │   ├── WelcomePage.tsx     # 欢迎页
    │   └── MainIDE.tsx         # IDE 主界面
    ├── components/
    │   ├── ui/                 # 基础 UI 组件
    │   │   ├── Button.tsx      # (primary/secondary/danger)
    │   │   ├── InputField.tsx
    │   │   ├── Modal.tsx
    │   │   ├── DialogCard.tsx
    │   │   ├── TreeItem.tsx
    │   │   ├── TabItem.tsx
    │   │   └── StatusBar.tsx
    │   ├── dialogs/
    │   │   ├── NewProjectDialog.tsx
    │   │   ├── OpenProjectDialog.tsx
    │   │   └── DuplicateWarningDialog.tsx
    │   └── ide/
    │       ├── MenuBar.tsx
    │       ├── Toolbar.tsx
    │       ├── ProjectPanel.tsx
    │       ├── EditorArea.tsx
    │       └── FileTree.tsx
    └── styles/
        └── tailwind.config.ts  # 设计 Token 映射
```

---

## 十一、验证清单

- [ ] `cargo test -p project-manager` 全部通过
- [ ] 新建项目：`create_project` → 文件夹已创建 → DB 已记录
- [ ] 打开项目：`open_project` → 路径规范化 → 返回 Project
- [ ] 重复检测：同一文件夹打开两次 → 返回 `OpenProjectResult::Duplicate`
- [ ] 最近项目：关闭项目后 `recent_projects.json` 更新
- [ ] 语言切换：点击 "EN 中" → `language-changed` 事件 → 前端所有文本即时切换
- [ ] 系统 locale 自动检测：中文系统默认 zh，英文系统默认 en
- [ ] 跨平台路径：`C:\Users\中文\项目` 和 `~/projects/my-app` 都正确规范化
- [ ] 三平台 `tauri build` 成功生成安装包
