# 跨平台凭据存储适配实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 为 FreeLink Rust core 补齐 Linux Secret Service 与 Android Keystore-backed AES-GCM 凭据适配，沿用统一 `CredentialStore` API，失败时不降级。

**Architecture:** Linux 使用 `keyring` crate 的 Secret Service 后端并关闭所有其他后端。Android 由 Dart 应用层 CredentialStore 经 Flutter MethodChannel 调用 Kotlin Android Keystore 执行 AES-GCM，密文记录在 Android 私有应用存储中。Windows Credential Manager 和测试专用 `MemoryCredentialStore` 保持现状。

**Tech Stack:** Rust 2024、keyring 3.6.3/Secret Service、Flutter MethodChannel、Kotlin、Android Keystore `AES/GCM/NoPadding`、JUnit/Flutter integration tests、GitHub Actions。

---

## 文件范围

- Modify `crates/freelink_core/Cargo.toml`：为 Linux 单独配置无明文回退的 Secret Service 后端依赖。
- Modify `crates/freelink_core/src/credentials.rs`：Linux CredentialStore，统一错误映射。
- Create `crates/freelink_core/tests/linux_credentials.rs`：Linux 后端的可用服务测试与无服务行为验证（需显式测试环境条件）。
- Modify `lib/` credential API and `pubspec.yaml` only for required platform storage support: Dart Android CredentialStore using app-private storage and MethodChannel.
- Create `test/credentials/` Dart tests for Android store and channel contract.
- Modify `android/app/src/main/kotlin/dev/freelink/freelink/MainActivity.kt`：MethodChannel 方法分发。
- Create `android/app/src/main/kotlin/dev/freelink/freelink/AndroidCredentialCipher.kt`：Keystore key 管理、AES-GCM 加解密与格式校验。
- Create `android/app/src/test/kotlin/dev/freelink/freelink/AndroidCredentialCipherTest.kt`：本地 JVM 测试可测逻辑。
- Create `integration_test/credential_store_test.dart`：真机/模拟器调用与重启持久性 smoke test。
- Modify `.github/workflows/ci.yml`：安装 Secret Service 测试 daemon 的 Linux job；Android job 编译并运行现有可用单元/契约检查。
- Modify `docs/superpowers/plans/2026-12-19-freelink-technical-validation-and-engineering-plan.md`：只在实证通过后更新 Task 6 状态与数据。

## Task 1：Linux Secret Service 后端

**Files:** `crates/freelink_core/Cargo.toml`, `crates/freelink_core/src/credentials.rs`, `crates/freelink_core/tests/linux_credentials.rs`

- [x] **Step 1: 写 Linux 凭据契约测试**

测试用 `LinuxCredentialStore` 验证二进制值写/读、覆盖、不同键隔离、缺失键为 `NotFound`、两次删除结果 `true/false`、空键与含 NUL 键为 `InvalidInput`。测试仅在检测到明确配置的 Secret Service session 时执行真实后端用例；默认 Linux CI 启动隔离的 `dbus-run-session` 与 `gnome-keyring-daemon --unlock`，不使用开发者桌面钥匙串。

- [x] **Step 2: 确认红灯**

Linux 契约测试先于适配代码提交；CI run `50517348970` 的 Ubuntu Rust job `155874742329` 已确认在编译该测试时因 `E0432: unresolved import freelink_core::credentials::LinuxCredentialStore` 失败。Windows Rust 与三个 Flutter 构建 job 均通过；该运行是预期 API 缺失红灯，不是额度或网络失败。

- [x] **Step 3: 锁定 Linux-only 依赖配置**

已锁定 keyring 3.6.3 的 `sync-secret-service` 与 `crypto-rust`。`cargo tree -p freelink_core -e features --target x86_64-unknown-linux-gnu` 显示这两个 feature 和 `dbus-secret-service`；没有启用 `linux-native`/keyutils fallback。Windows target 保持单独 `windows-native`。Windows 本机 Linux target 编译受 dart-sys 交叉编译 gcc 及 libdbus pkg-config sysroot 限制，不能视为 Linux 构建结果。

- [x] **Step 4: 实现最小后端**

已添加 `LinuxCredentialStore`，明确构造 `SsCredential`（避免 keyring 全局默认 builder/mocking 选择），使用默认 collection，service 为 `FreeLink/credentials`、account 为 `FreeLink/<key>`；空键/NUL 键预先拒绝，`NoEntry`/参数错误按契约映射，其余错误统一 `Unavailable`。仅使用 Secret Service，无其他后备。

- [ ] **Step 5: 运行 Linux 契约测试及质量门**

实现与 CI 已配置隔离 D-Bus 下的真实 CRUD 和无 Secret Service 子进程验证。Windows 本地通过 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`；Linux 交叉编译因无 Linux GCC/sysroot 与 pkg-config 配置未能执行，WSL 无 Cargo。Secret Service 集成尚未由新 CI 验收。基线 workflow run `50517348970` 已确认 API 缺失红灯；Linux 专项通过后再勾选此步骤。

## Task 2：Android 原生 Keystore cipher

**Files:** `AndroidCredentialCipher.kt`, `AndroidCredentialCipherTest.kt`, Android Gradle test configuration only if required.

- [ ] **Step 1: 写 cipher JVM 单元测试**

先定义可测格式/逻辑契约：加密相同明文两次输出 nonce 不同；版本化 blob 可解密原字节；篡改密文、错误 tag、未知版本均失败；密钥别名固定为 FreeLink 专用；API 不暴露任何导出密钥方法。

- [ ] **Step 2: 确认测试红灯**

Run: `cd android && ./gradlew :app:testDebugUnitTest`
Expected: 失败，因为 cipher 实现尚不存在。

- [ ] **Step 3: 实现 Android Keystore AES-GCM**

使用 `KeyGenerator.getInstance("AES", "AndroidKeyStore")` 创建/取得专用密钥；`Cipher.getInstance("AES/GCM/NoPadding")`，每次加密由 provider 生成 IV，记录格式为版本字节 + IV 长度/IV + ciphertext/tag。解密拒绝未知版本、非法 IV 长度和认证失败，不重建丢失密钥来覆盖旧密文。

- [ ] **Step 4: 执行 JVM 测试**

Run: `cd android && ./gradlew :app:testDebugUnitTest`
Expected: cipher 格式、nonce、tamper 与未知版本用例通过。Keystore provider 依赖 Android API 时，将 codec 测试与设备集成测试拆分，不以 JVM fake 当作真实 Keystore 证据。

## Task 3：Android Dart 存取与 MethodChannel 契约

**Files:** `lib/` credential API, `test/credentials/`, `MainActivity.kt`, `credential_store_test.dart`。

- [ ] **Step 1: 写 Dart 契约测试**

验证 Android 记录只存带版本的密文字节；平台加解密调用按 key 和 bytes 传参；成功时 round-trip/覆盖/删除/缺失语义一致；通道失败和 tag 验证失败映射 `Unavailable`；原始明文不写入普通存储测试目录。以 fake MethodChannel 测试 Dart 层行为，不伪称 Keystore 已测。

- [ ] **Step 2: 验证测试失败**

Run: `flutter test test/credentials/`
Expected: 在 Dart Android adapter 尚不存在时，测试因引用缺失 API 而失败。

- [ ] **Step 3: 实现 Flutter MethodChannel**

在 MainActivity 注册唯一、固定名称的 `dev.freelink/credentials` channel，限制方法为 `encrypt` / `decrypt`；arguments 只接收 byte arrays 与格式 version，不把 secret 内容拼进异常。原生错误只返回稳定错误 code，不带 key/value/provider exception 字符串。

- [ ] **Step 4: 实现 Dart Android CredentialStore**

使用 Android 私有 `filesDir` 对应的 Flutter app-support directory 下专用子目录，仅写密文 envelope。通过 MethodChannel 调用 Kotlin cipher；文件名由 key 的 SHA-256 派生以避免键路径注入，内容中保留用于一致性验证的 key identity，不记录原始 key。写入采用同目录临时文件后原子替换；读、删缺项对齐接口语义。磁盘/通道/Keystore 故障为 `Unavailable`。

- [ ] **Step 5: 运行 Dart/Rust 质量检查**

Run: `flutter analyze`、`flutter test`、FRB regeneration check、Rust workspace tests。
Expected: 所有契约测试通过；Flutter MethodChannel 是 Dart 发起调用，Rust 不调用 MethodChannel 或 JNI。

## Task 4：系统级验证与 CI

**Files:** `integration_test/credential_store_test.dart`, `.github/workflows/ci.yml`。

- [ ] **Step 1: 写 Android 设备测试**

调用真实生产 store，写入随机 opaque bytes、覆盖、读回、删除、重复删除；重启应用后再次验证持久性；另外验证底层 Android 私有目录只包含加密 envelope、不出现原始测试明文。用测试专用 key 并通过 `tearDown` 删除。

- [ ] **Step 2: 验证设备测试在未实现时失败**

Run: `flutter test integration_test/credential_store_test.dart`（在已连接 Android emulator/device 配置下）。
Expected: 当前没有 Android store 时失败；若设备不可用则记录为未执行，不得改报通过。

- [ ] **Step 3: CI 配置**

Ubuntu Rust job 配置安装 `libdbus-1-dev`/`pkg-config`，运行无服务检查、隔离 D-Bus + Gnome Keyring CRUD 检查，并隔离 XDG 数据及运行目录。Flutter 的 Linux/APK jobs 同样安装主机 Rust 构建所需 D-Bus 开发库。实际新 CI 运行尚未开始。Android job 还未完成 unit 检查配置。

- [ ] **Step 4: 全量门禁**

Run: `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`flutter analyze`、`flutter test`、`flutter build apk --debug`、Linux Secret Service integration tests、Android device test（若可用）。
Expected: 有设备的系统测试全通过；不可用的系统测试明示未验证，Task 6 不整体勾选完成。

## Task 5：记录验收范围

**Files:** `docs/superpowers/plans/2026-12-19-freelink-technical-validation-and-engineering-plan.md`, `docs/adr/0006-data-and-privacy.md`。

- [ ] **Step 1: 更新 Task 6 凭据进度**

记录各平台实现 commit、目标 OS/设备/daemon、命令和真实测试结果，区分构建/契约/系统凭据测试。Linux Secret Service 和 Android Keystore 证据不齐时继续保留未完成标记。

- [ ] **Step 2: 完成差异自审**

检查凭据不进入 snapshot、普通偏好存储与日志；不存在 fallback feature；错误输出不含秘密；密钥不可导出；Android 密钥丢失不会自动替换并伪装旧凭据可恢复。

- [ ] **Step 3: 提交与 CI 验收**

每个通过验证的纵切独立提交。推送后通过 `gh run view` 确认 Windows/Linux Rust、Windows/Linux Flutter、Android APK jobs 结论；设备级证据单独记录，不以云 CI 编译结果替代。

---

## 自审

- 设计范围的 Linux Secret Service、Android Keystore AES-GCM、统一错误语义、真实系统测试、备份/密钥丢失边界和计划记录均映射到任务。
- Android 方案按 Flutter 实际调用层设计：Dart 发起 MethodChannel；Rust 不直接调用 Flutter channel/JNI。Keystore AES-GCM 密钥只留在系统密钥库，Dart 私有目录仅保存密文。
- Linux 只开 Secret Service backend；CI daemon 的实现和 available package 在 runner 上需实测，若 daemon 缺失就报告验证未完成，禁止启用文件后端绕过。
- 本计划没有声称系统级测试已运行；设备/daemon不可用时明确区分构建通过和凭据行为未验证。
