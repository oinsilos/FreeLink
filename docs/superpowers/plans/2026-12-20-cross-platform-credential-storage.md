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

- [x] **Step 5: 运行 Linux 契约测试及质量门**

实现提交 `80da9c7` 的 CI run `50519025580` 中 Ubuntu Rust job `155879968374` 已通过：fmt、Clippy `-D warnings`、隔离 D-Bus + Gnome Keyring 的真实 Secret Service CRUD、无服务子进程检查及 workspace tests 均成功；Linux Flutter job 也已通过。Windows 本地质量门先前通过；本机 Linux 交叉编译受 GCC/sysroot 限制，不作为平台证据。基线 run `50517348970` 为 API 缺失红灯。该验证不涵盖桌面交互解锁或 daemon 重启恢复。

## Task 2：Android 原生 Keystore cipher

**Files:** `AndroidCredentialCipher.kt`, `AndroidCredentialCipherTest.kt`, Android Gradle test configuration only if required.

- [x] **Step 1: 写 cipher JVM 单元测试**

先定义可测格式/逻辑契约：加密相同明文两次输出 nonce 不同；版本化 blob 可解密原字节；篡改密文、错误 tag、未知版本均失败；密钥别名固定为 FreeLink 专用；API 不暴露任何导出密钥方法。

- [ ] **Step 2: 确认测试红灯**

现有记录没有保留 cipher JVM 单测在实现前的预期失败输出；不能据此勾选 TDD 红灯已确认。

- [x] **Step 3: 实现 Android Keystore AES-GCM**

使用 `KeyGenerator.getInstance("AES", "AndroidKeyStore")` 创建/取得专用密钥；`Cipher.getInstance("AES/GCM/NoPadding")`，每次加密由 provider 生成 IV，记录格式为版本字节 + IV 长度/IV + ciphertext/tag。解密拒绝未知版本、非法 IV 长度和认证失败，不重建丢失密钥来覆盖旧密文。

- [x] **Step 4: 执行 JVM 测试**

Android Keystore AES-GCM 生产 cipher、Dart `AndroidCredentialStore`、固定 MethodChannel、fake-channel 合约测试，以及 Android Keystore instrumentation 测试代码均已实现。Android JVM cipher tests 和 Flutter tests 已在 CI run `50545989150` attempt 2 通过；JVM 检查不等同真实 Keystore 验收。旧模拟器未启动（runner 日志确认无 `/dev/kvm` 权限及 adb daemon 连接失败），所以真实 Android Keystore 和进程 force-stop 后读取尚未执行。run `50575278225` 在 emulator step 挂起后取消；run `50576338973` 在 APK build 开始后约 5 分 43 秒被取消，JVM/emulator steps 均未开始；run `50577206326` 在 APK build step 尚无 started_at 时被取消。当前 workflow 已去掉 KVM 预检与强制加速，最新完整设备 CI 尚待运行。

## Task 3：Android Dart 存取与 MethodChannel 契约

**Files:** `lib/` credential API, `test/credentials/`, `MainActivity.kt`, `credential_store_test.dart`。

- [x] **Step 1: 写 Dart 契约测试**

验证 Android 记录只存带版本的密文字节；平台加解密调用按 key 和 bytes 传参；成功时 round-trip/覆盖/删除/缺失语义一致；通道失败和 tag 验证失败映射 `Unavailable`；原始明文不写入普通存储测试目录。以 fake MethodChannel 测试 Dart 层行为，不伪称 Keystore 已测。

- [ ] **Step 2: 验证测试失败**

现有记录没有保留 Dart credential contract tests 在 adapter 实现前的预期失败输出；不能据此勾选 TDD 红灯已确认。

- [x] **Step 3: 实现 Flutter MethodChannel**

使用固定 `dev.freelink/credentials` channel，仅接受 encrypt/decrypt 与 version/identity/bytes；原生错误不带秘密内容。该 MethodChannel 实现与 Flutter fake-channel tests 已存在。

- [x] **Step 4: 实现 Dart Android CredentialStore**

Dart adapter 使用 Android 私有 `filesDir` 对应的 Flutter app-support directory 下专用子目录，仅写密文 envelope；文件名是 key 的 SHA-256，envelope 内保留 key identity 而不记录原始 key；写入采用同目录临时文件替换；缺失语义正确；磁盘/通道/Keystore 错误映射 `Unavailable`。fake-channel 契约测试覆盖这些行为。实现与测试代码已存在并由 CI run `50545989150` attempt 2 的 Flutter tests 通过。

- [x] **Step 5: 运行 Dart/Rust 质量检查**

当前凭据专项本地重新运行的 Flutter fake-channel 契约测试共 18 项通过；CI run `50545989150` attempt 2 中 flutter analyze/flutter test、Linux/Windows Rust 与 Android JVM cipher 等步骤通过。Gradle 本机复跑受 wrapper 下载 SSL 证书校验失败阻断；此次 workflow 修改及设备级 Keystore 测试仍未由新 CI 验证。

## Task 4：系统级验证与 CI

**Files:** `integration_test/credential_store_test.dart`, `.github/workflows/ci.yml`。

- [x] **Step 1: 写 Android 设备测试**

调用真实生产 store，写入随机 opaque bytes、覆盖、读回、删除、重复删除；重启应用后再次验证持久性；另外验证底层 Android 私有目录只包含加密 envelope、不出现原始测试明文。用测试专用 key 并通过 `tearDown` 删除。

- [ ] **Step 2: 验证设备测试在未实现时失败**

现有记录没有保存 emulator 连接下的预期失败结果；旧 runner 未能启动设备，故该前置红灯和系统行为均不能标为验证。

- [x] **Step 3: CI 配置**

Linux Secret Service、无服务行为与 Android/Linux/Windows 构建 workflow 均已配置。CI run `50576338973` 中其他四个 matrix jobs 通过、APK 的 Flutter analyze/tests 通过；`flutter build apk` 运行约 5 分 43 秒后随 run 一起取消，未完成且没有可用运行中日志。Keystore JVM 与 emulator step 均未开始。当前证据不支持判定 APK 构建卡死或模拟器失败，需完整新运行确认。

- [ ] **Step 4: 全量门禁**

Run `50583124856` 中 x86_64 emulator 在 `/dev/kvm` 授权后成功启动；instrumentation 的 2 项测试通过，Flutter `write` phase 通过，force-stop 成功，但 read phase 报 `Failed to start Dart Development Service`。Run `50584144955` 继续确认：`--no-dds` 后 write phase 通过；read phase 仍报 `streamListen: invalid 'streamId' parameter: integration_test.VmServiceProxyGoldenFileComparator`。Run `50585862645` 使用标准 `flutter drive` host driver 后，instrumentation 2 项及 write phase 通过，force-stop 执行，read phase 实际运行但报 `CredentialException(notFound)`。核对 Flutter 3.50.2 SDK 的 `FlutterDriverService.stop()` 确认 drive 默认结束时会卸载应用，清除应用私有数据；本次 write 调用未设置保留应用，因此该结果不能证明生产存储在单纯进程重启后丢失记录。现已仅给 write 调用加上 `--keep-app-running`，其后仍执行 adb force-stop；修正提交 `51524a3` 的 CI run `50590076679` 全部 5 个 jobs 成功。Android job `156101889928` 在 API 35 x86_64 模拟器上通过 instrumentation 2 项；06:24:27 UTC write phase 通过并保留应用，随后 adb force-stop，06:24:49 UTC 新进程 read phase 通过（包含读回、密文 envelope 检查及删除）。该证据验证本模拟器上的进程终止后持久性，不涵盖设备重启、密钥丢失、备份恢复或所有 Android 设备；该次 workflow 未运行默认 crud phase；当前已补充独立 crud 调用，覆盖/重复删除的 Dart 设备级用例尚待新 CI 验证。

## Task 5：记录验收范围

**Files:** `docs/superpowers/plans/2026-12-19-freelink-technical-validation-and-engineering-plan.md`, `docs/adr/0006-data-and-privacy.md`。

- [x] **Step 1: 更新 Task 6 凭据进度**

Android 实现、Linux/Windows 既有结果和 Android job 证据限制已同步到总体计划与 ADR；run `50590076679` 已验证 Android 模拟器 write/force-stop/read，默认 CRUD 设备用例仍待执行。

- [ ] **Step 2: 完成差异自审**

代码审阅确认 Android 通道不返回明文异常细节；Keystore key API 不提供导出，decrypt 不创建缺失 key；Dart 记录写密文 envelope，通道故障/认证失败没有明文回退；fake-channel 测试覆盖明文不落盘及错误脱敏。跨平台完整差异自审仍待完成；设备级 Keystore/进程终止后读取已由 run `50590076679` 验证，完整 CRUD 设备用例仍待新 CI 验证。

- [ ] **Step 3: 提交与 CI 验收**

每个通过验证的纵切独立提交。推送后通过 `gh run view` 确认 Windows/Linux Rust、Windows/Linux Flutter、Android APK jobs 结论；设备级证据单独记录，不以云 CI 编译结果替代。

---

## 自审

- 设计范围的 Linux Secret Service、Android Keystore AES-GCM、统一错误语义、真实系统测试、备份/密钥丢失边界和计划记录均映射到任务。
- Android 方案按 Flutter 实际调用层设计：Dart 发起 MethodChannel；Rust 不直接调用 Flutter channel/JNI。Keystore AES-GCM 密钥只留在系统密钥库，Dart 私有目录仅保存密文。
- Linux 只开 Secret Service backend；CI daemon 的实现和 available package 在 runner 上需实测，若 daemon 缺失就报告验证未完成，禁止启用文件后端绕过。
- 本计划没有声称系统级测试已运行；设备/daemon不可用时明确区分构建通过和凭据行为未验证。
