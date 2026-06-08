# Project Foundry — 实施进度报告

> 基于 `docs/plan/00-跨平台IDE-Rust实现计划.md`
> 最后更新：2026-05-08

---

## 总体状态：🔶 85% 完成

| 阶段 | 状态 | 完成日期 |
|------|------|---------|
| Phase 1: 项目骨架 + 设计系统 | ✅ 完成 | 2026-05-07 |
| Phase 2: 项目管理核心逻辑 | ✅ 完成 | 2026-05-07 |
| Phase 3: Welcome Screen + 对话框 | ✅ 完成 | 2026-05-07 |
| Phase 4: Main IDE Window | ✅ 完成 | 2026-05-08 |
| Phase 5: 集成测试 + 跨平台打包 | 🔶 60% | — |

---

## 架构变更（与计划文档的差异）

| 计划 | 实际 | 原因 |
|------|------|------|
| React + TypeScript + Tailwind + npm | 原生 JS + CSS 变量 单文件 | CLAUDE.md 规范：HTML/CSS/JS 单文件架构 |
| `agent-deck-backend/crates/project-manager/` | `apfal/src/` | CLAUDE.md 规范：apfal 单 crate |
| `agent-deck-frontend/` | `apfal/ui/` | 同上 |
| `Mutex<ProjectManager>` 直接注入 | `Mutex<ProjectService>` 服务层 | 增加纯 Rust API 层方便测试 |

---

## 各阶段详细状态

### Phase 1: 项目骨架 + 设计系统 ✅

- [x] 数据模型 [models.rs](../apfal/src/models.rs) — 9 个 struct/enum
- [x] 错误类型 [errors.rs](../apfal/src/errors.rs) — 7 种错误变体
- [x] 设计 Token — Rust 常量 [theme.rs](../apfal/src/theme.rs) + CSS 变量 [theme.css](../apfal/ui/styles/theme.css)
- [x] Tauri 2 前端骨架 — HTML/CSS/JS 单文件
- [x] 基础 UI 组件 — Button, InputField, Modal, DialogCard

### Phase 2: 项目管理核心逻辑 ✅

- [x] [project/manager.rs](../apfal/src/project/manager.rs) — 项目 CRUD 含 15 个测试
- [x] [project/duplicate.rs](../apfal/src/project/duplicate.rs) — 路径规范化 + 重复检测 含 8 个测试
- [x] [project/recent.rs](../apfal/src/project/recent.rs) — 最近项目 JSON 持久化 含 8 个测试
- [x] [lang.rs](../apfal/src/lang.rs) — 语言偏好 含 6 个测试
- [x] [service.rs](../apfal/src/service.rs) — API 服务层 含 11 个测试
- [x] [lib.rs](../apfal/src/lib.rs) — 13 个 Tauri Commands 注册
- [x] 单元测试: 49 个全部通过
- [x] 集成测试: 13 个全部通过

### Phase 3: Welcome Screen + 对话框 ✅

- [x] WelcomePage — Logo + 按钮 + 最近项目列表（真实数据）+ 空状态
- [x] RecentProjectsList — 从 `get_recent_projects` 加载
- [x] NewProjectDialog — 名称 + 路径选择器 + 类型选择
- [x] OpenProjectDialog — 路径输入 + 真实文件浏览器 + 系统文件夹选择器
- [x] DuplicateWarningDialog — 三个操作按钮 + 项目信息
- [x] 业务流程全覆盖：新建→打开→重复检测→切换/仍打开/取消

### Phase 4: Main IDE Window ✅（2026-05-08 完成增强）

- [x] MenuBar + LangToggle — 中英切换全局联动
- [x] Toolbar — 6 个按钮全部接线
- [x] ProjectPanel + FileTree — 递归展开/折叠 + 懒加载子目录
- [x] EditorArea — Tab 管理 + 真实文件读取 + 保存
- [x] StatusBar — 路径 + 分支 + 编码 + 行数统计
- [x] 多窗口管理 — [windows.rs](../apfal/src/windows.rs) WindowManager 接入 lib.rs

### Phase 5: 集成测试 + 跨平台打包 🔶

- [x] Rust 单元测试 + 集成测试（共 62 个，全通过）
- [x] 重复检测确认
- [x] 中文路径测试
- [ ] 前端 e2e 测试 — 未开始
- [ ] 三平台 `tauri build` 构建验证 — 未开始

---

## 验证清单

- [x] `cargo test` 全部通过（62 个测试，0 失败）
- [x] `cargo check` 无错误（仅 2 个 dead_code warning 为公开 API 预留方法）
- [x] 新建项目：`create_project` → 文件夹创建 → 窗口打开
- [x] 打开项目：`open_project` → 路径规范化 → 返回 Project
- [x] 重复检测：同文件夹 → 返回 Duplicate → 对话框弹出
- [x] 最近项目：`recent_projects.json` 持久化更新
- [x] 语言切换："EN 中" 按钮 → `state-update` 事件 → 前端即时切换
- [x] 系统 locale 自动检测：中文优先
- [x] 跨平台路径：`dunce::canonicalize` + `shellexpand::tilde`
- [ ] 三平台 `tauri build` 成功生成安装包

---

## 待完成项

| 优先级 | 任务 | 预估 |
|--------|------|------|
| P0 | 三平台 `tauri build` 构建验证 | 1天 |
| P1 | 编辑器语法高亮 | 1天 |
| P1 | 文件树右键菜单（新建/删除/重命名） | 0.5天 |
| P2 | 前端 e2e 测试 | 1天 |
| P2 | Git 集成（显示分支/状态） | 1天 |
| P3 | 项目模板（React/Vue/Python 脚手架） | 1天 |
