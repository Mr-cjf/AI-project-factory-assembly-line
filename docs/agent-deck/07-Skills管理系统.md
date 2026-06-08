# 业务线 7：Skills 管理系统

> **核心目录**: `skills/`, `internal/session/skills_catalog.go`
> **入口命令**: `agent-deck skill` 系列
> **依赖**: 与 TUI 和会话管理层有双向交互
> **独立程度**: 中等独立，技能注册/发现本身是闭环

---

## 一、业务闭环

```
技能安装/卸载指令
  → 目录管理（注册/注销技能元数据）
    → 技能目录构建
      → TUI 展示（skill_dialog.go）
        → 会话可用技能列表更新
```

## 二、核心组件

### 技能目录 (`internal/session/skills_catalog.go`)

- 维护可用技能的元数据注册表
- 技能与 AI 工具（Claude / Gemini / Codex）的映射关系
- 技能的启用/禁用状态管理

### TUI 集成 (`internal/ui/skill_dialog.go`)

- 技能选择对话框
- 支持搜索和过滤
- 实时显示技能状态（已启用/已禁用）

### CLI 命令 (`cmd/agent-deck/skill_cmd.go`)

| 命令 | 功能 |
|------|------|
| `skill list` | 列出所有可用技能 |
| `skill enable <name>` | 启用指定技能 |
| `skill disable <name>` | 禁用指定技能 |
| `skill install <path>` | 安装新技能 |
| `skill remove <name>` | 移除已安装技能 |

## 三、技能目录结构

```
skills/
├── agent-deck/        # 主技能包
│   └── skill.json     # 技能元数据
└── session-share/     # 会话共享技能
    └── skill.json     # 技能元数据
```

### 技能元数据

```json
{
  "name": "agent-deck",
  "description": "Agent Deck 核心技能",
  "tools": ["claude", "gemini", "codex"],
  "version": "1.0.0"
}
```

## 四、技能生命周期

1. **发现** — 扫描 `skills/` 目录下的技能包
2. **注册** — 解析 `skill.json`，加入技能目录
3. **启用** — 会话启动时加载技能配置
4. **执行** — AI 工具在会话中调用技能能力
5. **卸载** — 从目录移除，通知活跃会话

## 五、开发独立性

- ✅ 技能注册/发现逻辑独立
- ✅ 新增技能只需添加目录和元数据
- ⚠️ 与 TUI 有交互（skill_dialog.go）
- ⚠️ 与会话管理层有交互（技能加载到会话）
