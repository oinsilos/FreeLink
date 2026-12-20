# FreeLink 技术验证与工程实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 基于上游源码与当前 Windows 开发环境，先用可复现原型验证 FreeLink 的核心融合、桥接和安全边界，再按通过的技术决策实施统一客户端与可选 Hub。

**Architecture:** FreeLink 主体采用 Flutter UI + Rust core；RustDesk 仅通过被选定并隔离的 crate/接口吸收，不直接照搬整个 Flutter 桌面客户端。Freefall 按上游可用组件与本地协议验证集成；仅交付 Windows、Linux、Android。Windows/Linux 桌面端均作为控制端与被控端；Android 也支持双向角色，被控能力必须通过 Android 系统授权。先在 Windows x64 建立桌面闭环，再推进 Android、Linux 和可选 Hub。

**Tech Stack:** Rust 1.99.1；Flutter 3.50.2 / Dart 3.14.2 已位于 `D:\AAA_soft\1_environmental\flutter`；现有 Android SDK/NDK/JDK、VS 2026/MSVC、Windows SDK 与 Ubuntu-24.04/WSL。目标构建为 Windows、Linux、Android。Windows/Android 本机 Flutter doctor 检查通过，Android Rust target `aarch64-linux-android` 已安装且 Android artifacts 已 precache。WSL Ubuntu Linux 原生依赖尚未安装：apt 下载约 195–963 MB 的包时长期无响应，且 WSL NAT 无法连接本机 HTTP 代理 `127.0.0.1:19828`。Linux 系统依赖与 Linux Rust target 由后续 GitHub Actions Ubuntu runner 安装/验证；当前本地 Flutter/Rust 骨架与 Windows debug 构建已通过；用户明确授权后已创建私有 GitHub 仓库 `oinsilos/FreeLink` 并推送初始 commit `4dd404a`。首次 GitHub Actions CI `50474609824` 正在运行，尚不能判定通过。

---

## 0. 已完成的技术核查（计划基线）

- 初始核查时，工作目录 `D:\Desktop\新建文件夹\FreeLink` 仅有总体设计文档和 `ui-sketch/` 静态文件，CodeSight 当时显示 0 routes/0 models/0 imports。该记录仅为历史基线：当前已初始化 Git、生成 Flutter Windows/Linux/Android 与 Rust workspace 骨架，本地检查和 Windows debug 构建通过；已按用户明确授权推送私有仓库 `oinsilos/FreeLink`（初始 commit `4dd404a`）。完整 FRB 集成后的新 CI 运行号见下方进展记录，旧的“首次 CI 正运行”不再是当前状态。
- 已用 `git ls-remote` 与浅克隆确认 GitHub HTTPS 可从当前环境访问；实测 HEAD（此处固定为计划核查时的基线，执行时重新拉取并记录实际 SHA）：
  - FreeLink 首期交付平台为 Windows、Linux、Android；Android 同时作为控制端与被控端，后者须遵循 Android 系统授权；Windows/Linux 桌面端双向控制。上游其他平台信息不扩大 FreeLink 产品范围。
  - RustDesk `rustdesk/rustdesk` master：`e52d5a3c74c51fd0bd2862835576f529fb366940`；仓库含 Cargo workspace、Flutter 客户端依赖 `flutter_rust_bridge 1.80.1`，并依赖 `libs/hbb_common` 子模块和多个 fork/submodule。
  - Freefall `walidboulanouar/freefall` main：`67d375713405aab12cea4bc5eadab121d822af71`；MIT，包含 Python brain、客户端共享 Rust workspace，以及 Windows/Linux 原生 runner。Windows runner 文档说明默认 dry-run、完整屏幕捕获/Private target 两种能力不同、Esc×2 停止；Drive 当前被拒绝，且真实桌面端到端尚未验证。README 将 macOS 14+ Apple Silicon 列为正式平台，Windows/Linux 标为 preview。
  - Opensky `saadkamal/opensky` main：`4c1b65e199a25457c8016cfb10d27100ceb5aba6`；MIT，Electron/JavaScript，仅作快捷命令和交互参考。
  - Sharkode 已核实为 https://github.com/challmy/Sharkode，main：`ed9a4f624f1165409e0ef5bc7ab6dfbff173deaa`；描述为手机接手电脑 Codex/Cursor 进度、语音与远控。`LICENSE.md` 为《个人非商业使用许可协议》v1.0（2026-12-17），不是 MIT：允许个人阅读、编译、测试、修改，不可转授权；企业/团队业务用途及对外再分发需书面授权。FreeLink 仅参考通用交互、独立实现，不复制源码/素材，不作为依赖。此前 `otivvito/sharkode`（`6033b10a5eec692443c484cca2d3836282163fa7`）仅为误查历史，不是用户所指项目或 FreeLink 依赖。
  - RustDesk server `rustdesk/rustdesk-server` master：`691a45e851f68fd7144d5936990a7f7eab9278b4`；AGPL-3.0。先复用既有兼容 rendezvous/relay 部署，不在第一阶段自研 Hub。
- 本机已检测：Git 2.54、Rust/Cargo 1.99、Node 24/npm 11、Java 17/25；PATH 未发现 Flutter、CMake、MSVC `cl`、MSBuild。环境只暴露 `ICUBE_PROXY_HOST=127.0.0.1` 与 `PREVIEW_PROXY_ENABLED=false`，实际代理端口/是否用于 Git 由用户本机代理软件配置；但 HTTPS GitHub 浅克隆已成功。
- RustDesk `libs/scrap` 首次 `cargo check` 因浅克隆未初始化的 `libs/hbb_common` 子模块失败；初始化子模块后 Cargo 开始解析大量 Git fork/submodule 和 crates 索引，长时间未能在当前运行窗口完成。该次命令已被终止，不能视为构建失败或通过；之后须用完整克隆、缓存依赖和支持的 Windows C++ 工具链重新做可复现构建。
- Freefall Windows 客户端 `cargo check --locked` 已在当前 Rust 1.99.1 环境完成：`freefall-protocol`、`freefall-client-core`、`freefall-windows` 全部通过，耗时约 11m27s。该结果只验证 Windows Rust runner 可编译，不等同真实桌面 capture/Drive 可用，也不代表 Linux/Android 集成已验证；Freefall 其他上游平台信息不改变 FreeLink 目标范围。

| 项目 | 当前候选 | 已观测能力 / 风险 | 下一步 |
|---|---|---|---|
| RustDesk | `rustdesk/rustdesk`，`e52d5a3c74c51fd0bd2862835576f529fb366940` | VS shell + bindgen 可用后进入 `scrap`、`magnum-opus` build scripts；当前缺 vcpkg codec headers (`opus/opus_multistream.h`) | 用独立 vcpkg baseline 安装依赖后重跑 `cargo check --locked --no-default-features`，随后确认 workspace 是否有更多阻塞 |
| Freefall | `walidboulanouar/freefall`，`67d375713405aab12cea4bc5eadab121d822af71` | Windows runner build passed；core/protocol、fake session/e2e、schema tests 全通过；3 个 UI smoke tests 缺交互桌面；Drive 尚拒绝，capture/real desktop 未验；Freefall 其他上游平台信息不改变 FreeLink 目标范围 | 基于目标端（Windows/Linux/Android）协议的 dry-run adapter 与独立桌面 capture/consent 实验 |
| Sharkode | `challmy/Sharkode` main，`ed9a4f624f1165409e0ef5bc7ab6dfbff173deaa` | 手机接手电脑 Codex/Cursor 进度/语音/远控；`LICENSE.md` 为个人非商业许可 v1.0（2026-12-17），非 MIT | 仅参考通用交互、独立实现，不复制源码/素材、不纳入依赖；发布前复核边界 |
| Opensky | `saadkamal/opensky`，`4c1b65e199a25457c8016cfb10d27100ceb5aba6` | MIT，Electron 快捷命令/Agent 交互；仅参考交互原则 | 不纳入依赖；用户已认可快捷命令、动作预览、停止入口 |

## 1. 工程结构与职责

当前已建立 Windows/Linux/Android Flutter + Rust 最小骨架，本地检查与 Windows debug 构建通过。用户已明确授权创建私有 GitHub 仓库 `oinsilos/FreeLink` 并推送初始 commit `4dd404a`；首次 CI `50474609824` 正在运行。此前“未获云端创建/推送授权”的限制已被本次授权取代，不再作为阻塞；Linux 与 Android APK 构建仍待 CI 结果。


- `lib/`、`test/` 与根目录 `pubspec.yaml`：统一 Flutter 客户端，Windows/Linux/Android runner 分别位于根目录同名目录；当前最小骨架沿用 Flutter 模板，尚未实现产品 UI。
- `crates/freelink_core/`：设备/会话/任务模型、事件流、策略、持久化接口及统一公开 API。
- `crates/fl_transport/`：RustDesk 传输适配边界；先写 ADR 锁定复用边界，不在未验证前复制大量上游目录。
- `crates/fl_agent_bridge/`：Freefall 进程/会话生命周期、loopback IPC、状态/确认/停止映射；密钥只从系统凭据库注入。
- `crates/freelink_hub/`：仅在直连/NAT 原型证明需要自有服务器能力后创建；首选基于现有 RustDesk server 兼容方案验证。
- `scripts/`：工具链检查与可复现的 build/verification 脚本。
- `integration_tests/`：两客户端连接、文件完整性、Agent dry-run、确认/取消/停止、断线重连等端到端验收。
- `docs/adr/`：桥接版本、RustDesk 复用边界、Freefall 进程协议、Hub 选择、授权与隐私数据路径决策。

## 2. 技术验证与工程任务

### Task 0：当前轮已完成的只读核验

**Files:**
- Read: `docs/superpowers/specs/2026-12-18-freelink-detailed-design.md`
- Read: 上游临时浅克隆（`C:/Users/25791/AppData/Local/Temp/freelink-*`）

- [x] 记录初始核查时目录没有 `.git`、Flutter 工程与 Rust workspace，CodeSight 扫描为 0 routes/models/imports；当前已完成骨架初始化，该记录仅为历史状态。
- [x] 确认 RustDesk / Freefall / Sharkode / Opensky GitHub HTTPS 可访问并记录计划中的核查 SHA。
- [x] Freefall Windows Rust runner `cargo check --locked` 通过；该结果不等于真实桌面 capture/Drive 或 Flutter 集成通过。
- [x] 检查 Flutter/CMake/MSVC 当前不在 PATH；RustDesk crate build 仍未完成。
- [x] 纠正 Sharkode 误查：用户所指为 `challmy/Sharkode`，来源与个人非商业许可已核实；FreeLink 仅参考通用交互并独立实现。Freefall 集成形态仍为候选/待原型验证。
- [x] 已完成总体设计与工程计划的一致性修订，并刷新 CodeSight。

### Task 1：确认参考项目身份、总体设计事实与发布边界

**Files:**
- Modify: `docs/superpowers/specs/2026-12-18-freelink-detailed-design.md`
- Create: `docs/adr/0001-upstream-baselines.md`

- [x] **Step 1: 确认 Sharkode 指向**

已核实为 `challmy/Sharkode` main，SHA `ed9a4f624f1165409e0ef5bc7ab6dfbff173deaa`；手机接手电脑 Codex/Cursor 进度、语音与远控仅作为通用交互参考。`LICENSE.md` 为个人非商业许可 v1.0（2026-12-17），非 MIT；FreeLink 独立实现，不复制源码/素材或作为依赖。同步保留 Freefall 按平台组件与协议集成待验证的结论。
- [ ] **Step 2: 获取完整上游元数据与固定 SHA**

重新执行 `git ls-remote`，克隆 RustDesk（含子模块）、Freefall、Opensky 及已确认的 Sharkode；记录日期、branch/tag、commit SHA、LICENSE 文件路径、关键子模块 SHA。
- [ ] **Step 3: 生成依赖/许可证清单**

检查 Cargo manifests、Flutter pubspec、Python/Node 锁文件和许可证；对每个被静态链接/分发的依赖标出许可证。RustDesk 主仓库 AGPL-3.0 不自动等于所有 fork、assets 和附属项目许可证一致。形成“源码复制、crate 依赖、进程 IPC、仅交互借鉴”四种方式的许可差异清单，并交法务/用户确认发布边界，不把法律结论当技术测试结果。
- [ ] **Step 4: 更新总体设计假设**

把已经被源码推翻的事实修正：Freefall 有 Windows/Linux Rust runner 预览但 Drive 尚未可用；Freefall 的正式支持平台和真实运行能力需以所锁 SHA 为准；Sharkode 来源与个人非商业许可已核实，仅参考通用交互并独立实现、不复制源码/素材，不列入依赖。标注“已核实/待验证”。
- [ ] **Step 5: 验收**

仓库基线表每行均含 SHA、分支、许可证文件路径与计划复核方式；不存在把浅克隆或 README 宣称写成成功编译的结论。

### Task 2：建立 Windows 构建环境与可重复基线

**Files:**
- Create: `docs/adr/0002-windows-build-baseline.md`
- Create: `scripts/check-toolchain.ps1`

- [ ] **Step 1: 安装并固定 Flutter stable 与 Dart**

安装 Flutter 官方 stable SDK，`flutter doctor -v` 完整保存结果；确认 Android toolchain、Android Studio SDK/NDK、Windows Desktop 支持状态。Flutter Windows 构建需 Visual Studio 2022 的 Desktop development with C++ 工作负载及 Windows SDK；安装 CMake/Ninja（按 Flutter/RustDesk 实际要求）。不要仅凭 PATH 缺工具就开始改用不兼容编译器。
- [ ] **Step 2: 准备 Android 验证工具**

安装 Android SDK Platform/Build Tools/Command-line Tools、NDK 与 JDK（按 Flutter/RustDesk 版本矩阵固定）；记录 emulator/实体设备可用情况。当前 Java 17 可用，但不假设它与所选 Android Gradle Plugin 匹配，按构建错误确定版本。
- [ ] **Step 3: 写环境检查脚本**

创建 `scripts/` 目录（若尚不存在）及 `scripts/check-toolchain.ps1`；脚本只检查工具路径/版本和 SDK 环境变量，输出可安全复现的结果，不输出代理凭据。检查项为 `git --version`、`rustc -Vv`、`cargo -V`、`flutter --version`、`dart --version`、`cmake --version`、`ninja --version`、`where.exe cl`、`java -version`、Android SDK/NDK 路径；缺失项以非零退出并说明缺失的可执行文件。
- [ ] **Step 4: 验证代理与 GitHub clone**

用用户代理设置执行 `git ls-remote` 和 `git clone --filter=blob:none --depth 1`；确认初始化子模块路径；不要把代理 URL/认证令牌写入脚本或日志。为 RustDesk 完整依赖解析准备稳定网络与 Cargo 缓存。
- [ ] **Step 5: 保存基线并验收**

记录工具版本、命令、成功/失败输出摘要和限制；Flutter Doctor 对 Windows 桌面构建要求无阻塞项，Android 构建要求单独标记是否已具备；RustDesk full-checkout 至少完成 workspace metadata 与目标 crate 的依赖解析。

### Task 3：确定 RustDesk 传输内嵌边界原型

**Files:**
- Create: `docs/adr/0003-rustdesk-reuse-boundary.md`
- Create: `crates/fl_transport/Cargo.toml`
- Create: `crates/fl_transport/src/lib.rs`
- Create: `crates/fl_transport/tests/adapter_contract.rs`

- [ ] **Step 1: 对 RustDesk workspace 做静态依赖图**

列出 screen capture、codec、input、clipboard、file transfer、rendezvous/relay 的 crate/模块、平台 cfg、上游 git forks、build scripts、FFI 与应用全局状态；明确哪些模块只在 `libs/`、哪些依赖 RustDesk app 的全局配置/UI。
- [x] **Step 2: 写适配接口契约测试**

已实现 `crates/fl_transport/tests/adapter_contract.rs` 的 9 项真实 TCP 分帧契约测试，覆盖消息边界、关闭、超时、取消和上游互操作；已实现 `crates/fl_agent_bridge/tests/protocol_contract.rs` 的 6 项 dry-run 状态/协议契约测试，覆盖默认策略、握手、计划、确认拒绝、stop 和 cancel。
- [x] **Step 3: 试接一个最小真实 RustDesk crate**

已按用户批准的 TCP 分帧首切片，将真实 `hbb_common` 固定到 `4aa4ed26519b15ede45ca3fa5b955c687b4cd3ae`（RustDesk 基线 `e52d5a3c74c51fd0bd2862835576f529fb366940` 的子模块）。`fl_transport::Connection` 包装上游 `FramedStream`，提供明确端点连接、发送、带超时接收及消费式关闭；runtime 由调用方管理，不调用上游自动选路或全局代理配置。先运行缺少 `Connection` 的契约测试，确认失败后实现；Windows 本地九项真实 loopback 测试通过：双向多消息（含空帧与 64 KiB）、对端关闭、接收超时后恢复、取消空闲接收后恢复、半帧在超时后恢复、半帧在取消后恢复、截断帧报错、连接被拒绝报错、与上游原始 `FramedStream` 互操作。`cargo fmt --all`、workspace Clippy `-D warnings`、workspace tests 均通过。该 crate 尚未连接 Flutter core；不代表 LAN 双机、身份认证/加密会话、hbbs/hbbr、画面、输入或文件能力完成。Step 2 全能力契约与 Step 5 验收门仍未完成。

按依赖图选择风险最低且与传输链路相关的 crate，接入工作区并执行 Windows `cargo test`/`cargo check`。不要一次性搬完整 RustDesk Flutter 客户端、配置/账号、服务器代码。
- [ ] **Step 4: 评估直接依赖 vs 源码适配 fork**

以实际编译证据记录 Cargo fork 数量、上游补丁、编译原生依赖、跨平台 cfg、许可证、API 改动成本；确定是否以 git pinned dependency、git subtree 或内部 fork 维护。不可用简化假库替代后宣称 RustDesk 集成通过。
- [ ] **Step 5: 验收门**

两个 peer 在局域网环境完成一条真实加密连接、画面接收、输入事件、文件校验传输（先 Windows↔Windows）；无法达标则停止向上叠加 UI 和 Hub，先重定传输集成策略。记录 CPU/内存/帧率/端到端延迟的测量方法和真实数值，不编造基准。

### Task 4：验证 Freefall IPC、生命周期与安全门

**Files:**
- Create: `docs/adr/0004-freefall-bridge.md`
- Create: `crates/fl_agent_bridge/Cargo.toml`
- Create: `crates/fl_agent_bridge/src/lib.rs`
- Create: `crates/fl_agent_bridge/tests/protocol_contract.rs`

- [x] **已核实的上游协议事实**

Freefall `protocol/freefall-protocol.v1.json` 是 draft 2020-12 JSON Schema；文本消息为 `{type,id,session,ts,data}` envelope，每个 session 一个 loopback WebSocket，当前路径 `ws://127.0.0.1:8765/v1/session`；二进制 media frame 使用 13-byte `x-media` header。schema 对 payload 使用 `additionalProperties:false`，客户端由协议测试拒绝未知字段；protocol README 要求先改 schema/examples，再同步 brain、Swift 与 Rust 类型并运行 `make test-protocol`。客户端默认 dry-run；无 UI client 拒绝 `confirm.request`；Windows/Linux 不发送 `draw` capability。

当前 Windows runner `freefall-windows` 默认 dry-run，支持 `--private APP` 绑定单实例并失效关闭、Windows 黄色 capture border、UIA password field 不读取/不列举、Esc×2 立即停任务及释放按住的输入；full-screen capture 默认主显示器。`--mode drive` 因 headless runner 缺 consent UI 目前拒绝执行。完整 brain/UI/真实 Windows 端到端还未由本次技术验证通过。

执行命令（在 Freefall 上游 `clients/` workspace）：

```powershell
cargo check --locked -p freefall-windows
cargo test --locked -p freefall-protocol -p freefall-client-core
cargo test --no-run --locked -p freefall-windows
```

本次结果：上面三条通过；共享 core/protocol tests 统计 98 个测试通过，Windows crate 测试二进制成功编译。执行 `cargo test --locked -p freefall-windows` 时 3 个 UI smoke tests 因本会话没有可交互桌面而失败，不能作为真实桌面成功证据。

- [x] **Step 1: 决定集成边界并写 ADR**

已写入 `docs/adr/0004-freefall-bridge.md`。FreeLink 首切片采用自己的窄 DTO 和状态机，不直接暴露 Freefall client core；默认 dry-run、confirm 固定 Deny，暂不启动 Python brain、不接真实 WebSocket、屏幕、UIA、输入、Drive、远程 brain 或 API key。已确认上游的 `Envelope`、`BrainEvent`、`MemTransport`、fake backend 与 Esc×2 测试作为后续真实 IPC 的参考，但本切片不把参考代码当作集成通过。
- [x] **Step 2: 实现并测试受管进程状态机（dry-run 协议切片）**

本轮增加任务/UI 事件映射：严格解析 `task.updated` 的四种状态并映射 FreeLink `TaskState`；confirm request 通过 transport 回发 `approved=false`；未知 task state 拒绝。bridge 测试共 23 项通过，workspace fmt/Clippy/tests 通过。官方 Freefall brain、进程托管和桌面能力仍未完成。
- [ ] **Step 3: 实现仅 dry-run 的协议原型**

用 Freefall 官方 fake backend 或 fake brain 验证任务创建、事件回传、动作预览、confirm、拒绝/超时、cancel/stop 与 UI 模型映射；默认保持 dry-run，不调用真实屏幕或输入。
- [ ] **Step 4: 单独验证 Windows capture/Drive 能力**

在锁定 SHA 的 Freefall 上游 Windows runner 做 dry-run 与真实 capture 试验；确认用户同意界面、Private target、黄色共享边界、UIA password field 排除与 Esc×2 停止。上游 README 虽列 Drive 模式，但对应 Windows runner 说明当前仍拒绝 drive；因此本任务先验证只读/演练安全路径，若将来提供显式 consent UI 或 FreeLink 自己实现逐步审阅与用户同意后再测试真实输入。使用无敏感数据测试应用，不在个人日常桌面做无人值守执行。
- [ ] **Step 5: 验收门**

dry-run 事件契约测试通过；断开/停止后不再有后续操作；高风险确认默认拒绝；日志不包含 API key、屏幕文本或音频；Windows/Linux runner 的真实桌面限制逐项签收。

### Task 5：决策 Flutter ↔ Rust 桥接版本与最小双端调用

**Files:**
- Create: `pubspec.yaml`（已由根目录 Flutter 骨架生成）
- Create: `crates/freelink_core/Cargo.toml`
- Create: `crates/freelink_core/src/lib.rs`
- Create: `integration_test/core_bridge_test.dart`
- Create: `docs/adr/0005-flutter-rust-bridge.md`

- [ ] **Step 1: 比较候选 FRB 版本**

对照 RustDesk 当前 pinned `flutter_rust_bridge 1.80.1` 与当前 FRB 支持的 Flutter/Dart/Rust 工具版本；用独立 hello-bridge 分支分别生成并构建 Windows x64 + Android arm64，确认生成代码、绑定生成器、Gradle/CMake/NDK、Rust edition 兼容。选定一个并锁 Cargo.lock/pubspec.lock；不要混用 RustDesk v1 API 与 FRB 新版生成器。**进度：** FRB 2.13.0 已锁定并重新生成绑定；Rust core 已新增 `createSessionSnapshot` / `cancelTaskPreview` 窄 API。Flutter widget test 通过 `RustLib.initMock` 验证生成 API 形状，真实 `core_bridge_test.dart` 在先构建 release native library 后通过 `RustLib.init()` 验证版本往返；`flutter analyze` 和 `flutter test` 均通过。
- [x] **Step 2: 写 Rust 核心测试**

已新增 `crates/freelink_core/tests/session_model.rs`，覆盖创建会话、订阅事件、任务取消幂等性、取消事件和稳定 JSON snapshot；3 项测试通过。
- [x] **Step 3: 接入 Flutter 示例页**

- [x] **Step 3: 接入 Flutter 示例页**

已将真实 `main()` 初始化 `RustLib.init()` 并接入 `CorePage`：展示 Rust 版本、session peer、ready 状态和 dry-run 取消按钮；widget test 通过 mock API 验证可见行为。
- [x] **Step 4: 验收**

本地验证：`flutter analyze`、`flutter test` 通过；真实 `core_bridge_test.dart` 在构建 release native library 后通过 `RustLib.init()` 验证版本往返；核心页面 widget test 验证版本、peer、ready 状态和取消动作；Rust workspace fmt/Clippy/tests 通过。CI 仍需验证 Windows/Linux/Android 三目标上的生成绑定与构建。

### Task 6：设计与验证数据、凭据和隐私策略

**Files:**
- Create: `crates/freelink_core/src/model.rs`
- Create: `crates/freelink_core/src/store.rs`
- Create: `crates/freelink_core/tests/store_migration.rs`
- Create: `docs/adr/0006-data-and-privacy.md`

- [x] **Step 1: 将设计文档实体转为版本化 schema**

已实现 schema v1 内存模型：Device、SessionRecord、TaskRecord、AuditEvent、LocalDataPolicy；snapshot 带 `schema_version`，未知未来版本拒绝。
- [ ] **Step 2: 凭据库实验**

已实现并验证核心 `CredentialStore` 抽象及 `MemoryCredentialStore` 测试适配器：凭据以 opaque bytes 按 key 存取，缺失和重复删除有显式语义，且不会进入 `Store` snapshot。该内存适配器仅用于测试/协议原型，不代表生产秘密存储。Windows 已通过固定 `keyring 3.6.3` 的原生 Credential Manager 实现 `WindowsCredentialStore`，本机真实系统测试覆盖二进制、覆盖、跨实例读取、独立子进程读取/覆盖/删除、缺失、删除、输入限制和清理；workspace 46 项测试及 fmt/Clippy 通过。Linux Secret Service 已以 `80da9c7` 实现（仅 keyring `sync-secret-service` + `crypto-rust`，无后备）；CI run `50519025580` Ubuntu Rust job `155879968374` 已通过隔离 D-Bus/Gnome Keyring 真实 CRUD、无服务失败行为及 fmt/Clippy/workspace tests。Android Keystore-backed AES-GCM 代码已实现，CI run `50545989150` attempt 2 的 APK 构建与 Keystore JVM cipher tests 成功；emulator 日志显示 runner 的 `disable-linux-hw-accel: auto` 因 `/dev/kvm` 无权限而追加 `-accel off`，TCG 环境变量已传入但不能解决 runner 指定的 off 参数。日志随后报告 `ProbeKVM: This user doesn't have permissions to use KVM (/dev/kvm)`、`Unable to connect to adb daemon on port: 5037`，instrumentation 和 write/force-stop/read 未执行。旧 run 于 2026-12-19 22:34 UTC 取消。第三次运行 `50576338973` 中四个非 APK jobs（Rust Windows/Linux、Flutter Windows/Linux）均通过；APK 的 analyze 和 Flutter tests 通过，`flutter build apk` 从 03:37:58 UTC 运行至 run 于 03:43:41 UTC 取消时仍未完成，Keystore JVM 和 emulator tests 未开始。第四次运行 `50577206326` 在 Android build step 尚无 started_at 时被取消，其状态不能证明 build 卡住。第四次完整运行 `50578061621` 中 APK 构建与 Keystore JVM tests 通过，但 emulator 因 `/dev/kvm` 无权限未注册设备；该次没有设置 TCG。第七次运行 `50583124856` 中 APK 构建与 Keystore JVM tests 通过，`/dev/kvm` 权限步骤成功；x86_64 emulator 启动，instrumentation 2 项通过，Flutter `write` phase 通过且 force-stop 命令执行。第八次运行 `50584144955` 中 `--no-dds` write phase 通过，但 read phase 仍在 Flutter test tooling 的 VM service golden comparator `streamListen` 调用失败（invalid `streamId`），不是 Keystore 认证/解密失败证据。Run `50585862645` 改用 `flutter drive` host driver 后 instrumentation 2 项和 write phase 通过，force-stop 执行，read phase 报 `CredentialException(notFound)`。Flutter 3.50.2 SDK 的 `FlutterDriverService.stop()` 默认停止并卸载应用，会清除私有数据；write 调用缺少保留应用参数，因此不构成单纯进程重启丢失数据的证据。现仅给 write 调用补充 `--keep-app-running`，随后仍 adb force-stop；修正提交 `51524a3` 的 CI run `50590076679` 全部 5 个 jobs 成功；Android job `156101889928` 在 API 35 x86_64 模拟器通过 instrumentation 2 项与 write/force-stop/新进程 read（含 envelope 检查和删除）。这不涵盖设备重启、密钥丢失、备份恢复或所有设备；已补充默认 CRUD phase 的 CI 调用，覆盖/重复删除设备用例仍待新 CI 验证。Windows 的重启、多用户和实际应用调用仍待验证，因此本步骤保持未完成。
- [ ] **Step 3: 数据路径一致性测试**

已建立 `DataPathObservation` 本地事实模型和契约测试：覆盖 local transcription、cloud provider、screen capture、live streaming 四类路径，记录实际观测的目的端、字段及 `planned/sent/failed` 状态；以开始/停止时间约束生命周期，停止后拒绝迟到观测。模型只记录字段名，不保存 token、音频、截图或屏幕文本。当前是核心观测契约，尚未接入真实 Provider、采集器、直播网络或 UI 文案，因此不宣称真实数据路径一致性已验收。
- [ ] **Step 4: 验收**

已实现并验证 SQLite snapshot 原型、Store 启动恢复、schema v0→v1 前滚迁移、受限工件清理、敏感字段拒绝和快照引用完整性：固定 schema version、重开读取、事务内拒绝覆盖已有未来版本、SQL/JSON 版本一致性和损坏字段错误返回；Store 在校验后原子恢复实体，拒绝悬空设备/会话/任务引用；SQLite 保存/读取递归拒绝 token、屏幕文本及原始媒体字段；`cleanup_task_with_artifacts` 清理数据库任务数据与 `cache/media/temp/<task_id>`，拒绝路径穿越、符号链接区域和非目录目标。SQLite 15 项、工件清理 4 项、Store 恢复/迁移 18 项回归测试和 Windows Rust workspace 83 项测试通过（另有 1 项 ignored 子进程 helper）。事务失败路径尝试回滚，已覆盖读取 prepare 失败后恢复写入，以及真实读锁阻塞提交后的旧数据保留、释放锁后重试和重开；磁盘故障、并发压力和磁盘取证意义上的安全擦除尚未验证。仍需全产品验收。

### Task 7：端到端 LAN 与中继/服务器决策

**Files:**
- Create: `integration_tests/pair_connection.rs`
- Create: `integration_tests/file_transfer.rs`
- Create: `docs/adr/0007-connectivity-and-hub.md`

- [ ] **Step 1: LAN 零服务器测试**

在同一 LAN 的两台 Windows 设备或两台 VM 验证 mDNS/二维码候选、身份指纹确认、直连、掉线重连与文件哈希。记录防火墙规则与需要的端口，不在设备上预置公共服务。
- [ ] **Step 2: RustDesk 兼容 rendezvous/relay 互操作**

用自托管 RustDesk server 进行候选交换和 relay 兜底；分别验证 direct 成功不走 relay、NAT 阻断时 relay 成功、服务器不可达时局域网仍可用；检查服务端看到的 metadata，核实设计的 E2E 加密边界。
- [ ] **Step 3: IPv6 与 NAT 类别实验**

在可控双网/手机热点/VPS 环境验证 IPv6、常规 NAT、对称 NAT/CGNAT；记录成功率和失败原因，不以一组网络推断普遍可穿透。验证最终需要自研 Hub 的唯一缺失能力，再决定是否写 `freelink_hub`。
- [ ] **Step 4: 文件和会话验收**

传输多种大小文件与文件夹；校验 SHA-256、断点恢复、拒绝目录穿越、磁盘空间边界、用户取消与 relay 切换完整性。中继路径 UI 告知用户并报告连接模式。

### Task 8：平台能力矩阵与交互工作流

**Files:**
- Create: `docs/platform-capability-matrix.md`
- Modify: `apps/freelink_flutter`（Task 5 建成后）
- Modify: `ui-sketch/index.html`、`ui-sketch/mobile.html`、`ui-sketch/desktop.html`（仅当原型证伪现有草图时）

- [ ] **Step 1: 建立明确平台矩阵**

逐项记录 Android 控制/被控（被控须系统授权）、Windows/Linux 控制/被控、屏幕采集、输入注入、文件、剪贴板、桌面托盘/Android 前台服务与通知、Freefall Agent、Hub；每格标为 planned / upstream-preview / prototype-tested / production-tested，并附设备、OS、commit、测试报告。iOS/macOS 不列为 FreeLink 目标平台或交付项。
- [ ] **Step 2: Android 被控原型**

通过 MediaProjection 用户授权、前台服务、Android AccessibilityService 实现捕获、点击/键盘基础事件；测试权限撤销、屏幕锁定、旋转、Android 14+ 媒体投影授权生命周期及主要 OEM 差异；禁止静默绕过系统授权。
- [ ] **Step 3: Linux 桌面能力原型**

验证 Linux X11 与 Wayland 下屏幕采集、portal 授权、输入注入、剪贴板和文件接口；记录桌面环境差异，受限时定义仅观看降级。
- [ ] **Step 4: 快捷命令与安全体验**

在桌面实现 Ctrl+Space 快捷命令栏，本机快指令仅匹配显式白名单；复杂任务先展示 Provider/屏幕读取/音频路径，再走 dry-run/动作预览/逐项确认。停止入口常驻并区分“停止后续执行”和“撤销已执行操作”。手机共享时同步真实状态，不虚报停止完成。
- [ ] **Step 5: 验收**

平台矩阵每项有可重复测试或明确未验证；Windows/Linux/Android 三个平台角色与权限清晰；用户可发现设备、预览 Agent 操作、拒绝确认、停止会话。

### Task 9：可选 Hub 方案和上线运维

**Files:**
- Create: `deploy/freelink-hub/compose.yaml`（仅决策为自研时）
- Create: `docs/adr/0009-hub-deployment.md`

- [ ] **Step 1: 先评估复用 RustDesk server**

用 `rustdesk/rustdesk-server` 的现有部署方案验证 discovery/relay，不先造第二套中继服务器。核查其许可证、端口、防火墙、TLS/WSS 反代和客户端配置能力。
- [ ] **Step 2: 判断自研 Hub 的必要条件**

只有当离线事件队列、设备身份、隐私策略或协议兼容能力无法由现有服务满足，并且任务 7 给出可复现实验时，才新增 Hub；保持“可选 Hub，不阻断 LAN 直连”。
- [ ] **Step 3: 若批准自研，定义威胁模型与部署契约**

写明 Hub 不接触明文画面/文件、最小元数据、配对与设备撤销、relay 限流和日志脱敏；TLS/WSS、备份/升级/健康检查/端口表/离线 TTL。单二进制/Docker 需同一集成测试验证。
- [ ] **Step 4: 验收**

无 Hub 情况完整跑通 LAN；Hub 失效不阻断直连；Relay 被限流、重启与过期事件行为有测试。

### Task 10：首个纵向切片集成与发布策略

**Files:**
- Create: `.github/workflows/ci.yml`
- Create: `docs/release/licensing-and-notices.md`
- Modify: 初始 Rust/Flutter workspace manifests

- [ ] **Step 1: 选择首个可交付垂直切片**



### 首个可构建工程切片（用户已授权启动）

- 本地 Git 已初始化，分支 `main`；项目级提交身份 `FreeLink Developer <developer@users.noreply.github.com>`。用户明确授权后已创建私有 GitHub 仓库 `oinsilos/FreeLink` 并推送初始 commit `4dd404a`。
- Flutter SDK 已存在且能运行：`D:\AAA_soft\1_environmental\flutter`，Flutter 3.50.2 / Dart 3.14.2。Windows/Android 主机工具已配置；Android SDK 8/8 licenses accepted；Android Rust target 与 Flutter Android precache 通过。
- 工程起步采用根目录 Flutter Windows/Linux/Android UI + `crates/freelink_core` Rust workspace。Rust core 已接入并锁定 `flutter_rust_bridge 2.13.0`，使用官方 native assets hook，生成的 Rust/Dart bindings 通过配置文件可再生；启用 `dart-opaque` 以满足 FRB 2.13 生成 I/O handler 的 feature 要求。Flutter CI job 显式设置 `CARGO_FEATURE_DART_OPAQUE=1`，使 hook 的 Cargo build 与本地一致。
- Flutter 集成测试已验证真实 Flutter→FRB→Rust 往返 `coreVersion()` 返回 `0.1.0`，全套 `flutter test`、`flutter analyze` 通过；Rust `fmt`、Clippy `-D warnings`、workspace tests 通过。Windows `flutter build windows --debug` 在 bridge feature 对齐后通过。使用 NDK 28.2.13676358 clang wrapper 对 `aarch64-linux-android` 执行 Rust release build 通过，产物经 `llvm-readelf` 确认 ELF64/AArch64。此为 Rust 动态库交叉构建证据，不等同 Android Flutter APK 安装、bridge 真机往返或设备被控能力验收。
- FRB 依赖 `dart-sys 4.1.5` 的 C 代码用 NDK clang wrapper 编译；未设置 `CC_aarch64_linux_android` 时编译器回退为裸 clang 并因缺 Android sysroot/`assert.h` 失败。CI Flutter job 显式设置 `CARGO_FEATURE_DART_OPAQUE=1`，并先将 Rust 动态库构建到 generated loader 所查找的 `crates/freelink_core/target/release/` 路径；Windows/Linux/APK 测试先验证该 native library 可加载。
- 提交 `dfaa933`（对齐 Flutter CI FRB feature）触发 CI `50478420841`，Rust Windows/Ubuntu 与 Flutter Windows/Linux/Android APK 全部通过（该提交尚未包含后续 FRB 源码集成）。完整 FRB 源码提交 `031b0a9` 的 CI `50479039968` 中 Windows Flutter、两项 Rust job 通过；Linux 与 APK 的 `flutter test` 因 test isolate 未找到 `libfreelink_core.so` 失败。随后通过 `f95c21a` 匹配 loader native library 目录，修正后 `50480606540` 的 Windows/Linux 测试及 Windows/Linux 构建通过，但 APK hook 暴露默认 ABI 缺少 `armv7-linux-androideabi`。`10bc14f` 将 ARMv7、x86、x86_64 Android Rust targets 加入 toolchain；CI `50482912928` 的 Rust Windows/Ubuntu 与 Flutter Windows/Linux 已通过，APK 失败且作业日志不可用。后续 `86e9d17` 的 CI `50483736037` 中同样四项检查通过；APK check annotation 明确报告 runner `No space left on device`，未产出 APK，也无法读取作业日志。现为 APK job 增加构建前清理无关预装 .NET/GHC/Boost/CodeQL 目录及磁盘用量输出；修复提交 `7e6297d` 的 CI `50484877026` 五项 job 全部成功，包含 Windows/Linux Flutter 测试与构建、Android debug APK 构建和两平台 Rust 检查。此结果仅证明基础工程可构建，不代表 Android 真机 bridge 或被控能力验收。
- Android `rustup target add` 安装其它 ABI targets 命令成功；Windows 本机 Rust 对未指定 NDK clang 的 armv7/i686/x86_64 交叉编译失败（缺目标标准库/target-specific clang 配置），不将其报告成构建通过。Gradle wrapper SSL PKIX 校验失败仅在 Windows 本地 APK 构建中有证据，不应归因到云端。最新云端 APK 失败证据为 runner 磁盘耗尽，与本地证书信任问题分开跟踪；未禁用 TLS 校验。
- `.gitignore` 排除 Rust `target/`、Flutter `build/`、`.dart_tool/` 等构建产物；提交内容未纳入 build/ 或历史 `$dest`、`$p` DLL 缓存目录。生成绑定后尝试刷新 CodeSight 多次返回 `6003: list tools failed`，需服务恢复后重试。
- 早先 `flutter test` 与并行 Flutter build 同时运行时，测试因 native assets manifest 被并发移动而失败；停止并行构建后串行重跑，bridge test 及全套 Flutter tests 均通过。后续 Flutter test/build 不并发运行共享 build 输出目录。


- [ ] **Step 2: 建立 CI**

Windows/Linux runner 执行 Rust fmt/clippy/test、Flutter analyze/test/integration smoke、协议 schema contract、依赖许可证扫描；Android CI 构建 APK 与 Rust bridge smoke。暂未配置的目标平台 runner 报告 skipped 而非 passed。
- [ ] **Step 3: 整理许可证与上游 NOTICE**

依据锁定依赖生成第三方清单，加入 AGPL-3.0 完整文本、对应源码/修改说明、构建版本对应源码提供方式；复核 Freefall MIT 和其他依赖告知。Sharkode（`challmy/Sharkode`）仅参考通用交互并独立实现，不复制源码/素材、不作为依赖；其 `LICENSE.md` 为《个人非商业使用许可协议》v1.0（2026-12-17），非 MIT，个人阅读/编译/测试/修改允许、不可转授权，企业/团队业务用途与对外再分发需书面授权。
- [ ] **Step 4: 端到端验收与发布门**

冷启动配对、断网、重复连接、设备撤销、屏幕授权撤销、Agent confirm timeout、Stop、文件哈希和中继切换集成测试通过；安装包不捆 API key，卸载/升级数据迁移按策略验证。

## 3. 推荐推进顺序与停止条件

5. 本地 Git/骨架初始化、私有 GitHub 仓库创建及初始推送已获用户明确授权并完成（`oinsilos/FreeLink`，`4dd404a`）；跟踪首次 CI `50474609824` 的运行结果，不提前标记通过。继续按实际依赖/链接边界复核 AGPL 发布方式。
6. Task 2 建工具链；并行梳理 Task 3/4 的上游协议和依赖，但不把产品代码搬进主目录。
7. Task 3 RustDesk Windows 单机/双机适配原型与 Task 4 Freefall dry-run 可并行；任一核心边界不可行时回到设计决策，不向后堆 UI。
8. Task 5 定 FRB 版本并搭空壳；Task 6 数据与凭据；Task 7 LAN / relay。
9. Task 8 覆盖 Windows/Linux/Android 平台矩阵和 UI 纵切；Task 9 仅当实验支持自研 Hub 才实施。
10. Task 10 建首个可交付纵切与发布合规。

停止条件：RustDesk 关键 crate 在目标平台不能构建、必须深度侵入整个 GUI/全局状态才能接入、Freefall IPC 缺失可安全审阅/停止能力，或许可证评估不支持预期分发方式时，暂停编码并更新 ADR/总体设计；不可用 mock 或外部 App 跳转伪装深度融合完成。

## 4. 本机验证记录

- GitHub 浅克隆成功：RustDesk、Freefall、Opensky、Sharkode；代理是否由专用本机端口提供尚未确认，不在本计划记录任何代理 URL/凭据。
- `cargo check libs/scrap` 初次失败原因为 `libs/hbb_common` 子模块未初始化；初始化后 Cargo 开始解析上游 git fork 和 externals 子模块，命令在长等待后手动终止，因此**编译状态未定**。
- Freefall Windows runner `cargo check --locked` 已通过。`cargo test --locked -p freefall-protocol -p freefall-client-core` 的本轮逐组结果为 core 61、brain e2e 10、fake session 25、core spec 4、protocol unit 3、protocol spec 5，共 108 项通过；`cargo test --no-run --locked -p freefall-windows` 成功编译 Windows fixture/UI smoke binary。执行 `cargo test --locked -p freefall-windows` 时 3 个 UI smoke tests 因缺少交互桌面会话 `No interactive desktop session available` 失败，故不声称真实桌面 E2E 通过。
- vcpkg 隔离验证：第一次安装失败是初选 PortableGit 缺少 `git-remote-https` helper；换用完整 Git 后，AOM googlesource HTTPS 直连探测超时，但缓存源码可用。使用 MSVC 14.51.36231 与 `x64-windows-static` 的第二次隔离安装成功：AOM 3.14.1、libvpx 1.15.2、libyuv 1857、libjpeg-turbo 3.2.1、Opus 1.5.2 全部安装。libyuv overlay 确认用 `clang-cl`，目标 `x86_64-pc-windows-msvc`，Debug/Release 完成；RustDesk checkout 未修改。该隔离 manifest baseline `97085b00efdb109e522b6a19ee6261358b3a7b31` 与 RustDesk pin `9e593bb18ea69cc5095e012465dcd675a822ed0d` 不同，因此是依赖可行性而非完整上游 manifest 再现。设置 `LIBCLANG_PATH=D:/Program Files/Tencent/LLVM/bin`、`VCPKG_INSTALLED_ROOT` 为隔离安装根、`VCPKG_ROOT` 为临时 vcpkg 工具根后，`cargo check --manifest-path .../libs/scrap/Cargo.toml --locked` 于 2026-12-19 exit 0，55.17s；日志含 `Compiling scrap v0.5.0` 与 `Finished dev profile`，证明 bindgen 和 Rust crate check 成功，但不证明最终链接。注意 vcpkg 对 Opus 发出 CRT 警告：`opus.lib` Debug/Release 分别为 `/MDd`、`/MD`，而 triplet 预期 `/MTd`、`/MT`；需在完整最终链接/应用构建中继续验证。- 编解码器隔离验证继续记录：第一次安装失败是所选 PortableGit 缺少 `git-remote-https` helper；换用 `D:/AAA_soft/1_environmental/PortableGit/mingw64/bin/git.exe` 后，直接 `git ls-remote https://aomedia.googlesource.com/aom HEAD` 在本机 443 连接超时，但 vcpkg 通过已缓存 `aom-03087864cf4bea6abb0d28f95cf7843511413d8f.tar.gz` 成功解包并进入编译。第二次隔离安装已检测到 MSVC 14.51.36231、配置 `x64-windows-static` 并运行 AOM Debug 与 Release 构建；最近证据 Debug 达 `[346/363]`、顶层日志仍停留在 `-- Building x64-windows-static-rel`，尚无 vcpkg 成功退出或安装完成证据。该隔离 manifest baseline `97085b00efdb109e522b6a19ee6261358b3a7b31` 与 RustDesk manifest pin `9e593bb18ea69cc5095e012465dcd675a822ed0d` 不同，结果仅用于技术可行性，不可视为上游完整依赖还原。`scrap/build.rs` 对 Windows 固定使用 `x64-windows-static`，通过 `VCPKG_INSTALLED_ROOT` 读取安装根；待隔离包安装完成后再以此路径运行 `cargo check`。续跑时 vcpkg 要求 CMake 4.4.5；VS 自带 CMake 为 4.3.1。已从 Kitware 官方镜像通过 `wget -c` 完整下载 54,412,232 字节 CMake 4.4.5；SHA-512 `df5c7a90ca5ed7605422ec60e3bd65c3400c0f26101bd582a1660fc90eda055a15ebf0fa44fc4d49748db75e80a62fe61fc171fba2d0bb27cd73ff89095dd1df` 与 vcpkg `scripts/vcpkg-tools.json` 完全一致，ZIP 完整性测试通过。已从 GitHub 官方发布重试并完整获取 `7z2606-x64.exe` 与独立 `7zr.exe`：SHA-512 分别匹配 vcpkg `scripts/vcpkg-tools.json`，`vcpkg fetch 7zip`、`vcpkg fetch cmake` 均已成功，解压工具缓存完成。vcpkg 隔离安装随后揭示：vcpkg checkout 的 shallow clone 缺少 RustDesk manifest pin 的 baseline commit `9e593bb18ea69cc5095e012465dcd675a822ed0d`，且 registry 还缺 amd-amf/ffnvcodec port trees；已从 GitHub 将 baseline 与两个 port tree 补入独立 bare repo `C:/Users/25791/AppData/Local/Temp/freelink-vcpkg-fetch`，配置隔离对象库 alternates，不改原 shallow checkout。vcpkg 工具供应更新：通过 PowerShell `WebClient.DownloadFile` 从 GitHub 官方 release 成功获取 PortableGit 2.56.1 压缩包（60,125,512 bytes），SHA-512 `7225f00b4b9a1c56791978c663f7fa8ee5a0ed4bcd7745f868404efa78e04d61af064c0c987a96881bd526447328c4c305f19812ac70b6f6e6b776b5fa5e5d98` 与 vcpkg 工具清单一致；已提取到临时 vcpkg 工具缓存并在 PowerShell 验证 `git version 2.56.1.windows.1`。以正确 Windows PowerShell 环境启动 manifest install 后，成功解析 manifest baseline 和 ports，检测到 MSVC 14.51.36231；现已进入包计划和 AOM 构建。该轮停止于 Strawberry Perl 工具提取：`.../tools/perl/5.42.2.1` 已存在，vcpkg 报 extraction target already exists。已在取得上述冲突证据后，原样保留现有 Perl 解压目录并将 `VCPKG_DOWNLOADS` 切换至空的隔离 cache `C:/Users/25791/AppData/Local/Temp/freelink-vcpkg-downloads-clean3`，以避免 vcpkg 冲突而不删除/覆盖已有临时工具。
- 已确认 VS 2026 Developer PowerShell、MSVC `cl.exe`、Windows SDK、CMake/Ninja、LLVM `libclang.dll` 与 VS vcpkg；Flutter 3.50.2 stable / Dart 3.14.2 位于 `D:\AAA_soft\1_environmental\flutter`，已加入用户 PATH 并写入 Flutter 配置；Android SDK/NDK/JDK 复用 `D:\AAA_soft\1_environmental\SDK`、`jdk-17.0.12`，8/8 SDK 许可已接受，ADB 识别 RMX3370 Android 13。`flutter doctor` 的 Windows/Android/VS/设备项通过；留存 Chrome web 检查和 `https://maven.google.com/` 超时告警，与当前目标平台构建无直接关系。VS 为 2026 Insiders 预览版，需在本机实际 Flutter build 继续验证稳定性。
- 当前工作目录已初始化本地 Git、建立 Flutter Windows/Linux/Android 骨架及 Rust workspace，本地检查与 Windows debug 构建通过；用户明确授权后已创建私有 GitHub 仓库 `oinsilos/FreeLink` 并推送初始 commit `4dd404a`。首次 CI `50474609824` 正在运行，不能写通过。早期“仅有文档和草图”“未获云端许可”的记录不再代表当前状态。

## 5. 自审清单

- 覆盖设计的设备/会话/任务、RustDesk 传输、Freefall Agent、配对与安全门、文件、连接/Hub、Flutter bridge、凭据/审计、平台能力及发布许可。
- 明确标出所有未验证项；没有把 HEAD、浅克隆、README 功能描述当作真实 build/test 结果。
Task 5 的 FRB 2.13.0 版本与 feature 配置已落地，Windows bridge round-trip / build、Android Rust ARM64 库交叉编译与本地分析通过；真实 CI 首次发现 Linux/APK 测试隔离进程未加载 Rust 动态库。之后补充 CI 先构建 native library，并验证锁定 codegen 可再生绑定无差异；该修复的 Windows/Linux/APK 云端结果仍待验收。完整产品实现继续以 RustDesk 独立构建边界、Freefall dry-run IPC、会话与数据/凭据模型为后续门槛，不把 FRB 空接口当作远控完成。

- 上游 commit 是核查时记录的观测基线，正式实施时须重新解析远端并固定新 SHA。
