# ADR 0005：Flutter ↔ Rust 桥接与核心 DTO

- 状态：FRB 版本已锁定；核心模型切片已实现，Flutter UI 往返仍待完成
- 日期：2026-12-19

## 决策

FreeLink 使用 `flutter_rust_bridge` 2.13.0。Rust core 对 Flutter 只暴露 FreeLink 自有 API/DTO，不泄露 RustDesk 或 Freefall 内部类型。当前 Rust core 提供稳定版本 API，以及最小会话模型、事件订阅、任务取消和可序列化 snapshot。

## 已实现模型

`SessionManager` 创建带 `id` 和 `peer_id` 的会话；`Session` 能启动任务；`EventSubscription` 提供非阻塞 `try_next`；`SessionManager::publish` 广播 `SessionEvent`；`cancel_task` 首次取消返回 true、重复取消返回 false，并发布唯一 `TaskCancelled` 事件。`SessionSnapshot` 的 JSON 字段固定为 `id`、`peer_id`、`state`、`tasks`，测试锁定字段顺序和值。

## 已实现 API

FRB 生成的窄 API 现在包含：`coreVersion()`、`createSessionSnapshot(peerId)`、`cancelTaskPreview()`。其中后两个函数在 Rust 内部创建会话/任务并返回稳定 snapshot 或取消结果；Dart 不接触 `SessionManager`、锁、订阅队列或 RustDesk/Freefall 类型。

真实 Flutter 页面已接入 `RustLib.init()`：`CorePage` 显示 Rust 版本、session peer 和 ready 状态，并提供 dry-run 取消按钮；widget test 使用 mock API 验证可见状态和取消调用。现有真实 bridge test 仍验证 native library 的版本往返。
## 已验证

- FRB `2.13.0` 已在 Cargo/pubspec 和生成配置中锁定，`dart-opaque` 保持启用。
- `freelink_core` 会话模型测试 3 项通过。
- workspace Clippy `-D warnings`、Rust 全量 tests 通过。


## 未完成门槛

仍需在真实 Flutter `main()` 中调用 `RustLib.init()` 后展示版本/会话状态，并用 Flutter integration/widget tests 验证 Rust 返回值、事件订阅和取消任务。不得手工修改生成 Dart 文件；修改 Rust API 后应重新运行 FRB codegen 并检查生成差异。
