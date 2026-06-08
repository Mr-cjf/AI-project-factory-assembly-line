# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

是一个 AI 智能体指挥中心，管理多个终端 AI 工具会话。使用 Rust 实现，Tauri 2 跨平台桌面应用。

这是一个多项目仓库，包含以下子目录：

| 目录 | 状态 | 说明 |
|------|------|------|
| `agent-deck/` | **参考源（只读）** | Go 原版，用于理解业务逻辑 |
| `docs/` | 常规更新 | 业务分析、计划、进度报告 |
| `pencil/` | 设计资产 | UI 设计稿 .pen 文件 |
| `apfal/` | **主力开发** | Project Foundry IDE（Tauri 2 单 crate） |

## 目录职责约束

- `agent-deck/` Go 原版只读，用于复刻参考
- 所有新代码写入 `apfal/`（单 Rust crate，不分前后端仓）
- `pencil/` 存放 `.pen` 设计稿，**代码实现必须与设计稿一致**
- 每次执行计划后必须在 `docs/planIng/` 更新对应进度报告

---

## 架构分层

```
┌─────────────────────────────────────────────┐
│                  Tauri Shell                  │
│  ┌──────────────────┐  ┌──────────────────┐ │
│  │  前端 (纯 JS)      │  │  Rust 后端        │ │
│  │  ui/src/app.js    │◄─┤  src/lib.rs       │ │
│  │  ui/styles/       │  │  (Tauri Commands) │ │
│  └──────────────────┘  └───────┬───────────┘ │
│                                │ IPC          │
│                        ┌───────┴───────────┐ │
│                        │  src/service.rs    │ │
│                        │  ProjectService    │ │
│                        │  (纯 Rust API)     │ │
│                        └───────┬───────────┘ │
│                ┌───────────────┼───────────┐ │
│                │               │           │ │
│   src/project/ │  src/lang.rs │ src/      │ │
│   manager.rs   │              │ windows.rs│ │
│   duplicate.rs │              │ (多窗口)  │ │
│   recent.rs    │              │           │ │
└────────────────┴──────────────┴───────────┘
```

**关键设计决策**：
- `lib.rs` 中的 Tauri Commands 是薄壳，不写业务逻辑——所有业务逻辑在 `ProjectService` 和 `project/` 模块中
- `ProjectService`（[service.rs](apfal/src/service.rs)）是纯 Rust API，不依赖 Tauri，可直接单元测试
- `project/manager.rs` 是纯函数（无状态），由 `ProjectService` 管理状态
- 前端通过 `invoke('command_name', { params })` 调用 Tauri IPC
- 后端通过 `app.emit("state-update", snapshot)` 广播状态变更，前端 `listen('state-update')` 接收

### 多窗口管理

[windows.rs](apfal/src/windows.rs) — `WindowManager`，通过 `Mutex<WindowManager>` 注入 Tauri 状态：
- Welcome 窗口 label: `welcome`（全局单例，所有 IDE 窗口关闭后自动恢复）
- IDE 窗口 label: `project-{id}`（每个项目独立窗口）
- 打开项目时自动关闭 Welcome，最后一个 IDE 窗口关闭时自动恢复 Welcome
- 重复检测后可通过 `focus_project_window` 聚焦已有窗口

---

## Tauri Commands 清单

| Command | 参数 | 返回 | 说明 |
|---------|------|------|------|
| `get_state` | — | `AppStateSnapshot` | 初始状态加载 |
| `create_project` | `{ name, parent_path, project_type }` | `Project` | 新建项目目录 + 打开窗口 |
| `open_project` | `{ path }` | `OpenProjectResult` | 含重复检测 |
| `switch_to_project` | `{ projectId }` | `()` | 聚焦已有窗口 |
| `open_anyway` | `{ path }` | `Project` | 忽略重复警告强制打开 |
| `close_project` | `{ projectId }` | `()` | 关闭窗口，清理状态 |
| `toggle_language` | — | `Language` | 中/英切换 |
| `get_recent_projects` | — | `Vec<RecentProjectEntry>` | 最近项目列表 |
| `remove_recent_project` | `{ path }` | `()` | 从最近列表移除 |
| `read_dir` | `{ path }` | `Vec<DirEntry>` | 目录内容（跳过 `.`/`node_modules`/`target`） |
| `read_file` | `{ path }` | `String` | 读取文件内容 |
| `write_file` | `{ path, content }` | `()` | 写入文件（自动建父目录） |
| `pick_folder` | — | `Option<String>` | 系统原生文件夹选择器 |

---

## 前端状态结构

```javascript
state = {
  openProjects: [],       // Project[] — 已打开项目
  activeProjectId: null,  // 当前活跃项目 ID
  recentProjects: [],     // RecentProjectEntry[] — 最近项目
  language: 'zh',         // 'zh' | 'en'
  screen: 'welcome',      // 'welcome' | 'ide'
  openTabs: [],           // { path, name, content, dirty }[] — 编辑器标签页
  activeTabIdx: 0,        // 当前活跃标签索引
}
```

**关键前端模式**：
- `render()` 是全局渲染入口，根据 `screen` 分流到 `renderWelcome()` / `renderIDE()`
- 每次渲染后重新绑定事件（innerHTML 替换会丢失事件监听器）
- `listen('state-update')` 收到后端推送后更新 state 并重新 render
- i18n 通过 `t(key)` 函数查表，无需重新加载页面
- 文件树采用懒加载递归：目录点击时 `loadFileTree(rootPath, subPath)` 才加载子节点
- 编辑器内容通过 `read_file` 加载，`write_file` 保存

---

## 制定计划规范

制定任何实施计划时，**必须按以下顺序逐项通过**，缺一不可：

---

### 1. 业务流程（⚠️ 第一步，必须先写）

把用户从启动到完成任务的每一步用箭头画出来，**每条分支都必须覆盖**：

```
启动 → Welcome Screen
  ├── [新建项目] → NewProjectDialog → [创建] → IDE Window
  ├── [打开项目] → OpenProjectDialog → [打开]
  │     ├── 成功 → IDE Window
  │     └── 重复 → DuplicateWarningDialog
  │           ├── [切换] → 聚焦已有 IDE Window
  │           ├── [仍然打开] → 新 IDE Window（多窗口）
  │           └── [取消] → 回到 OpenProjectDialog
  └── [点击最近项目] → 直接 open_project → ...
```

**红线**：流程图中每个节点必须是可操作的（按钮点击/API 调用），不能跳过任何步骤。

---

### 2. 页面数据契约（⚠️ 每个页面必须写）

用表格列出每个页面的**每一个 UI 元素**的数据来源和展示方式：

| 页面/Frame | UI 元素 | 数据来源（API/静态） | 如何展示 |
|-----------|--------|---------------------|---------|
| Welcome `Wrj7e` | 最近项目列表 | `get_recent_projects()` → `Vec<RecentProjectEntry>` | 卡片列表：📁图标 + name + path，按时间倒序，空则显示空状态 |
| IDE `eZD7W` | 文件树 | `read_dir(root_path)` → `Vec<DirEntry>` | 递归树列表：▶/▼ 箭头展开，目录优先，📁/📄图标 + name，隐藏 `.` 开头文件 |
| IDE `eZD7W` | 编辑器 | `read_file(path)` → `String` | Tab 管理多文件，行号 + 代码区 |
| IDE `eZD7W` | 状态栏 | `active_project.root_path` | 底部 accent 色条：路径 + 分支 + 编码 + 行数统计 |
| NewProject `xEku9` | 项目类型 | 前端 `selectedType` 变量 | 三按钮单选，选中态 accent 背景 |
| NewProject `xEku9` | 位置输入 | `pick_folder()` / 用户手输 | 系统原生对话框 → 填入路径 |
| OpenProject `uSFbG` | 文件夹浏览 | `read_dir(path)` | 目录列表，点击导航 + 填入路径 |
| Duplicate `XDVj5` | 重复信息 | `existing_project.name + root_path` | 卡片内显示文件夹名和路径 |

**红线**：
- **禁止写死数据**——文件树、最近列表、项目名必须从实际数据源取
- **空状态必须处理**——无最近项目时显示空状态，不是假数据
- **每一行都要写**——不能只写"等"，必须穷举所有 UI 元素

---

### 3. 设计稿对照
- 按 Frame ID 映射页面：`Wrj7e`=Welcome, `eZD7W`=IDE, `xEku9`=NewProject, 等
- 设计 Token 映射到代码常量 + CSS 变量

### 4. 目录结构 + 数据模型
- 完整文件树 + 路径
- 所有 struct/enum 及设计稿对应关系

### 5. 测试计划
- 单元测试：正常 + 错误路径
- 集成测试：覆盖业务流程的每个分支
- 数据隔离：测试用 `temp_dir()`，禁止污染 `dirs::data_dir()`

### 6. 验证清单
- `cargo test` 全部通过
- `cargo check` 无错误
- 启动命令：`cd apfal && cargo run > ../apfal.log 2>&1 &`
- **每完成一个页面必须启动手动走查**，读日志确认无报错

---

## 代码规范

### Rust
- 单 crate 架构，不分前后端
- 模块可见性：集成测试需要的模块标记 `pub mod`
- 错误类型用 `thiserror`，不裸用 `String`
- 路径处理用 `dunce::canonicalize`，不用字符串比较
- 单元测试写在源码文件内 `#[cfg(test)] mod tests`
- 集成测试写在 `tests/` 目录
- 业务逻辑写在 `service.rs` 或 `project/` 纯函数中，`lib.rs` 只做 Tauri IPC 薄壳转发

### 前端（Web UI）
- HTML/CSS/JS 单文件架构，不使用 npm/bundler
- CSS 变量定义设计 Token，与 `.pen` 变量 1:1
- 所有 class 必须有对应 CSS 规则，不能只定义不写样式
- Tauri 配置中 `frontendDist` 指向 `./ui`，不设 `devUrl`
- `theme.rs` 中的 Rust 常量仅为设计文档参考，实际颜色由 CSS 变量生效

### 多窗口
- 使用 Tauri 2 `WebviewWindowBuilder` 通过 `WindowManager` 管理窗口
- 窗口 label 规范：`welcome`（Welcome 窗口）、`project-{id}`（IDE 窗口）
- 状态同步通过 `app.emit("state-update", snapshot)` 广播到所有窗口

---

## 设计稿对应关系

| Pencil 文件 | 用途 |
|------------|------|
| `pencil/ide-app.pen` | Project Foundry 全部 UI |

| Frame ID | 页面 | 实现文件 |
|----------|------|---------|
| `Wrj7e` | Welcome Screen | `ui/src/app.js` → `renderWelcome()` |
| `eZD7W` | Main IDE Window | `ui/src/app.js` → `renderIDE()` |
| `xEku9` | New Project Dialog | `ui/src/app.js` → `showNewDialog()` |
| `uSFbG` | Open Project Dialog | `ui/src/app.js` → `showOpenDialog()` |
| `XDVj5` | Duplicate Warning | `ui/src/app.js` → `showDuplicateWarning()` |

| 设计 Token | Rust 常量 | CSS 变量 |
|-----------|----------|---------|
| accent `#7aa2f7` | `theme::ACCENT` | `--accent` |
| bg `#1a1b26` | `theme::BG` | `--bg` |
| panel `#16161e` | `theme::PANEL` | `--panel` |
| 间距 sm=8 / md=12 / lg=16 | `SPACING_*` | `--spacing-*` |
| 圆角 sm=4 / md=8 / lg=12 | `RADIUS_*` | `--radius-*` |
| sidebar-width=280 | `SIDEBAR_WIDTH` | `--sidebar-width` |

---

## 测试命令

```bash
cd apfal
cargo test --lib              # 单元测试（当前 49 个）
cargo test --test integration # 集成测试（当前 13 个）
cargo test                    # 全部测试（当前 62 个）
cargo check                   # 快速检查编译
cargo build --release         # 生产构建
cargo run                     # 开发运行（Welcome 窗口 1440×900）
```
