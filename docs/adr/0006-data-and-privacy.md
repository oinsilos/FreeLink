# ADR 0006：数据模型、迁移与隐私边界

- 状态：schema v1、内存凭据适配器与隐私边界已验证；持久化后端和平台凭据适配器待完成
- 日期：2026-12-19

## 决策

FreeLink 的数据层以显式 `schema_version` 开始。当前 v1 定义 `Device`、`SessionRecord`、`TaskRecord`、`AuditEvent` 和 `LocalDataPolicy`；`Store` 提供 snapshot 与版本检查。未来持久化实现必须保留相同版本门，不接受高于当前版本的 snapshot。

## 默认隐私策略

`LocalDataPolicy::default()` 不保留原始音频和全屏截图。v1 snapshot 不包含 secret、token、原始音频、全屏截图或屏幕文本字段。审计事件只保存 provider 标识和 `redacted=true`；token 与 screen text 即使作为函数输入也不得进入序列化结构。

## 凭据边界

`CredentialStore` 以 opaque bytes 和 key 为接口；当前仅实现 `MemoryCredentialStore`，用于测试和协议原型，不是生产秘密存储，也不写入 `Store` snapshot。缺失凭据返回显式 `NotFound`，删除返回是否实际删除。Windows Credential Manager、Android Keystore/EncryptedSharedPreferences 与 Linux Secret Service 适配器仍未实现，不能据此宣称平台密钥链支持。

## 已验证

- schema snapshot 包含版本、设备、会话、任务和审计集合。
- 当前 schema 可加载；未来 schema 被拒绝。
- 审计序列化不包含 token 或 screen text。
- 默认策略关闭原始音频和全屏截图留存。
- `CredentialStore` 内存适配器支持 opaque bytes 的 put/get/delete、显式缺失语义和重复删除语义；凭据不会进入 Store snapshot。
- 7 项迁移/隐私/凭据测试通过；凭据测试覆盖覆盖写入、二进制字节、值所有权及 key/实例隔离。workspace Clippy 和 Rust 全量 tests 通过。

## 未完成门槛

当前 `Store` 是内存原型，不是 SQLite 持久化。当前 snapshot 测试只证明独立凭据容器的值不出现在该 snapshot 中，不证明实际磁盘、日志或平台密钥链不泄漏。仍需实现前滚 migration、真实持久化路径的秘密字段不落盘验证、缓存清理、以及 Windows Credential Manager、Android Keystore/EncryptedSharedPreferences、Linux Secret Service 的生产 `CredentialStore` 适配器和平台语义验证。