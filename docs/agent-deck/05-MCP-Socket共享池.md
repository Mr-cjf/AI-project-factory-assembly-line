# 业务线 5：MCP Socket 共享池

> **核心目录**: `internal/mcppool/`
> **入口命令**: `agent-deck mcp` 系列
> **依赖**: 无（为其他业务线提供服务）
> **独立程度**: 独立闭环，纯服务提供方

---

## 一、业务闭环

```
多个会话的 MCP 请求
  → 池化管理（启动/复用 MCP 进程）
    → Unix Socket 代理（多路复用 stdin/stdout）
      → ID 重写（解决多客户端冲突）
        → 响应路由（返回到正确客户端）
          → 降低 85-90% 内存占用
```

## 二、核心架构

### Pool 管理 (`pool_simple.go`)

**Pool 结构体**:

| 字段 | 类型 | 用途 |
|------|------|------|
| `proxies` | `map[string]*SocketProxy` | MCP 名称 → 代理映射 |
| `PoolConfig.Enabled` | bool | 是否启用池化 |
| `PoolConfig.PoolAll` | bool | 全局池化模式 |
| `PoolConfig.ExcludeMCPs` | []string | 排除列表（黑名单） |
| `PoolConfig.PoolMCPs` | []string | 池化列表（白名单） |
| `PoolConfig.FallbackStdio` | bool | 失败时回退到 stdio 模式 |

**核心方法**:

| 方法 | 功能 |
|------|------|
| `ShouldPool(mcpName)` | 判断是否池化（全局模式或白名单） |
| `Start()` | 启动 MCP 代理并加入池 |
| `IsRunning()` | 检查代理状态，检测 socket 死亡并自动重启 |
| `RestartProxy()` | 停止并重新创建代理 |

### Socket 代理 (`socket_proxy.go`)

**SocketProxy 结构体**:

| 字段 | 用途 |
|------|------|
| `idMap` (`sync.Map`) | ID 重写映射，解决多客户端 ID 冲突 |
| `nextID` (`atomic.Int64`) | 代理级单调递增计数器 |

**连接管理**:
- `maxClientsPerProxy = 100` — 客户端连接上限
- `acceptConnections()` — 接收客户端 Unix socket 连接
- `handleClient()` — 处理客户端请求，重写 JSON-RPC ID 并转发
- `broadcastResponses()` — 从 MCP stdout 读取响应，路由到正确客户端

**进程生命周期**:
- `Start()` — 创建进程组 (`Setpgid=true`)，确保孙进程也能被杀死
- `Cancel()` — SIGTERM 整个进程组，`WaitDelay=3s` 后 SIGKILL
- `reap()` — 通过 `sync.Once` 确保僵尸进程只被回收一次

**外部 Socket 复用**:
- `isSocketAlive()` — 检测现有 socket 是否活跃
- `DiscoverExistingSockets()` — 发现其他 agent-deck 实例的 socket 并复用
- `RegisterExternalSocket()` — 注册外部 socket（无进程所有权）

## 三、健康监控与自动恢复

**健康监控器** (`StartHealthMonitor`):
- 每 3 秒轮询检查所有代理状态
- 自动重启 `StatusFailed` 状态的代理

**重启限流机制** (`RestartProxyWithRateLimit`):

| 规则 | 值 |
|------|-----|
| 最大累计失败次数 | 10 次 → 永久禁用 |
| 最小重启间隔 | 5 秒 |
| 每分钟最大重启次数 | 3 次 |
| 健康运行恢复 | 5+ 分钟后重置失败计数器 |

**状态流转**:
```
StatusStarting → StatusRunning → StatusFailed
                                      ↓
                          StatusPermanentlyFailed (10次失败)
                                      ↑
                          StatusStopped (手动停止)
```

## 四、外部 Socket 复用

当多个 agent-deck 实例同时运行时：
1. 实例 A 启动 MCP 进程，创建 Unix socket
2. 实例 B 发现实例 A 的 socket
3. 实例 B 注册外部 socket，复用已有进程
4. 避免重复启动 MCP 进程，节省内存

## 五、配置示例

```json
{
  "enabled": true,
  "poolAll": false,
  "poolMCPs": ["filesystem", "github"],
  "excludeMCPs": ["slow-tool"],
  "fallbackStdio": true
}
```

## 六、开发独立性

- ✅ 完全独立，不依赖其他业务线
- ✅ 为会话管理层提供服务
- ✅ 可通过 Unix socket 跨进程复用
- ⚠️ 变更会影响所有使用 MCP 的会话
