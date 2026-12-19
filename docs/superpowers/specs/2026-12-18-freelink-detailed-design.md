# FreeLink 总体详细设计方案

| 项 | 内容 |
|---|---|
| 版本 | v2.2（技术验证基线 · Sharkode 来源已核实） |
| 日期 | 2026-12-19 |
| 定位 | 个人自用 / 开源项目 |
| 产品形态 | 单一软件：统一 Flutter UI + 统一 Rust 内核；内嵌 RustDesk 传输引擎、Freefall 语音引擎；任务看板为 FreeLink 原生能力，Opensky 仅作快捷命令/安全交互参考 |
| 范围 | 全功能目标，首期平台为 Windows / Linux / Android；Android 同时作为控制端与被控端，桌面端支持双向控制；连接默认 P2P 直连，服务器可选；**当前实现仅有 Flutter/Rust 工程骨架与可往返的 FRB 版本接口，远控/语音/任务看板均未实现**；界面已通过浏览器草图确认 |

---

## 1. 项目概述

### 1.1 产品目标

FreeLink 是一个**深度融合的单一远程协作软件**：一个安装包、一套界面、一个内核，吸收远控与语音 AI 的成熟能力，并把合适的开源交互范式原生实现进产品，而不是把它们拼在一起当"缝合怪"：

- **RustDesk 提供传输核心**：屏幕采集、输入注入、编解码、文件传输、剪贴板、打洞与中继协议以源码模块形式进入 FreeLink 内核。
- **Freefall 语音能力候选**：作为 FreeLink 语音任务引擎的上游候选，先验证协议、平台组件、打包与安全边界后再决定集成形态。
- **Sharkode 参考状态**：已核实用户所指为 https://github.com/challmy/Sharkode，main 基线 `ed9a4f624f1165409e0ef5bc7ab6dfbff173deaa`，描述为手机接手电脑 Codex/Cursor 进度、语音与远控。FreeLink 仅参考通用交互并独立实现，不复制其源码或素材，不引入其服务端或运行时。
- **Opensky 提供桌面语音交互参考**：借鉴轻量快捷命令、本机常用命令优先、模型执行路径可见、动作预览与明确停止语义；不引入 Opensky 运行时或代码，Freefall 仍是唯一语音 AI 操控引擎。

核心目标：

- **Windows/Linux/Android 双向互控**：Android ↔ 桌面、桌面 ↔ 桌面；Android 既可发起控制，也可在用户授权后作为被控端。
- **文件互传**：统一文件通道，直连优先，支持文件夹、断点续传、校验与传输记录。
- **语音操控**：以 Freefall 为唯一语音 AI 引擎候选（集成形态待验证）的语音/文本任务，经过草稿确认、本机明确快指令或读屏规划、动作预览/执行；支持任务状态回传、风险确认、数据路径提示与停止。
- **Agent 任务看板**：这是 FreeLink 原生能力，查看电脑上 AI 任务（Freefall、Codex/Cursor 等）的进度、步骤和待处理提醒。参考已核实的 `challmy/Sharkode` 手机接手电脑任务的通用交互，独立实现，不复制其源码或素材。
- **远程支持**：协助码、权限分级、限时会话、默认自动录制与受助方提示条。
- **连接自由**：局域网可零服务器直连；公网支持 IPv6、打洞与已有虚拟局域网直连；`FreeLink Hub` 是可选的单二进制兜底，不是必需依赖。

### 1.2 功能全景

| 模块 | 功能点 | 说明 |
|---|---|---|
| 设备管理 | 设备注册、在线状态、分组、备注、信任列表、撤销/拉黑 | 每台设备一个身份密钥 + 一个 `peer_id` + 最近可用地址 |
| 配对绑定 | 扫码配对、配对码配对、一次性邀请、协助码（临时） | 配对码一次性、限时；公钥/指纹固定；可零 Hub 完成 |
| 远控（控制端） | 画面、触控/键鼠、虚拟触控板与键盘、多显示器、画质调节、剪贴板同步、会话内文件面板 | 由内嵌传输引擎提供，不唤起外部客户端 |
| 远控（被控端） | Windows/Linux 桌面会话；Android 被控须经 MediaProjection、无障碍及前台服务授权 | 同一套传输引擎，按平台能力适配 |
| 双端互控 | 控制权请求、反向控制、仅观看、交还控制 | 同一时刻仅一方持有控制权，切换时反向建立传输会话 |
| 文件互传 | 统一文件通道（直连优先 / Hub 中继兜底）、文件夹、断点续传、收件箱、历史、校验 | 内嵌传输引擎的文件模式 |
| AI 语音操控 | 语音/文本任务 → 本机明确快指令或 Freefall 读屏规划（候选集成，待验证） → 动作预览/执行 → 步骤与确认回传 | 转写草稿可编辑；显示 Provider、屏幕读取与数据去向；执行中可停止后续动作和实时共享 |
| Agent 任务看板 | 查看 Windows/Linux 桌面上的 AI 任务（Freefall、Codex/Cursor）的进度、步骤、待处理提醒；Android 仅查看同步状态 | FreeLink 原生能力；数据走连接通道，看画面直接发起内嵌远控 |
| 远程支持 | 协助码生成、权限范围选择、协助会话、限时结束、默认自动录制 | 协助码即授权（默认无需二次确认）；不写入信任设备（除非保存） |
| 通知与审批 | 配对、来控、控制权、文件、任务状态、确认请求、离线补拉 | 直连在线实时推送；可选 Hub 提供离线队列与推送适配 |
| 剪贴板与其他 | 剪贴板文本/图片同步、快捷指令模板、审计日志 | 剪贴板由内嵌传输引擎提供会话内同步 |
| 设置 | 连接模式（自动/直连/Hub）、语音引擎与模型、权限、安全与审计、外观与关于 | 多端一致的分组设置 |

### 1.3 非目标

- 不做商业分发或企业内部使用（FreeLink 当前产品范围；RustDesk 融合后的发布方案按实际依赖/链接边界复核 AGPL-3.0 义务；Sharkode 仅作通用交互参考，不依赖或复制其源码/素材，其个人非商业许可不作为 FreeLink 的发布许可）。
- 不重写远控协议、编解码与输入注入：基于 RustDesk 核心模块做深度融合，不保留外部 RustDesk 客户端作为产品依赖。
- 不实现 iOS 或 macOS 客户端；首期只交付 Windows、Linux、Android。
- 不内置或代管大模型：模型与 API Key 只保存在本机 FreeLink 设置中（系统钥匙串），由内置引擎读取。
- 不建设公网多租户账号体系：默认单用户（无 Hub 或自建 Hub），但数据模型与接口高解耦，预留多用户扩展（见 4.7）。
- 不强制任何服务器：不部署 Hub 也能在局域网/直连条件下使用；不承诺无服务器情况下穿透所有 NAT。

---

## 2. 设计依据与约束

### 2.1 开源项目的定位与融合方式

| 项目 | 提供的能力 | 限制与事实 | 许可与融合方式 |
|---|---|---|---|
| **RustDesk** | 跨平台远程桌面核心（采集、键鼠/触控、多显示器、剪贴板）、双向连接、文件传输、打洞/中继协议、Flutter UI 体系 | 上游支持 Android、iOS、Windows、macOS、Linux；本项目只吸收 Windows/Linux/Android 所需核心，iOS/macOS 不作为 FreeLink 客户端目标；Android 被控需 MediaProjection + 无障碍；Wayland/平台权限各有约束 | AGPL-3.0；**吸收核心模块**进入 `freelink-core`（`fl-transport`），整体产物按 AGPL-3.0 发布 |
| **Freefall** | 语音 + 屏幕 AI Agent：读屏 → 规划 → 决策 → 安全门 → 键鼠执行；任意模型；MCP/CLI/本地 WebSocket；提供 macOS 客户端与 Windows/Linux Rust runner | 当前核查基线将 macOS 14+ Apple Silicon 标为正式支持，Windows/Linux 为 preview；Windows runner 默认 dry-run，Drive 模式目前拒绝，真实桌面端到端需单独验证 | MIT；作为 FreeLink 受管引擎集成的协议、进程边界与打包方式须原型验证，不预设可直接冻结打包 |
| **Sharkode（`challmy/Sharkode`）** | 手机接手电脑 Codex/Cursor 进度、语音与远控的通用交互参考 | 已核实 main：`ed9a4f624f1165409e0ef5bc7ab6dfbff173deaa`；此前 `otivvito/sharkode` 为误查历史，不是 FreeLink 依赖 | `LICENSE.md` 为《个人非商业使用许可协议》v1.0（2026-12-17），不是 MIT；仅参考通用交互，独立实现，不复制源码/素材 |
| **Opensky** | 桌面语音/文本代理：本机明确快捷命令优先、模型规划、屏幕理解、动作执行与停止；支持多 Provider/本机处理路径 | 实验性桌面 Agent；平台与模型能力随版本变化；不承担 FreeLink 设备互控与任务看板传输 | MIT；**仅借鉴交互与命令路由原则**，不引入其运行时或代码，Freefall 保持唯一语音 AI 操控引擎 |

### 2.2 关键约束

4. **Android 被控需要显式授权**：屏幕录制（MediaProjection）+ 无障碍服务 + 前台服务；不同厂商 ROM 可能有差异。Android 同时作为控制端；iOS/macOS 客户端不在产品范围。
5. **Freefall 上游支持信息（仅作技术背景）**：当前核查版本将 macOS 14+ Apple Silicon 标为正式支持，Windows/Linux 有 Rust runner 但标为 preview；FreeLink 不因此扩展产品平台范围。Windows runner 默认 dry-run 且当前拒绝 Drive；各目标平台真实捕获、输入与集成能力必须按锁定 commit 验证，不以 README 或可编译代替运行验证。
6. **Sharkode 来源与许可已核实**：`challmy/Sharkode` main 基线为 `ed9a4f624f1165409e0ef5bc7ab6dfbff173deaa`。`LICENSE.md`《个人非商业使用许可协议》v1.0（2026-12-17）允许个人阅读、编译、测试和修改，不可转授权；企业/团队业务用途和对外再分发需书面授权。FreeLink 仅参考通用交互并独立实现，不复制其源码/素材，不将该许可称为 MIT。
7. **Freefall 许可与集成边界**：MIT；当前核查基线的 Windows/Linux runner 能力标为 preview，实际集成须以锁定版本协议和 Windows/Linux/Android 平台实测为准，不预设冻结打包方案。
6. **深度融合与许可**：把 RustDesk 核心源码模块嵌入同一软件后，FreeLink 整体属于 AGPL-3.0 衍生作品，**整体发布须采用 AGPL-3.0**（此前选择的 MIT 只适用于"进程边界调用"的薄壳方案，与本架构冲突）。个人自用无分发义务；公开开源时需附完整源码与许可声明。
7. **连接与服务器**：服务器不是必需（见 4.8）。局域网可零服务器直连；公网 P2P 取决于 NAT 类型与 IPv6；对称 NAT / 运营商 CGNAT / 企业防火墙下需要可选中继（Hub）或用户已有的虚拟局域网/内网穿透。`FreeLink Hub` 是可选单二进制组件。
8. **上游同步**：RustDesk 上游迭代活跃，融合后需记录基线版本，定期合并上游修复（改动集中在 `fl-transport` 适配层，减小差异）。

---

## 3. 方案选型

### 3.1 候选方案对比

| 维度 | A. 单体内核深度融合（推荐） | B. 薄壳编排（三软件串联） | C. 自研传输（WebRTC/从零） |
|---|---|---|---|
| 做法 | 统一 Flutter UI + 统一 Rust 内核 `freelink-core`：吸收 RustDesk 核心模块作为传输引擎；内置 Freefall 引擎为受管进程；原生实现任务看板；可选一体化 Hub | 三个软件各自独立运行，FreeLink 只做控制面与唤起外部 App | 不用 RustDesk 核心，自建或基于 WebRTC 重写远控/文件 |
| 体验 | 一个安装包、一个托盘/入口、一套界面与设置；无跳转外部 App | 割裂：跳转 RustDesk/Freefall App、多处权限与配置 | 一体但能力弱、成熟度低 |
| 工程量与风险 | 中大：需消化 RustDesk 核心并与 Flutter 桥接；但可复用其成熟采集/输入/协议 | 中，但体验不达标 | 极大：编解码/输入注入/NAT 穿透/文件传输/跨平台都要重造 |
| 许可 | 若选定与 RustDesk 核心同一进程/源码融合，则评估 AGPL-3.0 整体发布；薄壳或独立服务模式需按实际边界另行复核 |
| 结论 | ✅ 采用 | ❌ 即"缝合怪"，被否决 | ❌ 不推荐 |

### 3.2 深度融合原则

- **一个软件**：统一安装包、统一托盘/通知/权限引导、统一设置；不出现"唤起 RustDesk App"或"单独启动 Freefall"。
- **一个内核**：`freelink-core`（Rust）统一持有传输、身份与连接策略、会话与权限、语音引擎适配、任务监视与本地存储；Flutter UI 只通过 `flutter_rust_bridge` 调用。
- **传输内嵌**：画面/输入/文件/剪贴板/打洞/中继全部由内核的 `fl-transport` 提供（源自 RustDesk 核心），不保留其独立界面与独立进程。
- **语音集成待验证**：Freefall 上游提供 Python brain 与分平台组件；FreeLink 仅验证并支持 Windows/Linux/Android 所需的可行集成组合，macOS 客户端不在产品范围。优先以锁定协议做 dry-run 原型，再决定受管进程、协议适配或原生模块组合。
- **项目来源状态**：RustDesk 提供传输融合候选，Freefall 提供语音 Agent 候选，Opensky 提供快捷命令与安全交互参考；已核实的 `challmy/Sharkode` 仅提供手机接手电脑任务的通用交互参考，FreeLink 独立实现且不复制其源码或素材。
- **连接策略内建**：内核自动按「局域网 → 虚拟局域网 → IPv6/IPv4 打洞 → Hub Relay」顺序选路；Hub 可选，不强制安装。

---

## 4. 总体架构

### 4.1 分层架构图

```
┌────────────────── FreeLink 首期交付（Windows / Linux / Android）──────────────────┐
│  UI 层（Flutter；Windows / Linux / Android，统一界面与交互）                         │
│    设备 · 会话 · 任务看板 · 语音 · 文件 · 设置                                     │
├─────────────────────────────────────────────────────────────────────────────────┤
│  freelink-core（Rust，同进程/动态库，经 flutter_rust_bridge 暴露给 UI）           │
│  ├─ fl-transport  内嵌传输引擎（源自 RustDesk 核心：屏幕采集/编解码/输入注入/      │
│  │                 多显示器/剪贴板/文件传输/打洞与中继协议）                        │
│  ├─ fl-net        设备身份与密钥、配对/信任、连接模式决策（LAN/虚拟网/IPv6/打洞/   │
│  │                 中继）、会话与权限、事件总线                                    │
│  ├─ fl-agent      Freefall 适配（协议、平台组件与生命周期由原型验证后确定）      │
│  ├─ fl-watch      AI 会话任务监视（Codex/Cursor 等）与任务看板聚合                  │
│  └─ fl-store      本地 SQLite（设备/会话/传输/任务/审计）+ 系统钥匙串               │
├─────────────────────────────────────────────────────────────────────────────────┤
│  Freefall 语音组件（仅评估 Windows / Linux / Android 所需集成；不得假定单一 Python Brain 可覆盖目标平台） │
│  平台能力：屏幕录制/辅助功能/麦克风权限、Android 被控（MediaProjection + 无障碍）、  │
│            托盘/前台服务/通知、自启动、系统钥匙串                                   │
└─────────────────────────────────────────────────────────────────────────────────┘
            │ 直连：LAN / 虚拟局域网 / IPv6 / P2P 打洞（首选）
            │ 兜底：Hub Relay（仅直连失败时）
            ▼
   （可选）FreeLink Hub 单二进制：发现/ID + STUN/候选交换 + Relay + 可选事件同步与离线通知
    可跑在 VPS / NAS / 家中主机 / Docker；不部署时局域网/直连仍完整可用
```

### 4.2 四类数据面

| 数据面 | 承载内容 | 通道 |
|---|---|---|
| 会话/控制面 | 配对、会话信令、任务看板、通知、审批、语音指令文本、剪贴板小文本、缩略图 | 统一会话通道（加密）：直连优先；仅在无法直连时经可选 Hub 中继/存储转发 |
| 远控面 | 屏幕画面、触控/键鼠、多显示器、会话剪贴板 | 内嵌传输引擎 `fl-transport`（RustDesk 兼容协议）：直连优先（LAN/虚拟局域网/IPv6/打洞）→ Hub Relay 兜底 |
| 文件面 | 文件/文件夹、断点续传、进度、校验 | 同一 `fl-transport` 文件模式（直连优先 → Hub Relay 兜底） |
| 语音面 | 语音指令文本、任务状态/步骤/确认（跨设备）；执行端按验证后的平台组件本地读取屏幕与执行 | 指令与事件走统一会话通道；音频/屏幕是否外发以所选转写与模型 Provider 的真实数据路径为准，UI 必须明确告知 |

> 直连模式下，会话/远控/文件/语音文本共用同一条端到端加密连接（内核多路复用）；Hub 只看到密文与最小元数据。

### 4.3 模块清单与职责

| 模块 | 形态 | 职责 |
|---|---|---|
| FreeLink App UI | Flutter（Windows / Linux / Android） | 设备/会话/任务看板/语音/文件/设置；统一状态、权限引导、通知与浮层 |
| `fl-transport` | Rust 模块（内嵌） | 屏幕采集/编码、输入注入/触摸、多显示器、剪贴板、文件传输、打洞/中继协议（基线来自 RustDesk 核心） |
| `fl-net` | Rust 模块（内嵌） | 设备身份密钥、配对与信任、`peer_id`/地址管理、mDNS/虚拟网卡识别、连接模式决策、会话与权限、事件总线 |
| `fl-agent` | Rust 模块 | 统一语音任务 API；按验证后的平台集成形态适配 Freefall；管理任务状态、确认和停止映射 |
| `fl-watch` | Rust 模块（内嵌） | 监视本机 Codex/Cursor 等 AI 会话，生成任务看板数据与状态变化事件 |
| `fl-store` | Rust 模块（内嵌） | 本地 SQLite、系统钥匙串/Keystore 封装、审计与离线事件缓存 |
| 内置语音引擎 | Freefall Brain 与客户端组件（集成形态待验证：受管进程/本地协议适配/平台原生链接） | 语音/文本任务规划、读屏、安全门与键鼠执行（Freefall MIT，具体分发边界以锁定版本与依赖清单复核） |
| `freelink-hub`（可选） | Rust 单二进制 / Docker | 合并的设备发现/ID、STUN/候选交换、Relay、可选事件同步与离线通知；`/v1` API/WSS |
| 平台集成 | 各平台原生能力 | 权限向导、托盘/通知、Android 被控（MediaProjection+无障碍）、自启动、系统分享/拖拽入口 |

### 4.4 技术栈选型

| 领域 | 选型 | 理由 |
|---|---|---|
| UI | Flutter（Windows / Linux / Android 统一 UI） | 桌面与 Android 复用主要界面和交互；平台能力单独适配 |
| 内核 | Rust workspace（`freelink-core`）+ `flutter_rust_bridge` | Windows/Linux/Android 共用核心逻辑，复用 RustDesk 核心模块 |
| 传输引擎 | 吸收 RustDesk 采集/输入/编解码/文件/剪贴板/打洞模块 | 复用成熟实现，避免重造远控 |
| 语音引擎适配 | Freefall Python brain + 各平台客户端/协议（组合待验证） | dry-run、确认、停止与权限状态映射；不可用平台显式降级 |
| 本地存储 | SQLite（`fl-store`）+ 系统钥匙串/Keystore | 单机自用足够；接口抽象便于换库 |
| 连接与穿透 | mDNS/广播发现（Android / Linux / Windows）；虚拟网卡识别；IPv6/IPv4；STUN + RustDesk 兼容打洞；可选 Hub Relay | 零服务器可用；Hub 只作兜底 |
| Hub（可选） | Rust 单二进制（API/WSS + rendezvous/relay + SQLite），Docker 镜像 | 一台小 VPS/NAS 即可；单条命令部署；也可不部署 |
| 语音转文字 | 默认手机系统 STT；电脑端可选 whisper.cpp | 低延迟、可编辑草稿、隐私可控 |
| 打包分发 | Windows MSI/NSIS、Linux AppImage/deb、Android APK | 各目标平台独立构建、签名与升级验证 |

### 4.5 部署拓扑与端口

**形态一：零服务器（客户端直连）**

```
FreeLink A ◄──────── 加密直连（LAN mDNS / 虚拟局域网 / IPv6 / 打洞）────────► FreeLink B
   （二维码/邀请码携带地址候选与指纹；不依赖任何中心服务）
```

**形态二：可选 FreeLink Hub（仅当需要公网发现、中继兜底或离线通知时部署）**

```
FreeLink A ──HTTPS/WSS 443──► freelink-hub（发现/候选交换/事件） ◄──HTTPS/WSS── FreeLink B
FreeLink A ◄────────── 直连成功则媒体不过 Hub；失败时经 21117 Relay 兜底 ──────────► FreeLink B
```

| 端口 | 协议 | 用途 | 归属 |
|---|---|---|---|
| 443 | TCP | 会话 API / WSS（HTTPS） | Hub（可选） |
| 21115 | TCP | NAT 类型测试 | Hub（可选） |
| 21116 | UDP + TCP | 设备发现/注册与打洞信令（RustDesk 兼容） | Hub（可选） |
| 21117 | TCP | Relay 中继（直连失败兜底） | Hub（可选） |

> 不部署 Hub 时不需要任何入站端口；客户端只发起出站连接。也可让客户端指向已有的 RustDesk 兼容 hbbs/hbbr。

### 4.6 关键配置项

| 配置 | 默认 | 说明 |
|---|---|---|
| 连接模式 | `auto` | `auto`（直连优先）/ `lan` / `direct`（仅公网直连）/ `hub`（指定 Hub） |
| `FREELINK_HUB_DOMAIN` | — | 可选 Hub 对外地址（HTTPS）；客户端可填或不填 |
| `FREELINK_HUB_DB` | `/data/hub.db` | Hub 的 SQLite 路径 |
| `FREELINK_RELAY_ENABLE` | `true` | Hub 是否启用中继兜底 |
| `FREELINK_MAX_RELAY_FILE_MB` | 50 | 中继暂存/转发的文件上限（超出直接端到端流式，不暂存） |
| `FREELINK_PAIRING_TTL_SEC` | 300 | 配对码/协助码/邀请有效期 |
| `FREELINK_ASSIST_MAX_MIN` | 60 | 协助会话最长时长 |
| `FREELINK_CONFIRM_TIMEOUT_SEC` | 60 | 语音任务风险确认超时（超时拒绝） |
| `FREELINK_OFFLINE_QUEUE_TTL_H` | 24 | Hub 离线事件保留时间（仅 Hub 模式） |
| `FREELINK_FILE_TTL_H` | 24 | Hub 暂存文件过期时间（仅 Hub 模式） |
| `FREELINK_TASK_THUMBNAIL_INTERVAL_SEC` | 2 | 任务看板缩略图推送间隔（0 关闭） |
| 客户端 | — | 连接模式、Hub 地址（可选）、收件箱路径、语音引擎/模型、STT 语言、外观 |

### 4.7 解耦与多用户扩展预留

当前默认单用户（无 Hub 或自建 Hub），但内核与可选 Hub 按"可切换为多用户"的高解耦方式设计：

- **身份与账号可插拔**：定义 `AuthProvider` 接口（单用户本地模式 / 多用户账号模式）；设备令牌带 `owner_id` 作用域，所有请求按 `owner_id` 过滤。
- **数据模型预留归属字段**：`Device`、`Session`、`Transfer`、`VoiceTask`、`AgentTask`、`AssistCode`、`Event` 均含 `owner_id`（单用户固定 `local`）；唯一键与查询带 `owner_id`。
- **存储抽象**：`fl-store` 接口化，SQLite 默认实现，预留 PostgreSQL（Hub 多用户时）与迁移脚本。
- **权限与配额集中**：会话权限判定、设备可见性、文件/事件查询集中在 `fl-net` 服务层函数，便于加入多用户隔离与配额。
- **协议与界面不变**：单用户与多用户共用同一 `/v1` API 与客户端；多用户只增加登录/切换账号与成员管理。
- **模块边界清晰**：`fl-transport`、`fl-net`、`fl-agent`、`fl-watch`、`fl-store` 单向依赖、接口明确，可独立测试；Hub 可拆分为独立进程/服务。

### 4.8 连接模式与 NAT 穿透（服务器非必需）

**结论**：服务器不是必装项。FreeLink 默认"能直连就直连"，`FreeLink Hub` 只是可选的发现/兜底组件。不同网络下的连通方式：

| 网络场景 | 是否需要 Hub | 方式 |
|---|---|---|
| 同一局域网 | 不需要 | mDNS/广播发现 + 二维码/配对码建立信任 → 直接加密连接（地址 + 公钥指纹） |
| 双方有公网 IPv4、IPv6，或处于同一虚拟局域网 | 不需要（或仅一次性交换地址） | 二维码/邀请码携带地址候选直接连接；检测到 Tailscale / ZeroTier / WireGuard 等虚拟网卡时自动走其内网地址直连 |
| 双方都在常见家用 NAT（Full Cone / Restricted Cone） | 打洞可直连；需要轻信令/STUN 或离线交换候选地址 | STUN + 双向打洞；Hub 模式下由轻 Hub 负责发现、候选交换与 NAT 类型测试，直连成功后媒体流量不过服务器 |
| 对称 NAT / 运营商 CGNAT / 企业防火墙 | 通常需要兜底 | 打洞失败 → 经 Hub Relay 中继（端到端加密，Hub 只转发密文）；或使用用户已有的内网穿透/虚拟局域网（Tailscale、ZeroTier、frp、WireGuard、IPv6 隧道）；或做端口映射（UPnP/NAT-PMP/手动） |
| 想要"随时连、离线通知、跨设备任务看板" | 建议部署轻 Hub | 单二进制 Hub 跑在 VPS/NAS/家中主机，Docker 一条命令 |

**连接建立顺序（内核 `fl-net` 自动）**：

1. 局域网发现（mDNS/广播）与历史直连地址尝试。
2. 虚拟局域网接口（Tailscale / ZeroTier / WireGuard 等）地址尝试。
3. 公网直连：IPv6 → IPv4；需要时经 Hub（或离线邀请）交换候选地址并打洞。
4. 打洞失败 → Hub Relay 中继（需已配置 Hub）；未配置则提示"直连失败"，给出网络建议（开启 IPv6 / 使用已有内网穿透 / 部署轻 Hub）。

**纯 P2P 的边界**：不依赖任何服务器的公网连接在对称 NAT / CGNAT 下无法保证成功；任何"纯 P2P 100% 穿透"都不现实。FreeLink 的做法是零服务器可用（局域网 / 有公网 IP / 已有虚拟局域网），公网通用场景用可选的单二进制 Hub 做发现与兜底，且中继内容端到端加密，Hub 看不到画面与文件。

**零服务器的配对与重连**：

- 局域网：一端展示二维码（含内网地址列表、端口、配对码、公钥指纹）→ 另一端扫码直连完成配对。
- 跨网：可导出/导入一次性"邀请码"（含当前公网候选地址与公钥指纹，限时有效）；或直接使用已有覆盖网络的内网地址。
- 已配对设备：记住历史地址与候选，联网变化时在会话请求里自动携带新候选。

---

## 5. 领域模型与数据

### 5.1 实体关系（概念）

```
Device 1 ─── * Pairing * ─── 1 Device
Device 1 ─── * Session ─── 1 Device
Session 1 ─── * Transfer（或独立点对点传输）
Device 1 ─── * VoiceTask ─── 1 Device
AssistCode 1 ─── 0..1 Session
Device 1 ─── * Event / Audit
```

### 5.2 核心实体

**Device**

| 字段 | 类型 | 说明 |
|---|---|---|
| device_id | string(uuid) | 设备唯一标识 |
| owner_id | string | 归属账号；单用户模式固定为 `local`（多用户扩展预留） |
| name | string | 用户可改的设备名 |
| platform | enum | android / windows / linux |
| app_version / os_version | string | 版本信息 |
| pubkey | string | 设备身份公钥（Ed25519） |
| roles | set | controller / host（可兼） |
| peer_id | string | 设备直连 ID（兼容 RustDesk ID 形式，由内核生成/上报） |
| endpoints | json | 最近可用地址：局域网、IPv6/IPv4、虚拟网卡地址、NAT 类型（直连尝试用） |
| capabilities | json | remote_control / be_controlled / file / voice_ai / clipboard |
| group / note | string | 分组与备注 |
| last_seen / online | timestamp / bool | 在线状态 |
| revoked | bool | 是否已撤销 |

**Pairing**

| 字段 | 说明 |
|---|---|
| pairing_id / code | 配对标识与 6–8 位一次性配对码 |
| initiator / target | 发起与目标设备 |
| status | pending / claimed / confirmed / rejected / expired |
| expires_at | 过期时间（默认 5 分钟） |

**Session**

| 字段 | 说明 |
|---|---|
| session_id | 会话标识 |
| type | remote / assist / file / voice |
| participants | 双方 device_id |
| control_holder | 当前控制方（或 null） |
| permissions | view / control / file / clipboard / voice_task |
| state | inviting / waiting_approval / connecting / active / ended / failed / expired |
| transport_token | 会话级短期传输令牌/一次性密钥（不落库、不写日志） |
| started_at / ended_at | 时间 |

**Transfer**

| 字段 | 说明 |
|---|---|
| transfer_id | 传输标识 |
| from / to | 设备 |
| file_name / size / sha256 | 文件元信息 |
| channel | direct / relay（经 Hub） |
| state | pending / offering / transferring / verifying / done / failed / cancelled |
| progress | 已完成字节 |
| created_at | 时间 |

**VoiceTask**

| 字段 | 说明 |
|---|---|
| task_id | 任务标识 |
| target_device | 执行任务的电脑 |
| source_device | 发起设备（手机或桌面） |
| text | 转写后的任务文本 |
| mode | guide / dry_run / background / drive |
| state | created / dispatched / running / waiting_confirm / completed / failed / cancelled / expired |
| steps | 步骤事件（节流存储） |
| confirm | 当前确认请求（动作摘要、风险级别、超时） |
| timestamps | 各阶段时间 |

**AgentTask**（任务看板项）

| 字段 | 说明 |
|---|---|
| task_id | 任务标识（Freefall 任务与语音任务共用同一 ID） |
| source | freefall / codex / cursor / other |
| device_id | 所在电脑 |
| state | running / waiting_input / waiting_approval / completed / failed / cancelled |
| summary | 当前进展摘要（最近一步或等待原因） |
| thumbnail | 最近窗口截图引用（可选、低频、可关闭） |
| updated_at | 最近更新时间 |

**AssistCode**

| 字段 | 说明 |
|---|---|
| code | 8 位协助码 |
| host_device | 受助设备 |
| scope | view / control / file / voice 的组合 |
| ttl / expires_at | 有效期 |
| state | waiting / claimed / active / ended / expired |

**Event / Audit**

| 字段 | 说明 |
|---|---|
| event_id / cursor | 自增游标，用于离线补拉 |
| device_id / peer_device_id | 相关设备 |
| type | 事件类型（见 7.3） |
| payload | 事件内容（脱敏，不含密码与令牌） |
| ts | 时间 |

> 多用户预留：Device、Session、Transfer、VoiceTask、AgentTask、AssistCode、Event 均带 `owner_id` 字段；单用户模式统一为 `local`，所有查询按 `owner_id` 过滤。

### 5.3 状态机

- **设备在线**：`offline → online → busy（会话/任务中） → online → offline`；断线超过心跳阈值判离线。
- **会话**：`inviting → waiting_approval → connecting → active → ended / failed / expired`；仅观看态为 `active` + permissions 不含 control。
- **传输**：`pending → offering → transferring → verifying → done`；异常分支 `failed / cancelled`。
- **语音任务**：`created → dispatched → running ↔ waiting_confirm → completed / failed / cancelled / expired`。

---

## 6. 功能详细设计

### 6.1 设备管理

- 首次启动注册设备，获得 `device_id` 与设备令牌；令牌存于 Windows Credential Manager、Linux Secret Service 或 Android Keystore 等目标平台安全存储。
- 设备列表展示在线状态、平台图标、能力标签与最后在线时间；支持分组（我的电脑 / 其他手机 / 协助过）、搜索、重命名、备注。
- 内核启动时生成/读取本机 `peer_id` 并登记（直连模式下仅在本机与配对设备间交换；部署 Hub 时同步到 Hub）；变化时自动更新。
- 设备撤销：吊销设备令牌、从 Trusted Devices 移除；被撤销设备需重新配对。
- 本机角色：手机默认 controller +（Android 可选 host）；桌面默认 controller + host。

### 6.2 配对与信任

**配对方式**

1. 扫码配对：一端展示二维码（含直连地址候选、配对码、公钥指纹；部署 Hub 时附带 Hub 地址与指纹），另一端扫码直连完成配对。
2. 配对码：输入 6–8 位码，由对端内核或 Hub 校验。
3. 协助码：临时支持会话，不进入信任列表（详见 6.6）。

**流程规则**

- `start` 生成一次性配对码，TTL 5 分钟，绑定发起设备。
- 对方 `claim` 时提交自身设备信息（名称、平台、公钥、能力）；发起方看到确认卡片后点确认。
- 确认后双方交换并保存：设备公钥、`peer_id`、地址候选与能力。之后所有会话请求均校验设备签名。
- 配对请求可拒绝；过期需重新生成。
- 二维码 payload 带公钥/证书指纹，扫码方校验后再连接，防中间人篡改。

### 6.3 远控与双端互控

**方向支持矩阵**

| 发起端 → 被控端 | Android | Windows | Linux |
|---|---|---|---|
| Android 控 | ✓（Android 被控须用户授权） | ✓ | ✓（X11；Wayland 能力依赖 portal/桌面环境验证） |
| Windows 控 | ✓（Android 被控须用户授权） | ✓ | ✓ |
| Linux 控 | ✓（Android 被控须用户授权） | ✓ | ✓（X11；Wayland 能力依赖 portal/桌面环境验证） |

> Android 既可控制桌面端，也可在系统授权及前台服务运行时被控；Windows/Linux 桌面端支持双向控制。

**控制权模型**

- 每条远控会话只有一个控制方与一个被控方；同一设备同一时间只允许一个活跃远控会话（后续请求排队或提示忙碌）。
- 控制权操作（会话工具栏）：
  - **仅观看**：切换为无控制权限，只接收画面。
  - **请求控制权 / 反向控制**：当前未持控制权方向对端发 `control.request`；对端同意后，FreeLink 结束当前方向控制（当前连接转为仅观看或断开），并以反向角色新建一条传输会话（使用对端 `peer_id`/地址 + 临时会话令牌），双方界面切换到反向会话。
  - **交还控制**：控制方主动归还，回到仅观看，等待对方发起或结束。
- 所有控制权变更写入会话事件与审计日志。

**连接建立与凭据**

- 发起远控时：内核经连接通道（直连或 Hub）向被控端发 `session.invite`；被控端同意后，两端内核协商会话级临时传输令牌/密钥（`transport_token`），只存内存、不落库、不写日志，由内嵌传输引擎直接建立画面与输入通道。
- 不再依赖外部 RustDesk 客户端、ID/密码复制或唤起外部窗口；用户只看到 FreeLink 自身界面。
- 选路：内核按 LAN → 虚拟局域网 → IPv6/IPv4 打洞 → Hub Relay 自动尝试（详见 4.8）。
- 无人值守（桌面）：可配置"信任设备直接连接"与固定审批策略；也可要求每次审批。
- 手机被控（Android）：必须每次手动允许（系统录屏弹窗 + 应用内确认），不支持无人值守。

**Android 被控授权**

- 被控前进入授权引导，依次完成：屏幕录制（MediaProjection 系统弹窗）、无障碍服务（手势注入）、电池优化白名单、允许被控开关。
- 被控中前台服务常驻通知，显示"正在被 X 控制"与"停止"。
- 机型差异：部分 ROM 需额外"后台弹出界面/自启动"权限，引导页按检测结果给出说明。

**会话内辅助**

- 画面质量：清晰度/流畅度/自动三档；码率与帧率展示。
- 多显示器/窗口切换：由内嵌传输引擎提供，FreeLink 工具栏提供入口。
- 剪贴板同步：由内嵌传输引擎提供会话内同步，工具栏提供开关；另提供"发送剪贴板到设备"（小文本走会话通道）。
- 会话内文件：打开 FreeLink 统一文件面板（同一传输引擎文件模式，见 6.4）。

### 6.4 文件互传

**统一文件通道**：文件互传由内嵌传输引擎（`fl-transport` 的文件模式，源自 RustDesk 核心）提供，不再区分多套独立通道；无论直连还是 Hub 中继，用户入口与记录一致。

**传输方式**

| 场景 | 通道 | 说明 |
|---|---|---|
| 已在会话中（远控/协助） | 会话内文件面板（直连优先） | 小文件即时传输、进度可见 |
| 独立发送（不在远控会话中） | 内核自动建立临时文件会话 | 直连（LAN/IPv6/打洞）优先；失败经 Hub Relay 兜底 |
| 文件夹 / 大文件 | 同一传输引擎的文件模式 | 支持目录、断点续传、进度与限速 |
| 无法直连且未部署 Hub | — | 提示"直连失败"，给出网络建议或先启用 Hub |

**传输规则**

- 传输前生成元信息（文件名、大小、SHA-256）；接收端校验 SHA-256 后才标记完成。
- 接收策略：信任设备自动接收（默认）、每次询问、仅收件箱白名单；接收端离线时默认拒绝（部署 Hub 且开启暂存时可离线暂存，TTL 24 小时）。
- 收件箱路径：桌面 `~/FreeLink/Inbox`（Windows 为 `%USERPROFILE%\FreeLink\Inbox`）；移动端 `Download/FreeLink`。
- 重名自动追加序号；保留传输历史（时间、方向、大小、通道、结果），支持重发与打开所在位置。
- 手机通过系统分享菜单（Share Sheet）直接"发送到 FreeLink"；桌面支持拖拽到窗口/托盘。

### 6.5 语音模块（AI 语音操控，Freefall）

FreeLink 的语音能力聚焦一件事：**以 Freefall 为唯一语音 AI 操控候选，让用户用语音操作电脑**；具体平台集成方式需验证；不提供独立语音留言或对讲功能。

#### 6.5.1 输入与流程

- **手机发起**：按住说话 → 手机系统 STT 实时转写 → 草稿可编辑/重录 → 用户确认发送 → 连接通道（直连或 Hub）→ 目标电脑内核 `fl-agent` → Freefall 适配层（具体客户端/协议按平台原型确定）。
- **桌面发起**：使用 FreeLink 桌面热键/悬浮胶囊直接说话或输入文本，任务状态同步到 FreeLink 原生任务看板（可在手机查看与停止）。
- **任务文本**：即语音转写后的指令（如"把浏览器里打开的页面截图发给我"）；也支持直接键入文本作为降级输入。
- **快速命令入口**：桌面端以 `Ctrl + Space`（可在设置中修改）呼出轻量命令栏，支持直接键入或按住说话；手机端通过首页与任务上下文中的输入区进入。常用、明确且可安全本地执行的命令先由本机命令路由器匹配执行，不请求模型；未匹配或需要屏幕理解、多步规划的请求进入 Freefall 规划流程。命令路由必须采用明确的命令匹配规则，不以模糊猜测把普通文本误判成可执行命令。
- **执行路径可见**：提交前显示该任务会走本机快捷命令还是 AI 规划，并展示实际 Provider、是否读取屏幕、语音转写位置及哪些内容会离开设备；云端服务收到的数据范围应与界面提示一致。持续屏幕共享时，常驻显示共享状态、Provider 与最近采样状态，并提供明显的停止共享入口。
- **执行模式**（兼容 Freefall 可提供的模式；各平台支持矩阵待验证）：
  - `guide` 引导：只解释与指点，不执行；
  - `dry_run` 演练：显示将要执行的动作，不实际点击；
  - `background` 后台（默认）：不抢占本机鼠标执行；
  - `drive` 驱动：直接操作鼠标键盘。
- **任务流程**：`created → dispatched → running ↔ waiting_confirm → completed / failed / cancelled / expired`。

#### 6.5.2 状态回传、确认与停止

- **状态回传**：当前步骤、最近步骤日志（节流合并）、屏幕缩略图（可选，默认仅在任务详情显示）、耗时。
- **安全门与动作预览**：Freefall 对发送、删除、付款、输入密码等风险动作要求确认；内核 `fl-agent` 将其转为 `confirm.request` 推送到发起设备（以及电脑本机确认入口）。确认前展示目标窗口、将执行的具体动作/步骤与影响范围，用户可查看当前屏幕，再选择允许一次 / 始终允许（本次会话）/ 拒绝；默认 60 秒超时自动拒绝。复杂多步任务可先以演练模式预览动作；即使不是 Freefall 判定的高风险动作，只要会产生明显外部副作用，也必须通过适用的确认门。无风险的普通操作不额外弹确认。
- **停止与暂停**：任务详情、桌面悬浮胶囊与共享提示中提供持续可见的停止入口。用户停止时取消排队/待执行动作并请求引擎尽快中断当前任务；立即结束实时音频/屏幕共享。UI 明确说明：停止可以阻止后续操作，但不能撤销已经送达应用的点击、按键或外部副作用。电脑端 Esc×2 或触碰鼠标键盘（Freefall 规则）暂停并回传状态；手机语音说"停止"仅作为草稿文本，需用户明确点击停止按钮后生效。
- **并发**：Freefall 同一时间只跑一个任务；新任务排队，可取消排队。

#### 6.5.3 STT 与隐私

- 默认手机端系统 STT（中文等本地语言），转写结果先成草稿、人工确认后发送；避免误识别直接触发操作。草稿在远控会话中也可配合虚拟键盘修正。
- 可选"音频文件转写"：需要时把短音频上传到电脑端，由电脑本地 whisper.cpp 转写（对齐 Freefall `--stt whisper-local` 的本地化思路）。
- **模型与 Key**：FreeLink 统一设置/钥匙串是目标体验；凭据是否能安全传给所选 Freefall 平台组件，须先由集成原型验证；手机端不传输 Key。
- **数据路径说明**：提交 AI 任务前展示当前 Provider、是否使用屏幕内容、语音转写是在本机还是服务端完成，以及文本/截图/音频是否会发送到所选服务；持续音频或屏幕共享时显示常驻状态与停止入口。任务详情保留该次任务实际使用的处理路径，便于事后查看。
- 使用云端 LLM 时，FreeLink 明确提示当前 Provider；不把屏幕/语音数据发往其他第三方。

### 6.6 远程支持（协助模式）

- **请求协助**：受助方选择权限范围（观看 / 控制 / 文件 / 语音操控）与有效期，生成 8 位协助码 + 二维码（默认 5 分钟有效、一次性）。
- **帮助他人**：支持方输入/扫码协助码 → 显示受助设备与授权范围 → 直接进入协助会话（生成协助码时已选择权限范围，视为授权；设置中可改为"加入需确认"，默认关闭）。
- **会话限制**：默认最长 60 分钟自动结束；受助方屏幕顶部/边框常显"正在被协助"提示与一键结束；支持方不能静默变更权限。
- **隐私**：协助会话前受助方看到屏幕共享提示；可选"仅共享单个窗口/显示器"由内嵌传输引擎的多显示器选择实现。
- **保存**：协助对象默认不写入信任设备；可勾选"保存为常用设备"再走正常配对绑定。
- **录制（默认开启）**：协助会话自动开始录制，不额外弹确认（协助码生成处与被协助提示条中明示"本会话将录制"）；录制文件仅保存在受助方本机，受助方可在提示条一键停止录制，或结束后删除/保留。

### 6.7 通知与消息

**事件类型**

| 事件 | 去向 | 说明 |
|---|---|---|
| `pairing.request` / `pairing.result` | 被请求方 / 双方 | 配对申请与结果 |
| `session.invite` / `session.state` | 被请求方 / 双方 | 来控、协助邀请与状态 |
| `control.request` | 对端 | 控制权切换请求 |
| `file.incoming` / `file.progress` | 接收方 / 双方 | 文件到达与进度 |
| `task.status` | 发起方 / 订阅方 | 语音任务进度 |
| `agent.task` | 任务看板订阅方 | 桌面 AI 会话（Codex/Cursor 等）任务状态与进展变化 |
| `confirm.request` | 发起方/本机 | Freefall 风险确认 |
| `notification` | 相关方 | 任务完成、离线消息等 |
| `presence.update` | 订阅方 | 设备在线状态（Hub 模式；直连模式下由会话连接推断在线） |

**投递策略**

- 在线实时：无论直连还是 Hub，都通过加密会话通道实时推送；重要事件需 ACK，未 ACK 重试。
- 无 Hub 直连模式：只有两端在线且可建立连接时可推送；离线事件保留在本机，重新连接后用 `since` 游标补发；**不承诺跨网离线推送**（零服务器的自然边界）。
- 部署 Hub：Hub 提供 24 小时离线事件队列与补拉；Android 可选接入 FCM 推送适配，未配置推送时打开 App 后补拉并显示角标。
- Android：前台服务维持会话连接（可选）；桌面 Windows/Linux：系统通知 + 托盘气泡 + 应用内通知中心。

### 6.8 Agent 任务看板（FreeLink 原生能力）

**任务看板为 FreeLink 原生能力**：显示电脑上的 AI 任务状态与步骤；已核实的 `challmy/Sharkode` 仅作手机接手电脑 Codex/Cursor 进度、语音与远控的通用交互参考，不复制其源码或素材。任务数据与远控均使用 FreeLink 自身会话/传输架构，不预设该参考项目的 WebRTC 等技术实现。

**任务来源**

- **Freefall 语音任务**：状态、步骤与确认直接来自 fl-agent 适配层（见 6.5）。
- **桌面 AI 会话**：本机内核 `fl-watch` 监视运行的 Codex / Cursor 等 AI 编程会话，识别运行中、等待输入、需要审批、完成、失败等状态；识别能力随应用版本适配，无法识别时降级为最近活跃的 AI 任务窗口或由用户手动固定窗口。
- **外部提醒**：桌面上 AI 应用自身的通知/完成提醒可由内核汇总为任务更新（可选）。

**看板内容**

- 任务列表：按设备分组，状态筛选（运行中 / 等你输入 / 需要审批 / 已完成 / 失败）；卡片展示来源应用、设备、当前状态、最近进展摘要、耗时与最后更新时间。
- 任务详情：状态时间线、步骤或日志摘要、最近截图缩略图（低频：步骤变化时或每 1–2 秒，可关闭）、待你回答/审批的提示。
- 提醒：任务完成、需要输入或审批时推送 `agent.task` / `notification` 事件；通知栏/锁屏/托盘显示摘要，点开直达任务详情。
- 动作：
  - **查看**：一键发起内嵌远控到该设备（自动连接并请求控制权），在同一软件内查看画面或回复；
  - **确认 / 拒绝 / 停止**：仅适用于 Freefall 任务（复用 6.5.2 的安全门与停止）；
  - **已读 / 忽略**：清除提醒。

**边界**

- 不传实时视频流；缩略图按低频经会话通道推送，可在设置中关闭。
- 不承诺覆盖所有 AI 应用/版本；检测失败不影响远控与任务本身。

### 6.9 剪贴板与其他辅助

- 剪贴板同步：由内嵌传输引擎提供会话内同步；FreeLink 工具栏开关；支持"发送剪贴板到设备"（小文本，会话通道）。
- 快捷指令模板：语音页可保存常用语音指令（如"截屏并发送到手机""打开浏览器搜索…"），一键复用。
- 审计日志：连接、配对、文件、任务、确认、权限变更事件；本地 JSONL + 可选 Hub 事件表；支持按设备/类型筛选与导出（脱敏）。

### 6.10 异常处理与恢复

| 场景 | 表现 | 处理 |
|---|---|---|
| 直连失败（无 Hub） | 连接失败并给出原因 | 展示网络诊断（NAT/防火墙/IPv6/虚拟网卡）；建议使用局域网、开启 IPv6、通过已有虚拟局域网/内网穿透，或部署轻 Hub；支持重试与重新导入邀请 |
| Hub 不可达（Hub 模式） | 状态条显示"Hub 离线" | 已建立的直连会话继续；内核尝试局域网/直连备用路径；Hub 恢复后自动重连并补拉事件 |
| 内嵌传输引擎初始化失败 | 远控/文件功能不可用 | 提示重启应用或查看诊断日志；其他本地功能（任务看板、语音引擎）不受影响 |
| Android 被控权限缺失 | 被控请求失败 | 进入被控授权引导，逐步检测 |
| 内置语音引擎未就绪（缺 Key/权限不足/启动失败） | 语音页状态卡提示 | 禁用"执行"按钮并给出引导（配置模型、系统权限、重启引擎）；远控、文件、任务看板其他任务源不受影响 |
| 语音计划中途失败 | 任务状态 failed | 展示失败步骤与原因，支持重新执行或修改指令 |
| 确认超时 | waiting_confirm 超时 | 自动拒绝并结束该步骤，任务标记 cancelled |
| 文件传输中断 | 传输失败 | 传输引擎支持断点续传；校验失败自动重试一次，再失败则提示 |
| 两端版本不兼容 | 请求返回 426 / 握手拒绝 | 提示升级客户端；协议带版本协商，保持向后兼容 |
| 设备忙碌/重复连接 | 第二会话被拒 | 提示"设备正忙"，可选择排队或结束后重试 |

## 7. 接口与协议设计

### 7.1 约定

- 协议分两层：**会话协议**（本节的 REST 语义与 WS 事件，负责配对、会话信令、任务看板、语音任务、文件协商等控制与数据）与**传输协议**（内嵌传输引擎负责的画面/输入/文件字节流）。
- 会话协议同时支持两种承载：
  - **直连模式**：两端内核通过加密连接直接交换会话帧（对端内核在本地通道/多路复用上扮演服务端角色），无中心服务器。
  - **Hub 模式**：部署可选 `FreeLink Hub` 时，由 Hub 提供同一套 `/v1` REST/WS 语义并负责转发、离线队列与发现。
- 响应统一包裹：`{ "ok": true, "data": {...} }` 或 `{ "ok": false, "error": { "code": "...", "message": "..." } }`。
- 错误码：`unauthorized`、`forbidden`、`not_found`、`conflict`、`rate_limited`、`expired`、`version_required`、`internal`、`unreachable`（直连/中继均失败）。
- 认证：设备身份密钥（Ed25519）签名 + 设备令牌/会话令牌；配对完成后互信。
- 时间：Unix 毫秒；ID：UUID v4；协议带 `v` 版本字段。

### 7.2 REST API 一览

| 方法 | 路径 | 用途 |
|---|---|---|
| POST | `/v1/devices/register` | 首次注册设备（name、platform、pubkey、capabilities），返回 device_id 与 token |
| POST | `/v1/devices/token/refresh` | 刷新设备令牌 |
| GET | `/v1/devices` | 获取已绑定设备与在线状态 |
| PATCH | `/v1/devices/{id}` | 重命名 / 分组 / 备注 |
| DELETE | `/v1/devices/{id}` | 解除绑定 / 撤销设备 |
| POST | `/v1/pairing/start` | 发起配对，返回 code、过期时间、二维码 payload |
| POST | `/v1/pairing/claim` | 对方凭 code 提交自身信息，进入待确认 |
| POST | `/v1/pairing/{id}/confirm` | 发起方确认绑定 |
| POST | `/v1/pairing/{id}/reject` | 拒绝配对 |
| POST | `/v1/connect/invite` | 生成一次性直连邀请（地址候选、配对码、指纹；零 Hub 跨网配对/重连用） |
| POST | `/v1/assist/codes` | 生成协助码（scope、ttl） |
| POST | `/v1/assist/claim` | 支持方凭协助码加入 |
| GET | `/v1/sessions` | 会话列表（进行中/历史） |
| POST | `/v1/sessions` | 创建会话（target、type、permissions）；返回会话信息与短期 RustDesk 凭据（或待审批） |
| POST | `/v1/sessions/{id}/actions` | 会话动作：`approve / reject / request_control / release_control / set_view_only / end` |
| POST | `/v1/voice/tasks` | 创建语音任务（target、text、mode） |
| POST | `/v1/voice/tasks/{id}/actions` | `confirm / reject / stop`（可带 `decision: once|session`） |
| GET | `/v1/agent/tasks` | Agent 任务看板列表（Freefall 任务 + 桌面 AI 会话任务，可按状态/设备筛选） |
| GET | `/v1/agent/tasks/{id}` | 任务详情（状态时间线、步骤摘要、缩略图引用、待处理提示） |
| POST | `/v1/agent/tasks/{id}/actions` | 任务动作：`mark_read / dismiss / open`（open 返回 RustDesk 连接信息；Freefall 任务仍走 voice tasks 的 confirm/stop） |
| POST | `/v1/files/transfers` | 预创建传输，返回 transfer_id 与推荐通道（lan/gateway/rustdesk） |
| PUT | `/v1/files/transfers/{id}/chunks/{seq}` | 分片上传（1 MiB/片） |
| GET | `/v1/files/transfers/{id}` | 查询传输状态与进度 |
| GET | `/v1/events?since=<cursor>` | 补拉离线事件 |
| GET | `/v1/audit?type=&device=&limit=&cursor=` | 查询审计日志 |

> 实现阶段补充 OpenAPI 文档与示例；上表为资源与动作边界。

### 7.3 WebSocket 事件协议

端点：Hub 模式为 `wss://<hub>/v1/ws`；直连模式复用两端内核的加密会话通道。连接后首帧 `hello` 携带设备令牌/会话令牌。下表 `C→G` / `G→C` 在直连模式下分别表示「本机内核 → 对端内核」与「对端内核 → 本机内核」。

统一帧结构：

```json
{
  "v": 1,
  "id": "uuid",
  "type": "task.status",
  "ts": 1766000000000,
  "from": "dev_a",
  "to": "dev_b",
  "payload": {}
}
```

| 方向 | 类型 | 说明 |
|---|---|---|
| C→G | `hello` | 认证，声明设备与能力 |
| C→G | `presence` | 更新忙碌/在线状态 |
| C→G | `command` | 转发型控制指令（带 `to` 与子类型） |
| C→G | `task.update` | 桌面端内核 上报任务与步骤（语音任务 + AI 会话任务） |
| C→G | `confirm.response` | 确认结果（once/session/reject） |
| C→G | `file.signal` | 文件传输协商（offer/accept/reject/complete） |
| C→G | `clipboard.push` | 剪贴板小文本同步 |
| C→G | `ack` | 对重要事件的确认 |
| G→C | `presence.update` | 设备上下线与忙碌状态 |
| G→C | `pairing.request` / `pairing.result` | 配对事件 |
| G→C | `session.invite` / `session.state` | 会话邀请与状态变化 |
| G→C | `control.request` | 控制权切换请求 |
| G→C | `file.incoming` / `file.progress` | 文件到达与进度 |
| G→C | `task.status` | 语音任务状态、步骤、屏幕缩略图（可选） |
| G→C | `agent.task` | 桌面 AI 会话（Codex/Cursor 等）任务状态与进展变化 |
| G→C | `confirm.request` | Freefall 风险动作确认请求 |
| G→C | `notification` | 通用通知（任务完成、离线事件提示等） |
| G→C | `error` | 错误与限流提示 |

可靠性：重要事件（邀请、确认、文件到达）需 ACK 并在 5 秒重试最多 3 次；离线事件按 `id` 幂等，24 小时内可补拉。

### 7.4 配对二维码 / 邀请码 payload

```
freelink://pair?v=1&code=48291315&fp=<对端公钥或证书指纹>&addrs=<ip:port,ip:port>&hub=https://link.example.com
```

- `addrs`：可选直连地址候选（局域网、IPv6、公网候选）；`hub`：可选 Hub 地址；`fp`：必填指纹，用于防中间人。
- 扫码方校验指纹后直接连接对端内核（或经 Hub）并 `claim`；失败回退到 Hub 或一次性邀请码。
- 协助码复用同结构，路径改为 `freelink://assist?...`。

### 7.5 内嵌传输引擎接口（源自 RustDesk 核心）

传输引擎编译在 `freelink-core` 内，不是外部客户端；FreeLink 内核通过与 RustDesk 兼容的协议与模块接口驱动它：

| 集成点 | 方式 | 说明 |
|---|---|---|
| 屏幕采集 | 吸收 RustDesk 采集模块及平台实现 | Windows 桌面采集；Linux X11/Wayland（portal）；Android MediaProjection + 用户授权 |
| 输入注入 | 吸收 RustDesk `enigo`/平台注入实现 | Windows 输入接口；Linux X11/Wayland 注入受限需验证；Android 通过无障碍服务且需显式授权 |
| 编解码与传输 | 吸收 RustDesk 视频/输入协议与会话状态机 | 与上游协议保持兼容便于复用与合并 |
| 文件传输与剪贴板 | 吸收 RustDesk 文件传输/剪贴板模块 | 统一文件面板与传输队列（见 6.4） |
| 打洞与中继协议 | 兼容 RustDesk 的 rendezvous / punch / relay 协议；STUN 与 NAT 类型测试 | Hub 模式使用 `freelink-hub`（内置兼容服务端）；亦可指向自建 RustDesk 兼容服务器 |
| 上游同步 | 记录采用的 RustDesk 版本基线；按季度/安全更新合并 | 融合改动集中在 `fl-transport` 适配层，减少与上游差异 |

> 验证项见第 12 节（核心模块可拆分性、各平台权限/输入、Wayland 等）。

### 7.6 内置 Freefall 引擎接口

FreeLink 将 Freefall 作为**语音任务引擎候选**；在受管运行时、平台原生客户端或协议适配原型通过前，不承诺无需另装、自动重启或随安装包完整分发。最终形态必须保持统一 FreeLink 界面，并满足密钥不落日志/数据库及安全门、停止行为可验证。

**集成边界（待原型验证）**

Freefall 当前仓库由 Python brain、macOS 上游客户端及 Windows/Linux Rust runner 组成，并提供本地协议；上述 macOS 客户端仅作上游事实，不纳入 FreeLink 产品。不能预设 Freefall Brain 单独就是可冻结分发的完整引擎，也不能假设一种二进制覆盖 Windows/Linux/Android。先针对锁定 commit 验证依赖、启动参数、许可 notice、协议版本和目标端 dry-run；再决定每个平台用受管进程还是原生组件。



FreeLink 统一提供 Provider/状态界面；具体引擎进程与凭据注入方式按 Freefall 各平台组件及锁定协议确定。Key 仅保存在系统凭据库，不得出现在命令行参数、普通日志或 SQLite。若由 FreeLink 受管子进程启动，则限定 loopback 通信、健康检查和进程回收。

**调用方式（`fl-agent` 内部策略，需通过原型选型）**

| 候选方式 | 用途 | 验证重点 |
|---|---|---|
| Freefall 本地协议/客户端接口 | 创建任务、读取事件与结果，复用安全门 | 协议稳定性、版本协商与各平台组件边界 |
| 受管子进程 CLI | 运行任务并读取状态 | 命令行参数安全、退出码、取消与输出格式 |
| 本地 WebSocket | 流式屏幕/音频或精细事件 | loopback 绑定、鉴权、端口协商与媒体数据边界 |

**任务事件映射**

| Freefall 侧 | FreeLink 侧 |
|---|---|
| 任务开始/规划中 | `task.status: running` |
| 每一步命令/屏幕变化 | `task.status: steps[]`（节流合并） |
| 需要确认（发送/删除/付款/密码） | `confirm.request`（动作摘要 + 风险级别 + 超时倒计时） |
| 完成 / 失败 | `task.status: completed / failed` |
| 停止/暂停（发起端按钮或本机 Esc×2/键鼠触碰） | 终止或暂停引擎任务并上报 `cancelled / paused` |

**fl-agent 内部接口（Rust）**

```rust
pub trait VoiceEngine {
    fn status(&self) -> EngineStatus;
    fn start_task(&self, req: TaskReq) -> Result<TaskId>;
    fn stop_task(&self, id: TaskId) -> Result<()>;
    fn resolve_confirm(&self, id: TaskId, decision: ConfirmDecision) -> Result<()>;
    fn events(&self) -> EventStream<TaskEvent>;
}
```

> 详细映射与确认/停止语义、各平台可用性需按锁定 Freefall 版本验证（见第 12 节）；不把“Windows/Linux preview”直接等同于所有功能均已实现。

### 7.7 文件传输协议（统一走传输引擎）

- 文件传输复用内嵌传输引擎的文件模式（与远控共享打洞/中继与端到端加密），支持单文件、多文件、目录、断点续传与进度/限速事件。
- 元数据协商走会话协议（`POST /v1/files/transfers`），实际字节流走传输通道：
  - 直连可用：LAN / 虚拟局域网 / IPv6 / 打洞直传；
  - 直连不可用：Hub Relay 转发（端到端加密，Hub 不可见内容）；接收端离线且 Hub 开启暂存时按 TTL 暂存。
- 接收端校验 SHA-256 并写入收件箱；冲突自动重命名；结果写入传输历史与审计。
- 手机分享菜单/桌面拖拽统一进入同一个传输队列。

### 7.8 任务看板交互来源与独立实现

- 已核实 `challmy/Sharkode` 为用户所指的手机接手电脑任务参考项目；仅参考通用交互，不复制源码或素材。
- 任务列表、状态聚合、通知直达、语音/远控接续由 FreeLink 原生实现；不依赖 Sharkode 的外部服务或代码。
- 远控画面与输入统一走 `fl-transport`，不单独引入未经验证的 WebRTC 轻通道。

## 8. 界面设计（另行产出）

本文档不包含逐页界面规格；页面与交互由浏览器草图确认。当前草图按任务流优先组织：手机首页以待回应、审批和运行中任务为主线，通知直达对应上下文；桌面端任务工作台在同一任务中聚合对话、进度、远控、语音和文件操作。界面参考 Opensky 的轻量快捷命令、本机常用命令优先、模型路径可见、动作预览和明确停止语义；Sharkode 仅以已核实的 `challmy/Sharkode` 为手机接手电脑进度、语音与远控的通用交互参考；通知直达、语音草稿与远控接续由 FreeLink 独立设计实现，不复制其源码或素材。Freefall 是唯一语音 AI 执行候选，不引入 Opensky 运行时或代码。停止操作取消后续动作并结束实时共享，但不承诺撤销已送达应用的点击或按键；界面显示语音转写位置、所用 Provider、屏幕读取/共享状态和数据去向。

草图位置：`ui-sketch/index.html`（总览与界面清单）、`ui-sketch/mobile.html`（移动端）、`ui-sketch/desktop.html`（桌面端），用浏览器直接打开即可。D16 为快捷命令栏，D17 为执行审阅与停止；M11/M12 展示移动任务上下文、语音处理路径与共享状态。

---

## 9. 关键流程时序

### 9.1 首次配置与配对（零 Hub / Hub 皆可）

1. 安装 FreeLink（安装包内含传输引擎与内置语音引擎）；首次启动完成权限检查（屏幕录制 / 辅助功能 / 麦克风 / 通知；Android 额外提供被控权限入口）。
2. 内核生成设备身份密钥与本机 `peer_id`；选择连接模式（自动 / 局域网 / 直连 / Hub）。
3. 一端展示配对二维码（地址候选 + 配对码 + 指纹）；另一端扫码 → 两端内核直连（或经 Hub）→ `claim` → 发起方确认 → 双方保存公钥、`peer_id`、能力与地址候选。
4. 如需 Hub：部署 `freelink-hub` 单二进制/Docker，客户端填入 Hub 地址与指纹即可；不部署也能在局域网或有直连条件时使用。

### 9.2 发起远控（含审批）

1. 发起端在设备页点「发起远控」→ 会话请求经直连或 Hub 到对端内核。
2. 对端按策略自动通过，或由用户审批（弹窗/审批条）。
3. 两端内核协商会话级临时传输令牌/密钥，启动内嵌传输引擎：按 LAN → 虚拟局域网 → IPv6/IPv4 打洞 → Hub Relay 自动选路。
4. 同一软件内展示远控画面、工具栏与触控/键鼠；结束写入审计。

### 9.3 控制权切换 / 反向控制

1. 当前未持控制权方点「请求控制 / 反向控制」→ `POST /v1/sessions/{id}/actions {action: request_control}`。
2. 对端确认后，当前方向结束或转为仅观看。
3. 新控制方以对端 `peer_id`/地址 + 临时会话令牌建立反向传输会话，双方界面切换到反向会话。
4. 同一时刻仅一方持有控制权；变更记录会话事件。

### 9.4 文件互传

- 发起方选择文件/文件夹 → `POST /v1/files/transfers` 协商元数据 → 内核自动选路（直连优先 → Hub Relay 兜底）→ 传输引擎文件模式传输 → 接收端 SHA-256 校验并落盘收件箱 → 双方进度与历史更新。
- 接收端离线：默认拒绝；Hub 模式且开启暂存时按 TTL（24 小时）暂存。
- 电脑 ↔ 手机、手机 ↔ 手机、电脑 ↔ 电脑走同一流程；手机端通过系统分享菜单入口。

### 9.5 AI 语音操控（含确认与停止）

1. 发起端按住说话 → 系统 STT 草稿 → 用户确认 → 语音任务经连接通道（直连或 Hub）到目标电脑内核 `fl-agent`。
2. `fl-agent` 调用 Freefall 适配层（具体平台组件/协议待验证）→ `task.status: running`。
3. 引擎读屏、规划并执行；步骤与缩略图节流回传发起端与任务看板。
4. 遇到风险动作 → 安全门 → `confirm.request` → 发起端/本机弹确认（允许一次 / 始终允许 / 拒绝 / 超时拒绝）→ `confirm.response` 回传。
5. 完成或失败 → 状态推送；发起端"停止" → `fl-agent` 终止任务；本机 Esc×2 或键鼠触碰暂停/停止并同步状态。

### 9.6 协助会话

1. 受助方生成协助码（选择权限范围、有效期）→ 本地生成并登记（部署 Hub 时同步 Hub）。
2. 支持方输入/扫码 → `POST /v1/assist/claim`（默认协助码即授权，无需受助方二次确认；开启"加入需确认"时等受助方允许）→ 建立协助会话。
3. 内核启动传输引擎建立画面/控制；默认自动开始录制（不额外确认）；受助方提示条提供"停止录制 / 结束"。
4. 到期或任一方结束 → 会话结束、临时令牌失效、录制落盘受助方本机；不写入信任设备（除非勾选保存）。

---

## 10. 安全、隐私与合规

### 10.1 身份与传输安全

- 设备身份：每台设备生成 Ed25519 密钥对；注册/配对时交换公钥；会话请求签名校验；支持撤销。
- 配对：一次性码（5 分钟）+ 公钥/证书指纹校验（二维码/邀请码携带 `fp`）。
- 传输：会话层使用内核协商的临时密钥（X25519 + AEAD）；内嵌传输引擎沿用 RustDesk 端到端加密；Hub 只看密文；Hub 管理面走 TLS。
- 凭据：`transport_token` 与会话密钥只在内存与会话内有效、不落库、不写日志；设备令牌可刷新与吊销；不再依赖外部 RustDesk 密码。
- 连接策略：设备信任列表 + 会话级权限 + 陌生请求必须审批；直连地址仅向已配对设备或一次性邀请对象暴露。

### 10.2 会话权限矩阵

| 权限 | 控制端可做 | 被控端可做 |
|---|---|---|
| view | 见画面 | 决定是否授予 |
| control | 键鼠/触控 | 决定是否授予、随时收回/结束 |
| file | 收发文件 | 决定是否授予、收件箱策略 |
| clipboard | 同步剪贴板（开关） | 可关闭 |
| voice_task | 发起语音 AI 任务 | 电脑端可本地取消/确认 |

### 10.3 威胁与对策

| 威胁 | 对策 |
|---|---|
| 公网扫描/暴力尝试 | 未配对设备不可建立会话（握手校验公钥）；配对码限速与一次性；Hub 只暴露必要端口 |
| 中间人攻击 | 二维码/邀请码指纹校验 + 设备公钥固定；Hub 通道 TLS + 端到端加密 |
| Hub 被攻破/中继窃听 | 端到端加密（Hub 只转发密文与最小元数据）；最小化日志；可零 Hub 直连或自建 Hub |
| 未授权远控 | 默认审批；会话级临时令牌；Android 被控需系统弹窗确认；设备可撤销 |
| 越权操作 | 会话级权限清单 + 仅观看模式 + 随时结束 + 被控端随时收回控制 |
| 语音/屏幕数据泄露 | 仅在实际转写/Provider 数据路径核实后定义默认本地/云端行为；界面明示屏幕/音频是否外发；Key 仅存系统凭据库；Freefall Private/最小采集需逐平台验证 |
| 恶意语音指令 / 提示注入 | Freefall 安全门 + 风险动作二次确认 + 危险操作"始终确认" + 任务来源审计 |
| 文件篡改/投毒 | 端到端加密 + SHA-256 校验 + 单文件大小上限 + 仅信任设备自动接收 |
| 设备丢失 | 远程撤销设备令牌、从信任列表移除、重新生成设备身份密钥 |
| 依赖许可风险 | 依据实际静态/动态链接和分发方式复核许可；RustDesk AGPL-3.0 及 Freefall MIT 保留声明；Sharkode 已核实为个人非商业许可，仅参考通用交互并独立实现，不复制源码/素材 |

### 10.4 隐私

- 数据最小化：Hub 仅存设备表、会话元数据、事件与临时文件（TTL 24 小时）；不存屏幕内容与聊天文本之外的多余数据。
- 语音文本与任务记录按 TTL 清理；审计日志可一键导出/清空（脱敏，不含密码与令牌）。
- 屏幕与语音的真实采集/发送目的地按所集成的 Freefall 平台组件和 Provider 验证结果显示，未验证前不得承诺音频始终本地或屏幕始终不外发。
- 协助会话全程提示，受助方可随时终止；录制默认开启且自动开始（不额外弹确认），受助方可一键停止/删除。

### 10.5 开源许可使用边界

| 组件 | 许可 | FreeLink 使用方式 |
|---|---|---|
| RustDesk（核心模块） | AGPL-3.0 | **深度融合**：将传输核心以源码模块形式嵌入 `freelink-core`，因此 FreeLink 整体作为衍生作品须以 AGPL-3.0 发布；保留版权与许可声明，提供完整源码获取方式。若坚持 MIT/Apache 许可，只能退回"进程边界调用"的薄壳方案，与深度融合目标冲突 |
| Freefall（Brain 与客户端组件） | MIT | 按锁定版本评估 Python brain 与各平台组件的分发/链接方式；保留版权与许可声明 |
| Sharkode（`challmy/Sharkode`） | `LICENSE.md`：《个人非商业使用许可协议》v1.0，2026-12-17（非 MIT） | 允许个人阅读、编译、测试、修改，不可转授权；企业/团队业务用途及对外再分发需书面授权。FreeLink 仅参考通用交互并独立实现，不复制源码/素材、不作为依赖 |
| FreeLink 自研部分（含整体产物） | AGPL-3.0（整体方案待复核） | 若深度融合 RustDesk 核心并采用该发布方案，需提供 AGPL-3.0 LICENSE 与对应完整源码；最终义务需按实际依赖/链接方式复核 |

---

## 11. 部署与运维

### 11.1 部署形态

FreeLink 有两种运行形态：

| 形态 | 需要什么 | 能力 |
|---|---|---|
| 零服务器（默认） | 只安装 FreeLink 客户端 | 局域网 / 公网 IP / 已有虚拟局域网下全部功能可用（直连）；无跨网离线通知与中继兜底 |
| 可选 Hub | 1 台 VPS / NAS / 家中主机（单二进制或 Docker，小内存即可运行） | 设备发现与 ID、候选地址交换/STUN、打洞辅助、Relay 兜底、离线事件队列、可选推送适配 |

### 11.2 FreeLink Hub（可选单二进制）

| 组件 | 产物 | 说明 |
|---|---|---|
| freelink-hub | 单个 Rust 二进制 / 单一 Docker 镜像 | 合并 API/WSS 与 RustDesk 兼容的 rendezvous + relay；内置 SQLite；可选内建 TLS（ACME/自签）或由 Caddy 反代 |

端口（仅部署 Hub 时需要）：

| 端口 | 协议 | 用途 |
|---|---|---|
| 443 | TCP | 会话 API / WSS（HTTPS） |
| 21115 | TCP | NAT 类型测试 |
| 21116 | UDP + TCP | 设备发现/注册与打洞信令（RustDesk 兼容） |
| 21117 | TCP | Relay 中继（直连失败兜底） |

docker-compose 结构示意：

```yaml
services:
  freelink-hub:
    image: freelink/hub:latest
    environment:
      FREELINK_HUB_DOMAIN: https://link.example.com
      FREELINK_HUB_DB: /data/hub.db
      FREELINK_RELAY_ENABLE: "true"
      FREELINK_MAX_RELAY_FILE_MB: "50"
      FREELINK_PAIRING_TTL_SEC: "300"
      FREELINK_ASSIST_MAX_MIN: "60"
      FREELINK_CONFIRM_TIMEOUT_SEC: "60"
      FREELINK_OFFLINE_QUEUE_TTL_H: "24"
      FREELINK_FILE_TTL_H: "24"
      FREELINK_TASK_THUMBNAIL_INTERVAL_SEC: "2"
    volumes:
      - ./data/hub:/data
    ports:
      - "443:443"
      - "21115:21115/tcp"
      - "21116:21116/tcp"
      - "21116:21116/udp"
      - "21117:21117/tcp"
```

> 不部署 Hub 时不需要任何入站端口，客户端只发起出站连接。已自建 RustDesk hbbs/hbbr 的用户也可让客户端指向兼容的 rendezvous/relay 服务；`freelink-hub` 是推荐的一体化替代。

### 11.3 备份与恢复

- Hub（可选）：备份 `hub.db` 与配置目录；自签证书/域名密钥一并备份。
- 客户端：设备身份密钥保存在系统钥匙串；本地数据库可重建（重新配对即可）；设置可导出/导入（不含密钥）。
- 零服务器形态无需服务器备份。

### 11.4 日志与审计

- 客户端：本地审计 JSONL + SQLite；支持筛选、导出、清空（脱敏，不含密钥/令牌/画面）。
- Hub（可选）：访问日志、事件审计、错误日志；不记录会话内容与媒体；可配保留时长。

### 11.5 升级与兼容

- 协议带版本；内核与内置语音引擎随客户端统一升级；自动更新可选。
- 定期合并 RustDesk 上游核心更新与安全修复（记录基线版本）；大版本升级前做协议兼容测试。
- Hub 与客户端 `/v1` 增量兼容；破坏性变更升 `/v2`。

---

## 12. 风险与待验证清单

| 编号 | 验证内容 | 影响 | 验证方式 | 降级方案 |
|---|---|---|---|---|
| V1 | RustDesk 核心模块拆分/嵌入的可行性与工作量（采集/输入/协议/文件等模块及平台构建） | 深度融合基础 | 源码走读 + 最小原型嵌入 Flutter/Rust 工程 | 先嵌入传输/输入核心，UI 自研；或独立进程内启动内核服务 |
| V2 | Windows/Linux/Android 采集、权限与输入行为（包括 Linux X11/Wayland 与 Android MediaProjection/无障碍） | 远控与互控 | 目标系统/设备真机测试 | 明确平台限制；Wayland 受限时降级为仅观看，Android 被控须明确授权 |
| V3 | Android 被控（MediaProjection + 无障碍）在各厂商 ROM 可用性 | 手机被控 | 多机型真机测试 | 列出支持范围；不支持的机型提示无法被控，仍可作为控制端 |
| V4 | Freefall 语音组件在 Windows/Linux/Android 的集成与打包形态 | AI 语音操控 | 核对锁定版本依赖、协议和目标平台组件；逐平台 dry-run 与安全边界验证 | 按目标平台能力分别集成或明确降级，不预设冻结打包可行 |
| V5 | Freefall MCP 工具与事件能否承载确认/停止语义 | 安全门闭环 | 阅读实现 + 实测 | 用 CLI 子进程 + 进程信号降级 |
| V6 | 公网 P2P 打洞成功率（双 cone / 对称 NAT / CGNAT / IPv6 / 虚拟局域网） | 零服务器体验 | 多网络组合实测 | 自动回退 Hub Relay；提示部署轻 Hub 或使用已有虚拟局域网/内网穿透 |
| V7 | Android 后台运行、通知与本地网络限制 | Android 体验 | 多机型真机验证前台服务、通知与连接恢复 | 未配置推送时打开 App 后补拉；不得承诺被系统杀后台后仍实时在线 |
| V8 | 桌面 AI 会话任务检测对 Codex / Cursor 等不同版本的覆盖度 | Agent 任务看板准确性 | Windows/Linux 实测目标应用版本 | 识别失败时降级为最近活跃的 AI 任务窗口或手动固定窗口 |
| V9 | 局域网 mDNS/广播发现与零服务器邀请体验（Android 本地网络权限） | 零服务器配网 | 真机测试 | 手动输入地址 / 扫码携带地址兜底 |
| V10 | 统一安装包体积与升级体验（Flutter + Rust 内核 + 语音引擎运行时） | 分发体验 | 原型打包并测量 | 引擎按需组件 / 首次启动下载（可选） |

---

## 13. 已确认决策与默认值

**已确认决策（来自评审）**

| 项 | 结论 |
|---|---|
| 产品定位 | 个人自用 / 开源项目 |
| 产品形态 | **深度融合的单一软件**：统一 Flutter UI + 统一 Rust 内核 `freelink-core`；内嵌 RustDesk 传输引擎、Freefall 作为语音 Agent 候选（集成形态待验证）、FreeLink 原生任务看板；不保留外部 App 唤起或独立界面 |
| 平台 | 首期交付范围：Windows / Linux / Android；Android 支持控制端与经用户授权后的被控端，Windows/Linux 桌面端支持双向控制；不交付 iOS、macOS 客户端 |
| 连接方式 | **服务器非必需**：默认局域网/直连优先（LAN、虚拟局域网、IPv6、打洞），可选 `FreeLink Hub` 仅作发现/STUN/Relay/离线通知兜底；对称 NAT/CGNAT 下无 Hub 不保证直连 |
| 多用户 | 当前单用户自托管；整体高解耦，预留多用户扩展（见 4.7） |
| 语音 | Freefall 作为唯一语音 AI 操控候选；集成形态和各平台能力以锁定版本原型验证为准 |
| 任务看板 | FreeLink 原生实现；`challmy/Sharkode` 来源已核实，仅参考通用交互、不复制源码/素材（见 6.8）；不预设 WebRTC 轻通道 |
| 协助录制 | 默认开启，自动开始且不额外确认；受助方可一键停止/删除 |
| 开源许可 | 发布整体方案待依赖/链接边界复核；若按深度融合 RustDesk 源码并 AGPL-3.0 发布，则遵循对应源码与网络服务条款；不能称为仅由 RustDesk 许可自动决定的法律结论 |
| 界面 | 浏览器草图已完成并等待体验反馈 |

**已选默认值（可调整）**

| 项 | 默认 | 备注 |
|---|---|---|
| UI 技术 | Flutter（Windows / Linux / Android） | 桌面端与 Android 共用主要 UI；平台插件分别实现系统集成 |
| 内核 | Rust workspace + `flutter_rust_bridge` | 吸收 RustDesk 核心模块作为 `fl-transport` |
| 语音集成 | 按锁定 Freefall 版本的 Python brain / 目标平台客户端 / 本地协议选型 | 完成 Windows/Linux/Android dry-run 与平台能力验证后决定是否受管打包 |
| Hub（可选） | Rust 单二进制 / Docker | 内置兼容 rendezvous + relay + SQLite；不部署也可用 |
| 本地存储 | SQLite + 系统钥匙串/Keystore | 接口抽象，便于后续换库 |
| 小文件/暂存阈值 | 50 MB | `FREELINK_MAX_RELAY_FILE_MB`（仅 Hub 暂存/转发相关） |
| 配对码 / 协助码 / 邀请 | 6–8 位，5 分钟有效 | 一次性 |
| 协助会话上限 | 60 分钟 | 自动结束 |
| 协助加入确认 | 默认关闭（生成协助码即授权） | 可改开启 |
| 确认超时 | 60 秒自动拒绝 | 仅 Freefall 风险动作需要确认 |
| 收件箱 | 桌面 `~/FreeLink/Inbox`；移动 `Download/FreeLink` | 可改 |
| 模型 Key 存放 | 目标为本机系统钥匙串；与 Freefall 的实际传递/存储方式需原型验证 | 不经任何网络服务中转明文 Key |
| 协助录制 | 默认开启、自动开始 | 文件仅存受助方本机 |
| 任务看板缩略图 | 低频推送（步骤变化或 1–2 秒），可关闭 | 走会话通道，不走视频流 |

> 功能设计仍在按评审意见持续调整中，后续决策继续回填本节。

---

## 14. 附录：建设顺序（依赖关系，不代表范围裁剪）

> 所有功能均在本设计范围内；以下仅为落地依赖顺序，避免在依赖未就绪时返工。

1. **内核骨架**：搭建 `freelink-core`（Rust）+ Flutter 壳与 `flutter_rust_bridge` 桥接；吸收 RustDesk 核心模块（采集/输入/编解码/协议/文件/剪贴板）；实现设备身份、配对、LAN 发现与直连传输。
2. **远控与互控**：统一远控会话与工具栏（画面/触控/键鼠/多显示器/剪贴板/会话内文件）；控制权切换与反向控制；Android 被控权限引导。
3. **文件互传**：统一传输引擎文件模式（单文件/文件夹/断点续传/收件箱/历史/校验）。
| 语音与任务看板 | Freefall 语音 Agent 组件集成（平台/协议待验证）；FreeLink 原生 AI 会话监视、任务看板与通知 |
5. **连接增强**：公网打洞/IPv6/虚拟局域网识别；可选 `freelink-hub`（发现/STUN/relay/离线事件）；离线通知与推送适配。
6. **远程支持与安全**：协助码、自动录制与提示条；权限分级与审计；Windows/Linux 桌面端及 Android 被控适配（Android 需用户授权），统一打包与升级。
