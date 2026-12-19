# 跨平台凭据存储适配设计

日期：2026-12-20

## 目标与范围

为 FreeLink 凭据存储补齐 Linux 与 Android 的生产适配，保持 Windows Credential Manager 实现。凭据必须与 SQLite snapshot、普通偏好设置和日志隔离；平台安全存储不可用时显式返回不可用错误，不得回退至明文、普通文件或内存存储。`MemoryCredentialStore` 仅用于测试和协议原型。

本设计仅覆盖凭据字节的安全写入、读取和删除；不包含设备配对协议、凭据轮换策略、UI、云端同步或完整产品发布合规评估。

## 方案

### Linux

实现 Linux 专用凭据存储，通过 Secret Service 标准接口保存 FreeLink namespace 下的 opaque bytes。无 Secret Service、服务被锁定或拒绝访问时返回不可用；不存在的键返回缺失，重复删除返回 false。不启用文件后备或明文回退。

### Android

由 Dart 应用层实现 Android 凭据存储，通过 Flutter `MethodChannel` 调用 Kotlin 侧 Android Keystore-backed AES-GCM；不要求 Rust 直接调用 Flutter channel 或 JNI。AES 密钥由 Android Keystore 创建并持有，不导出。Dart 在 Android 私有应用存储中保存带版本、nonce 与密文的记录，普通存储中只出现密文。认证标签失败、格式/版本错误、Keystore 不可用或通道失败均返回明确错误，不尝试其他后端。

随机 nonce 由 Android 安全随机源生成且同一密钥下不得复用；加密格式含版本字段。系统备份/恢复后若密钥丢失，读取必须失败并要求重新认证，不暴露旧明文，也不得自动新建密钥后掩盖旧密文不可读。

### 错误语义与输入

统一应用层接口提供 `put/get/delete` 语义。空键、包含 NUL 的键及平台不支持的键格式返回输入错误；系统服务、磁盘、Keystore 或通道故障不泄漏秘密内容，返回不可用错误。成功写入后读取返回原始 bytes；覆盖写入替换同键值；删除不存在的键返回 false。

## 测试与验收

1. Linux Rust 层测试 opaque bytes round-trip、覆盖、键隔离、缺失、重复删除、无效键及错误映射。
2. Linux 集成测试在隔离的 Secret Service 桌面会话验证真实写读删；无服务环境验证明确失败，不能将缺失服务标为通过。
3. Android Kotlin 单元测试验证不同 nonce、密文格式、篡改与错误密文拒绝；Dart fake MethodChannel 测试验证调用契约与错误映射。Android 设备/模拟器另验证真实 Keystore 往返、覆盖、删除及重启后读取。
4. 构建门包括 Linux workspace tests/clippy 与 Android APK 构建；构建通过不等于真实凭据测试通过。
5. 工程计划只在平台证据通过后更新完成状态；真实设备验证缺失时明确保留未完成。

## 备选方案与取舍

- Linux 可用 keyring crate 的 Secret Service backend，必须禁用默认及文件 fallback feature。
- AndroidX `EncryptedSharedPreferences` 集成便利但 API 已弃用，不选。
- Rust 经 JNI 调用 Keystore 会引入 Flutter engine/context 生命周期复杂度；Flutter MethodChannel 应由 Dart 发起，因此采用 Dart CredentialStore 调用 Kotlin 原生 cipher。

## 安全边界

Secret Service 与 Android Keystore 是凭据保护边界。此设计不保证抵御已控制当前用户进程或已解锁设备的恶意软件；不得将秘密写入日志、诊断输出、Store snapshot 或普通 UI 状态。测试只使用专用随机凭据并在完成后清理。
