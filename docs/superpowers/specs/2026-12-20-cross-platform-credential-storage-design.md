# 跨平台凭据存储适配设计

日期：2026-12-20

## 目标与范围

为 `freelink_core::CredentialStore` 补齐 Linux 与 Android 的生产凭据存储适配，保持已有 Windows Credential Manager 实现。凭据必须与 SQLite snapshot、普通偏好设置和日志隔离；平台安全存储不可用时显式返回 `CredentialError::Unavailable`，不得回退至明文、文件或内存存储。`MemoryCredentialStore` 继续仅供测试和协议原型使用。

本设计只覆盖凭据字节的安全写入、读取和删除；不包含设备配对协议、凭据轮换策略、UI、云端同步或完整产品发布合规评估。

## 方案

### Linux

实现 Linux 专用 `CredentialStore`，通过 Secret Service 标准接口写入和读取服务项。键映射到 FreeLink 专属 service/account 属性，凭据值按 opaque bytes 传递。无 Secret Service、服务被锁定或拒绝访问时返回 `Unavailable`；不存在的键映射为 `NotFound`，重复删除返回 `false`。不启用文件后端或明文回退。

### Android

保留统一 Rust `CredentialStore` 接口。Android Kotlin 侧通过 Flutter `MethodChannel` 提供 Keystore-backed AES-GCM 加/解密操作；AES 密钥由 Android Keystore 创建并持有，不导出。Rust 侧以 Android 私有应用存储保留带版本、nonce 与密文的记录，并调用平台通道完成加解密；普通存储中只出现密文。认证标签失败、格式/版本错误、Keystore 不可用或通道失败均返回明确错误，不尝试其他后端。密文落盘与 key namespace 采用 FreeLink 专属范围，避免与其他用途冲突。

随机 nonce 必须由 Android 安全随机源生成，且同一密钥下不得复用；加密格式含版本字段以便未来迁移。该设计不宣称 Android 系统备份/恢复后密钥与密文必然可共同恢复，密钥丢失时应报不可用/解密失败并要求重新认证，不暴露旧明文。

### 错误语义与输入

沿用 `CredentialError::{NotFound, InvalidInput, Unavailable}`。空键、包含 NUL 的键及平台不支持的键格式返回 `InvalidInput`；系统服务、磁盘、Keystore 或通道故障不泄漏秘密内容，返回 `Unavailable`。写入成功后读取应返回原始 bytes；覆盖写入替换同键值；删除不存在的键返回 `false`。

## 测试与验收

1. Rust 层对各平台适配测试 opaque bytes round-trip、覆盖、键隔离、缺失、重复删除、无效键与故障映射。
2. Linux 集成测试在可用 Secret Service 的桌面会话验证真实写读删；无服务的环境验证明确失败，不将此环境标为通过。
3. Android Kotlin 单元测试验证密文格式、不同 nonce、篡改/错误密文拒绝、密钥不可导出边界；平台通道契约验证 Rust 请求与原生响应/错误映射。Android 设备或模拟器验证真实 Keystore 往返、覆盖、删除及重启后读取。
4. 构建门包括 Linux workspace tests/clippy 与 Android APK 构建；构建通过不等同真实系统凭据测试通过。
5. 更新工程计划中的 Task 6 凭据库实验，仅在相应平台证据通过后标记完成；真实设备验证缺失时明确保留未完成。

## 备选方案与取舍

- 使用跨平台 keyring crate 提供 Linux Secret Service：接口简洁，但须确认 Linux backend 与桌面服务失败语义；避免自动启用明文/file backend。
- Android 使用 AndroidX `EncryptedSharedPreferences`：集成简便，但其 API 已弃用，因此不选。
- Android 由 Rust 自行加密并保存：增加密钥导出/边界风险，因此不选；Keystore 操作和 AES-GCM 留在原生端。

## 安全边界

Secret Service 与 Android Keystore 是凭据保护边界。此设计不保证抵御已控制当前用户进程或已解锁设备的恶意软件；不将秘密写入日志、诊断输出、Store snapshot 或普通 UI 状态。测试只使用专用随机凭据并在完成后清理。
