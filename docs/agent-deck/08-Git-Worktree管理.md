# 业务线 8：Git Worktree 管理

> **核心目录**: `cmd/agent-deck/worktree_cmd*.go`
> **入口命令**: `agent-deck worktree` 系列
> **依赖**: Git 命令 + 会话管理层
> **独立程度**: 独立闭环，工具链式依赖

---

## 一、业务闭环

```
用户指定分支名
  → Git worktree 创建
    → 绑定到 AI 会话
      → 会话在独立分支上工作
        → 并行开发不同分支
```

## 二、核心功能

### Instance 绑定

会话实例 (`Instance` 结构体) 包含 worktree 相关字段：

| 字段 | 类型 | 说明 |
|------|------|------|
| `WorktreePath` | string | worktree 目录路径 |
| `WorktreeRepoRoot` | string | 仓库根目录 |
| `WorktreeBranch` | string | 绑定的分支名 |

### 工作流

1. **创建** — `agent-deck worktree create <branch>`
   - 执行 `git worktree add <path> <branch>`
   - 创建新会话绑定到 worktree 目录

2. **列表** — `agent-deck worktree list`
   - 显示所有 worktree 及其关联会话

3. **清理** — `agent-deck worktree prune`
   - 移除不再需要的 worktree
   - 执行 `git worktree prune`

## 三、与多仓库模式的关系

Instance 还支持多仓库模式：

| 字段 | 类型 | 说明 |
|------|------|------|
| `MultiRepoEnabled` | bool | 是否启用多仓库 |
| `AdditionalPaths` | []string | 额外仓库路径 |
| `MultiRepoWorktrees` | []MultiRepoWorktreeData | 多仓库 worktree 列表 |

## 四、典型使用场景

```
主分支 (main)
  └── 会话 A: agent-deck session (默认目录)

功能分支 (feature/auth)
  └── 会话 B: agent-deck worktree create feature/auth
       └── 独立 tmux 窗口，独立工作目录

热修复分支 (hotfix/login)
  └── 会话 C: agent-deck worktree create hotfix/login
       └── 第三个独立 tmux 窗口
```

三个会话并行运行，各自操作不同分支，互不干扰。

## 五、开发独立性

- ✅ 逻辑独立，仅依赖 Git 命令和会话创建
- ✅ 不依赖 TUI / Conductor / Watcher
- ⚠️ 依赖会话管理层（创建绑定 worktree 的会话）
- ⚠️ 依赖 Git 工具（系统命令）
