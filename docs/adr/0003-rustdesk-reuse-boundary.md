# ADR 0003：RustDesk 传输复用边界

- 状态：已采用首切片，完整远控集成仍未决
- 日期：2026-12-19
- RustDesk 主仓库基线：`e52d5a3c74c51fd0bd2862835576f529fb366940`
- `hbb_common` 子模块：`4aa4ed26519b15ede45ca3fa5b955c687b4cd3ae`

## 决策

FreeLink 首期只接入固定版本 `hbb_common` 的 `FramedStream` TCP 分帧能力，放在 `crates/fl_transport`。FreeLink 自己管理 Tokio runtime、明确的 TCP endpoint、连接 deadline、接收 deadline、取消和关闭；不调用 RustDesk 应用层的自动选路、rendezvous mediator 或全局代理配置。

当前适配器公开 `Connection::connect`、`Connection::from_stream`、`Connection::send`、`Connection::receive` 和消费式 `Connection::close`。它只负责字节帧的生命周期，不声明身份配对、远程会话认证、视频、输入、剪贴板或文件语义。

## 依赖边界

| 能力 | RustDesk 位置 | 首切片处理 |
| --- | --- | --- |
| TCP 分帧 | `libs/hbb_common/src/tcp.rs`、`bytes_codec.rs` | 直接固定 git revision，已验证互操作 |
| rendezvous/relay | `src/client.rs`、`src/rendezvous_mediator.rs` | 不接入；应用层耦合配置、服务和通知 |
| 屏幕采集/编码 | `libs/scrap` | 不接入；包含平台 API、codec 和 bindgen/vcpkg 构建依赖 |
| 输入 | `libs/enigo`、`src/server/input_service.rs` | 不接入；依赖平台注入和应用生命周期 |
| 剪贴板 | `libs/clipboard`、`src/clipboard.rs` | 不接入；普通剪贴板和文件重定向边界不同 |
| 文件传输 | `libs/base/src/fs.rs`、`src/client/io_loop.rs` | 不接入；仍依赖连接分发、取消和权限流程 |

`hbb_common` 本身仍携带上游的全量非可选依赖，例如 protobuf codegen、Tokio、libsodium、zstd、TLS、若干 RustDesk fork 和桌面平台依赖。直接依赖它不是“纯 TCP 小库”，但比搬入 RustDesk 应用层的全局状态更窄。上游 Cargo patch 不会自动传播到 FreeLink；任何后续 feature 都必须显式核对 lockfile、fork revision、平台 cfg 和原生链接结果。

## 已验证证据

Windows 本地 `cargo test -p fl_transport --locked` 的 9 项契约测试全部通过，覆盖：双向多帧（空帧、普通帧和 64 KiB）、对端关闭、空闲接收超时后恢复、取消空闲接收后恢复、半帧超时后恢复、半帧取消后恢复、截断帧报错、连接被拒绝、以及 FreeLink 适配器与上游 `FramedStream` 的互操作。workspace fmt、Clippy `-D warnings` 和 tests 也通过。

这些测试只证明本地真实 socket 上的帧适配，不证明 RustDesk peer 协议、身份/会话认证、hbbs/hbbr 互操作、加密会话、屏幕、输入或文件传输。

## 后续门槛

在进入更高层 UI 或 Hub 前，必须单独完成并记录：

1. 两个 Windows peer 的真实 LAN 会话建立；
2. 画面接收、输入事件和文件哈希传输的真实验收；
3. 选路/relay 与现有 RustDesk server 兼容方案的边界验证；
4. CPU、内存、帧率和端到端延迟的测量方法与真实数据；
5. 依赖许可证及源码提供义务复核。

若这些能力必须侵入 RustDesk Flutter 客户端或全局状态，或者目标平台无法构建，应回到适配边界决策，不用 mock 或外部 App 跳转冒充完成。
