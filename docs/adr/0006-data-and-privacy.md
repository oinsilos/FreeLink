# ADR 0006：数据模型、迁移与隐私边界

- 状态：schema v1 与内存 snapshot 原型已实现；持久化后端和平台凭据实验待完成
- 日期：2026-12-19

## 决策

FreeLink 的数据层以显式 `schema_version` 开始。当前 v1 定义 `Device`、`SessionRecord`、`TaskRecord`、`AuditEvent` 和 `LocalDataPolicy`；`Store` 提供 snapshot 与版本检查。未来持久化实现必须保留相同版本门，不接受高于当前版本的 snapshot。

## 默认隐私策略

`LocalDataPolicy::default()` 不保留原始音频和全屏截图。v1 snapshot 不包含 secret、token、原始音频、全屏截图或屏幕文本字段。审计事件只保存 provider 标识和 `redacted=true`；token 与 screen text 即使作为函数输入也不得进入序列化结构。

## 已验证

- schema snapshot 包含版本、设备、会话、任务和审计集合。
- 当前 schema 可加载；未来 schema 被拒绝。
- 审计序列化不包含 token 或 screen text。
- 默认策略关闭原始音频和全屏截图留存。
- 4 项迁移/隐私测试、workspace Clippy 和 Rust 全量 tests 通过。

## 未完成门槛

当前 `Store` 是内存原型，不是 SQLite 持久化。仍需实现前滚 migration、秘密字段不落盘测试、审计脱敏测试、缓存清理，以及 Windows Credential Manager、Android Keystore/EncryptedSharedPreferences、Linux Secret Service 的 `CredentialStore` 抽象和平台语义验证。