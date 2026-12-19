# ADR 0004：Freefall dry-run Agent bridge 边界

- 状态：已采用最小协议状态机；真实 brain/桌面能力仍未接入
- 日期：2026-12-19
- Freefall 基线：`67d375713405aab12cea4bc5eadab121d822af71`

## 决策

FreeLink 第一版 `fl_agent_bridge` 只实现可测试的 Freefall dry-run 协议状态机，不启动 Python brain，不接入屏幕采集、UI Automation、真实输入、Drive mode、远程 brain 或 API key。桥接层使用 FreeLink 自己的窄 DTO，不能把 Freefall client core 或 transport 内部对象直接暴露给 Flutter。

默认策略固定为：

- mode：`dry-run`
- confirm：`Deny`
- 执行计数：始终为零；命令只生成计划和 dry-run 结果
- 会话地址与真实 WebSocket 生命周期：留给后续进程/网络适配层，不在本切片伪造完成

## 状态与事件

当前最小状态为 `Stopped → Starting → Ready ↔ Busy`。`start` 只产生 `session.create`；收到 `session.created` 后进入 `Ready`。命令事件映射为 `PlanReady`，同时生成 `computer.command.results`，结果标记 `observed.via = dry-run`。确认请求自动产生 `confirm.reply` 且 `approved = false`，并产生 `ConfirmationDenied`。

会话 `stop` 是幂等的：进入 `Stopped`，发送一次 `computer.input.nack`（scope `escape`）；停止后不接收新的命令。任务 `cancel` 使用本地取消 latch，阻止同一任务的迟到命令；Freefall v1 没有独立 cancel wire event，因此不宣称已撤销已执行操作。

## 协议范围

首切片只覆盖这些 Freefall v1 语义：

- `session.create`
- `session.created`
- `computer.commands`
- `computer.command.results`
- `confirm.request`
- `confirm.reply`
- `computer.input.nack`

当前已实现严格 JSON envelope/payload 解码：envelope 与三种 payload 使用 `serde(deny_unknown_fields)`；`session.created`、`computer.commands`、`confirm.request` 可解码；客户端方向的 `input.text.append`、`computer.command.results`、`confirm.reply` 在 bridge 输入端拒绝；未知事件和未知字段报错。暂不覆盖媒体帧、AX、draw、routines、真实 capture 或后台/Drive 操作。

## 传输切片

已在同一 `Transport` trait 上实现 loopback `WebSocketTransport`：连接入口只接受 `ws://localhost` 或 loopback IP，异步建立连接后以阻塞式 trait 方法收发文本，连接建立和 WebSocket IO 均有 deadline；非 loopback 主机直接拒绝。真实 loopback server 契约测试之外，新增 `AgentBridge` 端到端 loopback 测试：真实 WebSocket 上验证 `session.create → session.created → computer.commands → computer.command.results`，命令只产生 dry-run 结果且不执行。

Windows 本地 bridge 契约测试 17 项通过：默认 dry-run/Deny、握手状态转换、dry-run 计划与结果、confirm 自动拒绝、幂等 stop 并拒绝迟到命令、cancel 阻止迟到命令、严格 envelope/payload 解码、错误方向拒绝、内存传输 FIFO/关闭/超时、bridge pump handshake/命令回传/stop 后传输关闭，以及真实 loopback WebSocket 文本双向交换和非 loopback 拒绝。workspace fmt、Clippy `-D warnings` 和 tests 通过。

已增加任务/UI 事件映射：`task.updated` 严格接受 `queued|active|done|stopped`，映射为 FreeLink `TaskState`；未知状态拒绝。收到 `confirm.request` 时保持 Deny，产生 `ConfirmationDenied`，并通过 transport 回发 `confirm.reply` 且 `approved=false`。当前 bridge 契约测试 23 项通过。

生命周期错误已细化：接收 deadline 返回 `BridgeError::Timeout` 并保留当前状态；文本不是 JSON 或违反严格事件 schema 返回 `BridgeError::Protocol`；对端关闭/传输关闭返回 `BridgeError::Disconnected` 并将 bridge 置为 `Stopped`。
进入真实 brain IPC 前必须补充：握手超时、断开与 malformed event、进程生命周期、stop/cancel drain、事件顺序和日志脱敏测试。当前 loopback WebSocket 只证明 FreeLink transport 与测试 server 的互操作，不证明官方 Freefall brain 可启动或协议全量互操作。任何真实输入都必须先有显式 UI consent；默认拒绝策略不得通过环境变量、命令行或隐藏配置绕过。
