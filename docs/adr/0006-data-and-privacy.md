# ADR 0006：数据模型、迁移与隐私边界

- 状态：schema v1、内存凭据及 Windows 原生凭据适配已验证；持久化后端和 Android/Linux 凭据适配待完成
- 日期：2026-12-19

## 决策

FreeLink 的数据层以显式 `schema_version` 开始。当前 v1 定义 `Device`、`SessionRecord`、`TaskRecord`、`AuditEvent` 和 `LocalDataPolicy`；`Store` 提供 snapshot 与版本检查。未来持久化实现必须保留相同版本门，不接受高于当前版本的 snapshot。

## 默认隐私策略

`LocalDataPolicy::default()` 不保留原始音频和全屏截图。v1 snapshot 不包含 secret、token、原始音频、全屏截图或屏幕文本字段。审计事件只保存 provider 标识和 `redacted=true`；token 与 screen text 即使作为函数输入也不得进入序列化结构。

## 凭据边界

`CredentialStore` 以 opaque bytes 和 key 为接口；`MemoryCredentialStore` 仅用于测试和协议原型，不是生产秘密存储。Windows 的 `WindowsCredentialStore` 固定依赖 `keyring 3.6.3`（MIT OR Apache-2.0），直接选用原生 `WinCredential`，避免默认后端被替换为内存 mock；使用 `FreeLink/credentials/` target 前缀，按当前 Windows 用户存储，不进行应用内加密或明文文件回退。系统库错误映射成不含 key/value 的 `InvalidInput` 或 `Unavailable`；缺失返回 `NotFound`，重复删除返回 false。key 是非敏感标识，不能包含 token 或用户秘密。Android Keystore/EncryptedSharedPreferences 与 Linux Secret Service 适配器仍未实现。

## 已验证

- schema snapshot 包含版本、设备、会话、任务和审计集合。
- 当前 schema 可加载；未来 schema 被拒绝。
- 审计序列化不包含 token 或 screen text。
- 默认策略关闭原始音频和全屏截图留存。
- `CredentialStore` 内存适配器支持 opaque bytes 的 put/get/delete、显式缺失语义和重复删除语义；凭据不会进入 Store snapshot。
- 7 项迁移/隐私/凭据测试通过；凭据测试覆盖覆盖写入、二进制字节、值所有权及 key/实例隔离。workspace Clippy 和 Rust 全量 tests 通过。
- 已建立并验证 `DataPathObservation` 最小事实模型：覆盖 local transcription、cloud provider、screen capture、live streaming 四类路径，分别记录目的端、字段和 `planned/sent/failed` 状态；记录只保存字段名，不保存 token、原始音频、截图或屏幕文本。
- 路径生命周期记录开始/停止时间；停止幂等，停止后拒绝迟到观测，且停止时间早于开始时间会被拒绝。该模型验证的是本地观测契约，不代表真实 Provider、采集器或网络发送已接入。

- Rust workspace 46 项测试通过（另有 1 个仅供子进程调用的 ignored helper）、Clippy `-D warnings` 和 fmt 检查通过。Windows 测试通过 cfg 在其他平台排除，不将其视为 Linux/Android 验证。

当前 `Store` 是内存原型，不是 SQLite 持久化。当前 snapshot 测试只证明独立凭据容器的值不出现在该 snapshot 中，不证明实际磁盘、日志或平台密钥链不泄漏。仍需实现前滚 migration、真实持久化路径的秘密字段不落盘验证、缓存清理、以及 Android Keystore/EncryptedSharedPreferences、Linux Secret Service 的生产 `CredentialStore` 适配器和平台语义验证。Windows 仍需应用实际调用路径、跨进程/重启、不可访问的系统存储和多用户边界验证；当前往返仅证明本机当前用户的原生 API 语义，不是完整产品验收。