# 业务线 4：Watcher 事件监听框架

> **核心目录**: `internal/watcher/`
> **入口命令**: `agent-deck watcher create/start/stop/list/test`
> **依赖**: 会话管理层（发送消息到目标）+ SQLite（去重）
> **独立程度**: 独立闭环，事件处理全流程自包含

---

## 一、业务闭环

```
外部事件源 (GitHub Webhook / ntfy / Slack / Gmail)
  → 适配器接收并标准化
    → 事件去重 (SQLite INSERT OR IGNORE)
      → 路由匹配 (精确邮箱 > 通配符域)
        ├── 匹配 → 发送到目标 conductor/group
        └── 不匹配 → 进入 triage 队列
          → 限流处理 → Triage Agent 分析
            → 路由决策 → 转发或丢弃
```

## 二、核心引擎 (`internal/watcher/engine.go`)

### Engine 结构体

| 字段 | 类型 | 用途 |
|------|------|------|
| `adapters[]` | 列表 | 注册的适配器 |
| `eventCh` | chan (cap 64) | adapter → writer 事件通道 |
| `routedEventCh` | chan (cap 64) | 输出给 TUI 的事件 |
| `healthCh` | chan (cap 16) | 健康状态更新 |
| `triageReqCh` | chan (cap 16) | triage 请求队列 |
| `triageQueue` | chan (cap 16) | 限流后的待处理队列 |
| `rateLim` | 滚动窗口限流器 | triage 速率控制 |
| `reaper` | 收割器 | triage 结果处理 |

### 工作流程

**启动流程** `Start()`:
1. 迁移 legacy `watchers/` 目录
2. 遍历 adapters，调用 `Setup()`
3. 为每个 adapter 启动 `runAdapter` goroutine
4. 启动 `writerLoop`（单写 goroutine）
5. 启动 `healthLoop`（可选）
6. 创建 `triageReaper` + `triageLoop`

**事件处理** `writerLoop()`:
1. 从 `eventCh` 接收事件
2. `Router.Match(env.event.Sender)` → 获取路由结果
3. `DB.SaveWatcherEvent()` (INSERT OR IGNORE 去重)
   - `inserted=false` → 重复事件，跳过
   - `inserted=true` → 继续处理
4. 新事件：更新健康跟踪 → 保存事件日志 → 转发到 `routedEventCh`
5. 无路由匹配 → 发送 `triageReqCh`

**Triage 处理** `triageLoop()`:
1. 从 `triageReqCh` 接收请求
2. `rateLim.tryAcquire()` 尝试获取令牌
   - 成功 → `spawnTriage()` 启动分析
   - 失败 → 入队 `triageQueue`（溢出则丢弃）
3. 定时器触发 `PumpTriageQueue()` 重试队列

## 三、适配器体系 (`internal/watcher/`)

### 适配器接口 (`adapter.go`)

| 方法 | 职责 |
|------|------|
| `Setup()` | 初始化连接/订阅 |
| `Listen(ctx, ch)` | 监听事件并发送到通道 |
| `HealthCheck()` | 健康检查 |
| `Teardown()` | 清理资源 |

### 已实现适配器

| 适配器 | 文件 | 触发方式 |
|--------|------|----------|
| **GitHub Webhook** | `github.go` | HTTP POST (HMAC-SHA256 验证) |
| **ntfy.sh** | `ntfy.go` | SSE 订阅 |
| **Slack** | `slack.go` | Cloudflare Worker → ntfy |
| **Gmail** | `gmail.go` | IMAP 轮询（框架） |
| **通用 Webhook** | `webhook.go` | HTTP POST |

## 四、路由系统 (`internal/watcher/router.go`)

### 路由算法 `Match(sender)`

```
1. 精确匹配
   └── 查找 r.clients[sender]
       └── 返回 {MatchType: "exact"}

2. 通配符域匹配
   └── 提取域名: sender[strings.LastIndex(sender, "@")+1:]
       └── 查找 r.wildcards[domain]
           └── 返回 {MatchType: "wildcard"}

3. 无匹配 → 返回 nil (进入 triage)
```

### 路由规则构建

- 键以 `*@` 开头 → `wildcards` map（域匹配）
- 其他键 → `clients` map（精确匹配）
- 支持热重载：构建新 maps → 原子替换

### 配置文件

`clients.json`:
```json
{
  "github@bot": { "conductor": "ops", "group": "github" },
  "*@slack.com": { "conductor": "general", "group": "slack" }
}
```

## 五、Doorbell 模式

Watcher 发送的触发消息是**极简的简短标识**：
```
[github:pr_opened:repo#740]
```
Conductor 自行决定是否获取详细内容，避免事件数据膨胀。

## 六、开发独立性

- ✅ 适配器新增/修改不影响其他业务线
- ✅ 路由规则外部配置驱动（clients.json）
- ✅ Triage 分析独立于主事件流
- ⚠️ 依赖会话管理层（发送消息）
- ⚠️ 依赖 SQLite（事件去重）
