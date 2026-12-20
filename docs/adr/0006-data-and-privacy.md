# ADR 0006：数据模型、迁移与隐私边界

- 状态：schema v1、SQLite snapshot 持久化/清理、内存凭据及 Windows 原生凭据适配已验证；Linux Secret Service 已通过隔离系统服务 CI 验收；Android Keystore instrumentation 与模拟器进程终止后读回已通过；完整 CRUD 设备测试与完整产品验收待完成
- 日期：2026-12-19

## 决策

FreeLink 的数据层以显式 `schema_version` 开始。当前 v1 定义 `Device`、`SessionRecord`、`TaskRecord`、`AuditEvent` 和 `LocalDataPolicy`；`Store` 提供 snapshot 与版本检查。未来持久化实现必须保留相同版本门，不接受高于当前版本的 snapshot。

## 默认隐私策略

`LocalDataPolicy::default()` 不保留原始音频和全屏截图。v1 snapshot 不包含 secret、token、原始音频、全屏截图或屏幕文本字段。审计事件只保存 provider 标识和 `redacted=true`；token 与 screen text 即使作为函数输入也不得进入序列化结构。

## 凭据边界

`CredentialStore` 以 opaque bytes 和 key 为接口；`MemoryCredentialStore` 仅用于测试和协议原型，不是生产秘密存储。Windows 的 `WindowsCredentialStore` 固定依赖 `keyring 3.6.3`（MIT OR Apache-2.0），直接选用原生 `WinCredential`，避免默认后端被替换为内存 mock；使用 `FreeLink/credentials/` target 前缀，按当前 Windows 用户存储，不进行应用内加密或明文文件回退。Linux 的 `LinuxCredentialStore` 固定启用 keyring `sync-secret-service` + `crypto-rust`，显式构造 Secret Service credential，使用默认 collection，service `FreeLink/credentials` 和 account `FreeLink/<key>`；不启用 keyutils 或文件后备。两端系统库错误均映射为不含 key/value 的 `InvalidInput` 或 `Unavailable`；缺失返回 `NotFound`，删除缺项返回 false。key 是非敏感标识，不能包含 token 或用户秘密。Android 由 Dart `AndroidCredentialStore` 通过固定 `dev.freelink/credentials` MethodChannel 调用 Kotlin `AndroidCredentialCipher`，在 Android Keystore 保存 AES-GCM 密钥，Android 私有 app-support 目录只存带版本和 key identity 的密文 envelope；通道仅暴露 encrypt/decrypt，错误使用稳定 code，不携带秘密或 provider 异常。密钥仅在写入时创建，解密时不存在则失败，不会重建密钥伪装旧密文可恢复。

## 已验证

- schema snapshot 包含版本、设备、会话、任务和审计集合。
- 当前 schema 可加载；未来 schema 被拒绝。
- 审计序列化不包含 token 或 screen text。
- 默认策略关闭原始音频和全屏截图留存。
- `CredentialStore` 内存适配器支持 opaque bytes 的 put/get/delete、显式缺失语义和重复删除语义；凭据不会进入 Store snapshot。
- 7 项迁移/隐私/凭据测试通过；凭据测试覆盖覆盖写入、二进制字节、值所有权及 key/实例隔离。workspace Clippy 和 Rust 全量 tests 通过。
- `DataPathObservation` 已接入 `Store` snapshot；`AuditEvent::from_path` 从同一 `DataPath` 生成审计事实，测试确认 snapshot 与 audit 的目的端和状态一致，未结束的 observation 不允许写入 Store。
- 路径生命周期记录开始/停止时间；停止幂等，停止后拒绝迟到观测，且停止时间早于开始时间会被拒绝。该模型验证的是本地观测契约，不代表真实 Provider、采集器或网络发送已接入。

- Store 会在完整解析和校验后原子替换内存实体；设备、会话、任务、审计和已结束的数据路径观测都会恢复。重复实体 ID、类型错误、未结束观测及设备/会话/任务间的悬空引用会被拒绝，失败不会修改已有状态。
- schema v0 到 v1 的前滚迁移已实现：补齐 `path_observations` 集合并升级版本；不符合 v0 形状的快照拒绝，未来版本拒绝。SQLite 保存时也会先迁移再写入。
- 读取时校验 SQL 字段类型及 SQL/JSON 版本一致性，损坏类型返回错误而不是 panic。
- SQLite 保存和读取都会递归拒绝 `token`、`screen_text`、`raw_audio`、`fullscreen_screenshot` 字段；测试覆盖顶层及嵌套字段，拒绝写入不会覆盖现有快照。
- 任务清理现在可通过 `SqliteStore::cleanup_task_with_artifacts` 同步清除数据库中的任务/路径观测与受限工件目录；仅允许 `cache/<task_id>`、`media/<task_id>`、`temp/<task_id>`，拒绝空 ID、分隔符、NUL、符号链接区域和非目录目标。未知区域及其他任务保留。该机制清理应用管理的临时工件，不证明磁盘取证意义上的安全擦除。
- Store 写入侧同样校验引用：`open_session`、`add_task`、`record_audit` 返回 `Result`，拒绝未知父实体；路径观测拒绝未知任务。
- Android Keystore JVM cipher 单测已在 CI run `50545989150` attempt 2 通过；仅验证可测 envelope/格式逻辑，不作为真实 Android Keystore 证据。修正提交 `51524a3` 的 CI run `50590076679` Android job `156101889928` 已在 API 35 x86_64 模拟器通过 2 项真实 Keystore instrumentation 测试，以及 write → adb force-stop → 新进程 read（包含 envelope 检查和删除）。write 使用 `--keep-app-running` 避免 Flutter driver 默认卸载应用清除数据。该证据不涵盖设备重启、备份恢复、密钥丢失或默认 CRUD 设备用例。
- SQLite 15 项测试、工件清理 4 项测试通过；Store 恢复/迁移测试 18 项通过；成功路径在关闭连接后显式删除临时数据库。Windows Rust workspace 合计 83 项测试通过（另有 1 个仅供子进程调用的 ignored helper）、Clippy `-D warnings` 通过。Linux store 已实现，CI run `50519025580` Ubuntu Rust job `155879968374` 的隔离 D-Bus/Gnome Keyring CRUD、无服务检查及 Rust 全量质量门通过；不代表桌面交互解锁或服务重启已验证。
- 真实 SQLite 读事务阻塞提交的测试确认：提交失败保留旧快照，释放读锁后原连接可重试写入，重开仍能读取新快照；外部 SQL 插入嵌套敏感字段后，读取接口也会拒绝。

当前 `Store` snapshot 已支持完整实体恢复和 schema v0→v1 前滚迁移；SQLite 持久化原型仍不是完整的生产数据库迁移系统：尚需磁盘故障恢复和并发压力验证。当前 SQLite 测试不证明磁盘取证意义上的秘密不可恢复，也不涵盖 Android/Linux 平台。任务工件清理覆盖应用管理的临时目录，不是安全擦除。Android Keystore 与进程终止后持久性已通过上述模拟器测试；完整 CRUD 设备测试、设备重启、备份恢复、密钥丢失和完整产品验收仍待实证；Linux Secret Service 适配已通过上述隔离服务 CI，桌面解锁交互与服务重启恢复尚未验证。
