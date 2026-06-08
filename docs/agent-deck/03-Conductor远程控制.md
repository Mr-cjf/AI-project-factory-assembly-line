# 业务线 3：Conductor 远程控制

> **核心目录**: `conductor/`, `internal/session/conductor.go`
> **入口命令**: `agent-deck conductor setup/list/status/teardown`
> **依赖**: 会话管理层（创建 conductor 会话）+ agent-deck CLI
> **独立程度**: 独立闭环，不依赖 TUI

---

## 一、业务闭环

```
外部消息 (Telegram/Slack)
  → bridge.py 接收并解析
    → 发现 conductor 配置
      → 检查 conductor 状态
        ├── Busy → 入队等待
        └── 空闲 → CLI 发送
          → Conductor 会话处理 (Claude Code)
            → 响应返回 → bridge.py → 外部平台
```

## 二、核心组件

### bridge.py (`conductor/bridge.py`, ~1800行 Python)

**角色**: Telegram/Slack ↔ Agent-Deck conductor sessions 双向桥接守护进程

**消息流转核心函数**:

| 函数 | 行号 | 职责 |
|------|------|------|
| `load_config()` | 90-144 | 读取 config.toml，解析 Telegram/Slack 配置 |
| `discover_conductors()` | 147-189 | 扫描 `~/.agent-deck/conductor/*/meta.json` 动态发现 |
| `parse_conductor_prefix()` | 730-743 | 解析 `<name>: <message>` 格式 |
| `send_to_conductor()` | 269-340 | 核心转发：检查状态→空闲发送/busy入队 |
| `handle_message()` | 998 | Telegram 消息入口 |
| `_handle_slack_text()` | 1218 | Slack 消息入口 |

### 消息队列机制

- `MAX_QUEUE_DEPTH = 20` — 防止内存无限增长
- `_enqueue_message()` — 入队，溢出时丢弃最旧消息
- `_drain_queue()` — 后台轮询(5秒)检测 conductor 状态，空闲时投递

### Hook 系统 (`bridge.py` 行636-722)

| Hook 类型 | 时机 | 用途 |
|-----------|------|------|
| `pre-message` | 消息转发前 | 拦截/转换消息 |
| `post-message` | 响应返回后 | 记录响应 |
| `pre-heartbeat` | 心跳检查前 | 自定义逻辑 |
| `post-heartbeat` | 心跳检查后 | 清理操作 |

## 三、心跳循环 (`bridge.py` 行1526-1742)

```
每隔 heartbeat_interval 分钟:
  └── 遍历所有 conductors
       └── 检查是否有 waiting/error sessions
            ├── 有 → 通过 "NEED:" 标识识别告警 → 推送通知
            └── 无 → 跳过
```

## 四、CLI 交互

bridge.py 通过 `run_cli()` 函数调用 agent-deck CLI：

```
agent-deck session send <conductor-name> <message>
agent-deck session show <conductor-name>
agent-deck session output <conductor-name>
```

## 五、配置文件

`conductor/config.toml`:
```toml
[telegram]
token = "BOT_TOKEN"

[slack]
bot_token = "SLACK_BOT_TOKEN"

[conductor]
name = "ops"
profile = "default"
heartbeat_interval = 15
```

## 六、策略文件

`conductor/POLICY.md` — 定义 conductor 的自动响应规则：
- 哪些任务可以自动处理
- 哪些需要升级（通知人类）

## 七、开发独立性

- ✅ 独立于 TUI 运行（守护进程模式）
- ✅ 不依赖 Watcher / MCP 池 / 成本追踪
- ⚠️ 依赖会话管理层（创建 conductor 会话）
- ⚠️ 依赖 agent-deck CLI（进程间调用）
