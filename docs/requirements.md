# 北辰（Lodestar）产品需求规格说明书

> 项目名 **北辰（Lodestar）**（v0.8 定名；原代号 NOVA，v0.7 阶段曾用代号 Strata）。本文档由一轮需求 grilling 产出，所有"决策"均已与需求方逐条确认，未确认项集中列于第 8 章。
>
> 本文档同时作为仓库内的规格文件，随源码版本化：<https://github.com/lodestar-ide/lodestar/blob/main/docs/requirements.md>（仓库路径 `docs/requirements.md`）。

| 项 | 值 |
| --- | --- |
| 文档类型 | 产品需求规格说明书（PRD / SRS 合体） |
| 版本 | v0.17（需求文档纳入仓库，规格随代码版本化） |
| 日期 | 2026-12-11 |
| 状态 | 架构、范围、功能面与外部基线均已锁定；规格进入主仓库 docs/requirements.md |
| 适用范围 | 桌面端（Windows/Linux/macOS）、HarmonyOS、iOS、Android |

---

## 0. 决策基线

本章是全文地基。后续所有需求条目、里程碑与风险，均由这 27 条决策推导而来。若某条决策变更，需回归检查第 4 章对应条目。

| 编号 | 决策项 | 结论 | 直接影响 |
| --- | --- | --- | --- |
| D01 | 产品形态 | 独立 IDE，自研插件宿主（非 VSCode 分支） | 插件宿主、进程模型、能力边界全部自建 |
| D02 | 交付形式 | Markdown 需求文档 | 本文 |
| D03 | 移动端定位 | 远程瘦客户端，不跑插件、不做本地调试；**V1 仅 iOS / Android**（v0.4，OQ-2） | 产品实质变为 "IDE Server + 多客户端" |
| D04 | 插件模型 | 两级：内核内嵌（可信）+ 进程外（沙箱） | 性能与隔离不再二选一 |
| D05 | 插件运行时 | 三层：Rust 原生内嵌 + WASM 组件 + 进程外二进制协议 | 热路径零 IPC，第三方生态靠 WASM/进程外 |
| D06 | 实现语言 | Rust（自研编辑器内核） | 跨语言边界仅存在于移动端原生层 |
| D07 | 桌面 GUI | rune（原生 GPU 渲染） | 见 D08 的依赖策略 |
| D08 | rune 依赖策略（v0.2 修订） | **不锁 rev**：消费上游官方 dev.N 快照，跟随 dev 分支定期合并；rune 调用全部收敛在适配层 | 上游特性可及时跟进，代价是每次上游变更都要做回归 |
| D09 | 渲染层分叉 | 桌面用 rune；移动端与 HarmonyOS 用平台原生 | UI 代码无法完全复用，需协议层解耦 |
| D10 | 编辑器内核 | 自研（不基于 CodeMirror/Monaco） | 需自建文本模型、高亮、IME、虚拟化渲染 |
| D11 | 性能基线 | 冷启 <1.5s；10 万行 60fps；空闲内存 <600MB；SSH 建连 <2s | 可写进验收标准 |
| D12 | Agent 执行位置 | Agent 跑在远端 server，模型请求由远端发出 | 移动端零算力；密钥落在远端 |
| D13 | Provider 验收标准 | 统一流式 / 工具调用 / 推理内容 / 多模态语义 | 需自建 provider 中间层，非简单 SDK 适配 |
| D14 | 凭据与出网 | 远端 keyring 加密隔离；无出网时客户端代理回退 | 内网/VPC 场景可用性保障 |
| D15 | 调试与 Agent 衔接 | DAP 为契约 + 白名单受控求值 | Agent 可读栈帧/变量，不可任意执行 |
| D16 | Agent 命令权限（v0.2 修订） | **黑名单制**：黑名单之外、权限允许的命令均可执行；不按角色分级，干活与顾问同权限 | 模式差异只剩"结果是否自动落地"，控制手段转为审批与审计 |
| D17 | 多 Agent 编排 | 单一 supervisor + 专家 agent 池 | 任务流转有唯一裁决者，避免死锁 |
| D18 | VCS / 文件传输 | Git 为唯一内置 VCS；SVN 降为可选插件；FTP → SFTP/SCP | 消除明文传输与原子性缺失 |
| D19 | 范围边界 | 多人 CRDT 协同编辑不在范围内；Agent 可驱动 IDE UI 做端到端验收；**HarmonyOS 两端不进 V1**（v0.4，OQ-2） | 前者防范围失控，后者利用 rune headless 能力 |
| D20 | opencode-rune 参考 | 以 anomalyco/opencode-rune（MIT）为架构与代码参照：client/server 分离、可嵌入 crates、组件与 headless 用法 | 借鉴而非从零设计客户端与服务端分层 |
| D21 | FTP 支持（v0.2 修订） | V1 不支持 FTP，传输仅 SFTP / SCP | 前期不投入 FTP 客户端及其明文风险 |
| D22 | 命令审批分级（v0.2 修订） | 黑名单之外，仍按"是否影响仓库历史 / 是否越界写系统路径 / 是否不可逆"分级审批 | 弥补黑名单 fail-open 的风险 |
| D23 | 上游合并节奏（v0.2 修订） | 每周同步一次上游；每次合并配视觉回归与截图基线 | 上游快更下保持可回归 |
| D24 | 角色化模型路由（v0.3 新增） | 预置 designer / implementer / diagnoser / fixer / reviewer 五类角色，各自绑定独立模型；角色可由插件注册扩展；角色切换默认在同一 agent 内分阶段进行，也可派生独立实例 | 把"设计 / 落地 / 排查 / 修复 / 评审"拆成可分别选模型的职责单元 |
| D25 | 角色与权限正交（v0.3 新增） | 角色只决定职责与模型，不携带权限差异；权限仍由 D16 的统一能力模型裁决 | 刻意偏离 OpenCode 的"角色携带 permission"，避免把已统一的权限分级绕回来 |
| D26 | 模型绑定覆盖链（v0.3 新增） | 全局默认 → 项目覆盖 → 角色绑定 → 任务级临时覆盖，后者覆盖前者 | 对标 OpenCode 的 user / project / session 三级覆盖并扩展 |
| D27 | review 模型独立性（v0.3 新增） | 不做强制约束，由用户配置；系统仅在 review 与 implement 绑定同一模型时给出一次软提示 | 自我确认偏差风险由用户承担，系统不阻断 |
| D28 | 编辑器内核自研边界（v0.5 新增） | 核心自研（文本模型 / 增量布局 / IME / 渲染），局部引入纯数据结构类 crate | 准入规则见 FR-C14，避免引入含渲染 / IO / 共享状态的依赖 |
| D29 | 国际化范围（v0.5 新增） | V1 仅英文 + 简体中文；渲染层预留 bidi 能力，RTL 与更多语言入 V2 | RTL 双向文字算法成本高，架构预留可避免后期重写渲染层 |
| D30 | 无障碍（v0.5 新增） | V1 接入 rune 的 AccessKit 通道（Win UIA / macOS NSAccessibility / Linux AT-SPI） | 上游已支持，早做成本低，事后补需回改所有控件 |
| D31 | 项目级 AI 指令文件（v0.5 新增） | 支持 AGENTS.md 类指令文件 + .lodestar/ 目录约定 | 把项目上下文随仓库分发，是 Agent 协作的基础设施 |
| D32 | MCP 接入形态（v0.5 新增） | 托管 MCP server 进程 + 工具目录；不实现 resources / prompts / sampling | 以最小代价接入外部工具生态 |
| D33 | 全局搜索（v0.5 新增） | V1 含全文检索 + workspace symbol | IDE 基础能力，workspace symbol 复用 LSP |
| D34 | 命令系统与键位（v0.5 新增） | V1 两者都做：命令注册表 + 命令面板 + 键位映射与自定义 | 插件注册命令与快捷键的前提 |
| D35 | 多客户端并发（v0.5 新增） | 单写多读：同一 Server 同时只允许一个可写客户端，其余只读旁观 | 规避协同编辑（CRDT）的复杂度，写权限可显式交接 |
| D36 | 配置体系（v0.5 新增） | 三级：用户 → 项目 → 工作区；JSON / TOML + JSON Schema 校验 | 插件、项目、角色均需独立配置入口 |
| D37 | SVN 二进制分发（v0.5 新增） | 优先内置固定版本，可被用户指向的系统版本覆盖 | Windows 默认无 svn，需保证开箱可用 |
| D38 | 自动更新（v0.5 新增） | 内置自动更新器：检测、下载、签名校验、原子安装、可回滚 | 用户体验与安全修补的通道 |
| D39 | 插件 SDK 交付（v0.5 新增） | SDK + 开发文档 + 三个可运行示例插件（L1 / L2 / L3 各一） | 直接对冲 R13 生态冷启动风险 |
| D40 | 协议序列化（v0.5 自定） | protobuf 为控制面主格式；Cap'n Proto 仅作大数据量流的可选优化 | 五端跨语言代码生成成熟度最高 |
| D41 | Provider 适配层（v0.5 自定） | 自研，不复用现成 Rust LLM 抽象库 | D13 的统一语义层（推理内容 / 工具调用 / 流事件）现成库均不满足 |
| D42 | LSP / DAP 客户端（v0.5 自定） | 自研 | 需与调试会话、Agent 上下文与角色路由打通 |
| D43 | SSH 库（v0.5 自定） | russh 优先 | 需要可控的 channel 多路复用（FR-G2），绑定层能力不足 |
| D44 | 自动更新的签名与发布策略（v0.6 新增，OQ-16） | 签名密钥托管在 CI，客户端只做验签；按渠道灰度分批 | 客户端不含发布决策逻辑，降低密钥泄露面 |
| D45 | 指令文件文件名兼容（v0.6 新增，OQ-17） | 以 AGENTS.md 为主，另允许配置额外文件名列表 | 兼容 CLAUDE.md 等既有生态约定，不锁死单一文件名 |
| D46 | MCP server 信任模型（v0.6 新增，OQ-18） | 不做内置推荐清单；用户自配 + 签名校验 + 能力声明 | 官方不为第三方工具背书，信任由声明与签名承担 |
| D48 | 命名与标识方案（v0.8 新增） | 中文名 **北辰**、英文名 **Lodestar**；代码标识统一用英文名（lodestar / lodestard / .lodestar/ / lodestar-） | 兼顾中文文化辨识度与国际可用性；配置与包名大小写敏感跨平台一致 |
| D54 | 代码所有权归属团队（v0.15 新增） | 团队 @lodestar-ide/maintainers 为唯一代码所有者；CODEOWNERS 全部条目指向该团队，不引用个人账号 | CODEOWNERS 的"Code Owners 评审"规则只认团队；个人账号无法满足强制评审 |
| D58 | 需求规格文档纳入仓库（v0.17 新增） | 本文档以 docs/requirements.md 纳入主仓库并随代码版本化，README 提供索引链接 | 规格与实现同仓演进，避免文档与代码分叉；CI 已就绪，文档改动同样受 PR / 审批 / 状态检查约束 |
| D57 | M0 仓库骨架与首个 crate（v0.16 新增） | 建立 Rust workspace（resolver 3、edition 2024、unsafe_code = forbid）与首个 crate `lodestar-core`（文档模型 + 字节偏移 ↔ 行/UTF-16 列映射，含 5 个单测）；其余 crate 按 6.1 规划增量交付 | crates.io 的 `lodestar` 精确名不可用，故根 crate 固定为 `lodestar-core`；先把"文本位置映射"这一所有消费者共用的原语做实，避免各层重复推导 |
| D56 | CI 与状态检查基线（v0.16 新增） | CI 由三个 job 组成：fmt（cargo fmt --all -- --check）、clippy（cargo clippy --workspace --all-targets -- -D warnings）、test（cargo test --workspace --all-features）；三者均为 main 的**必需状态检查**（required_status_checks.context = fmt / clippy / test） | 让"本地可复现的三条命令"成为合并门禁，与 D53 的审批门禁叠加；状态检查名与 job 名绑定，改名需同步更新 ruleset |
| D55 | 团队可见性与仓库权限（v0.15 新增） | 团队必须为 **Closed 可见**（Secret 不被 CODEOWNERS 接受）且对目标仓库有 **write** 权限 | 实测：Secret 团队会使 CODEOWNERS 校验失败并显示"contains errors"，规则形同虚设 |
| D53 | 绕过列表策略（v0.14 新增） | ruleset protect main 的绕过列表加入 osenberg-x（Always allow）；仓库所有者可自行合并与推送 main，外部贡献者的 PR 仍需 1 个审批 | 修复"作者无法自审自合"的死锁：ruleset 绕过列表为空时管理员同样被拦截，只有显式列入的 actor 可绕过 |
| D52 | 仓库基线与项目许可证（v0.13 新增） | 仓库 lodestar-ide/lodestar（Public，默认分支 main）；项目许可证暂用 Apache-2.0 **逐字原文**，随包分发的第三方二进制许可证原文归档在 vendor/licenses/ | NOTICE 与分发合规要求许可证原文逐字；Apache-2.0 与 Rust 生态一致且允许再分发（待 OQ-4 商业化决策后复核） |
| D51 | CI 发布凭据策略（v0.12 新增） | 首选 crates.io Trusted Publishing（OIDC）由 GitHub Actions 换取短期凭据，不在 CI 存长期 token；过渡期用 CARGO_REGISTRY_TOKEN 注入 publish-token（3 个月过期，需轮换提醒） | 避免长期凭据驻留 CI，并顺带消除 R36 的到期轮换负担；与已创建的 GitHub 组织配套 |
| D50 | crates.io 账号标识与 owner 消歧（v0.10 新增，v0.11 按实测修正） | 登录名固定为 GitHub 用户名 osenberg-x（既有账号无改名入口），显示名为 lodestar；添加 crate 所有者必须写 cargo owner --add cratesio:osenberg-x | crates.io 登录名与 GitHub 用户名绑定（实测 github_username_matches=true），不能假定与品牌名一致 |
| D49 | 命名落地约束（v0.9 新增，v0.11 按实测修正） | 禁止发布名为 lodestar 的 crate（精确名已被占用且永久保留）；全部 crate 使用 lodestar-* 前缀，事实根包为 lodestar-core；GitHub 组织用 lodestar-ide（已创建）；crates.io 发布账号为既有账号（登录名 osenberg-x、显示名 lodestar） | 品牌名与包名解耦；防止用户误装同名的第三方 crate |
| D47 | 全文检索实现路径（v0.6 新增，v0.7 修订，OQ-19） | **ripgrep 进程外 + 自研 trigram 倒排索引双路径**：自研索引优先（低延迟、支持结构化过滤），ripgrep 进程外扫描作回退（保证正确性与覆盖率） | 分发链路含 svn 与 ripgrep 两个第三方二进制；检索质量由两条路径双重保障 |

### 0.1 Grilling 过程中被推翻的原始假设

| 原始表述 | 修正后 | 推翻理由 |
| --- | --- | --- |
| "跨平台 IDE" | IDE Server + 多端瘦客户端 | 移动端受操作系统限制无法运行插件与调试器，强行同构必然残废 |
| "支持任意 provider" | 统一语义层（流式/工具调用/推理内容/多模态） | "任意"不可验收；不同厂商推理内容与工具调用语义差异真实存在 |
| "高性能" | 冷启 <1.5s / 10 万行 60fps / 空闲 <600MB / SSH <2s | 无数字的性能要求无法验证，也无法指导设计 |
| "万物皆插件" | 三层插件运行时，按调用频率分配技术 | 插件一律进程外会杀死输入延迟与滚动帧率 |
| "SSH 远程开发" | SSH 为传输底座，PTY/SFTP/Agent 通道复用单连接 | 多条独立 SSH 连接浪费握手时间与资源 |
| "FTP 远程文件访问" | SFTP / SCP | FTP 明文、无原子性、无权限模型，与 SSH 底座重复建设 |
| "调试与 Agent 无缝衔接" | DAP + 白名单受控求值 | 任意内存访问与任意求值风险不可控 |
| "rune 锁 rev + 内化 fork" | 跟随上游 dev.N 快照 + 适配层隔离 + 定期合并 | 需要持续吸收上游特性，锁死会阻断演进路径 |
| "命令白名单（只读）" | 黑名单 + 权限授予 + 分级审批 | 白名单与干活模型权限割裂，顾问无法完成真实任务 |
| "不同角色配不同模型 ⇒ 不同角色应有不同权限" | 角色决定职责与模型，权限由独立能力系统统一裁决 | 权限分级已在 D16 统一；角色再携带权限会把分级绕回来，且评审角色权限不足会让结论不可信 |

### 0.2 v0.4 范围确认（15 项待确认的收口结论）

| 编号 | 结论 | 影响 |
| --- | --- | --- |
| OQ-1 | FTP 关闭，V1 只做 SFTP / SCP | FR-G9–G11；后续若有硬需求以受限插件补 |
| OQ-2 | HarmonyOS 移动端与 PC 端**均不纳入 V1**；V1 移动端仅 iOS + Android | FR-A2 / A3；省去整套 ArkTS 实现 |
| OQ-3 | SVN 客户端**由第一方自研**，以插件形式交付；**V1 实现路径定为命令行封装**（4.4.1） | FR-D5–D7；新增 R22 |
| OQ-4 | 商业化未定，**按可商业化预留**：签名与供应链安全体系在 V1 留出接口 | FR-B8、NFR-S；新增 R25 |
| OQ-5 | 团队 3–5 人、Rust 熟手、**无既有代码资产** | 全部里程碑；新增 6.1 范围裁剪与 R23 |
| OQ-6 | 国内 provider 一等公民预置 + OpenAI / Anthropic + 本地 OpenAI 兼容端点 | FR-F2、F.1 预置清单 |
| OQ-7 | V1 **不做**企业 / 组织级策略，权限与审计全部本地 | FR-F9、NFR-S；策略下发接口留待 V2 |
| OQ-8 | 代码允许出端；**遥测仅本地，不上传** | F.4、NFR-O |
| OQ-9 | 首期语言：TypeScript / JavaScript、Python、Rust、Go | 4.3.1 语言矩阵 |
| OQ-10 | 终端：基础 PTY + shell 集成 + **tmux 集成** + **GPU 图形协议**；不含录制回放 | FR-G3、FR-G13、FR-G14 |
| OQ-11 | Agent 默认**产出建议待确认**，不自动落地 | FR-F7、FR-F8 默认值 |
| OQ-12 | **必须溯源**（提示 / 模型 / 工具调用 / 角色）；可信度标记可选 | FR-F9、FR-F27 |
| OQ-13 | opencode-rune **仅作参照 + MIT 代码级复用，不形成运行期依赖** | 3.8 使用纪律 |
| OQ-14 | 角色模型绑定：**静态档位建议 + 手工绑定，不做自动路由** | F.4、FR-F18 |
| OQ-15 | 角色切换上下文：**结构化契约 + 滚动摘要** | FR-F21、FR-F22、NFR-P10 |

### 0.3 v0.5 缺口收口

基于 v0.4 的复查，共发现 17 项未决项与需求缺口：12 项经需求方确认，5 项由工程判断直接决定。

| # | 缺口 | 结论 | 来源 |
| --- | --- | --- | --- |
| G-01 | 编辑器内核自研边界未界定 | 核心自研，局部引入 crate；引入准入规则见 FR-C14 | 确认 |
| G-02 | 国际化与双向文字（RTL）范围未定义 | V1 仅英文 + 简体中文，渲染层预留 bidi | 确认 |
| G-03 | 无障碍（a11y）未列入需求 | V1 接入 rune 的 AccessKit 通道 | 确认 |
| G-04 | 缺少项目级 AI 指令文件约定 | 支持 AGENTS.md 类指令文件 + .lodestar/ 目录约定 | 确认 |
| G-05 | MCP 接入形态未定义 | 托管 MCP server 进程 + 工具目录，不做完整 client | 确认 |
| G-06 | 缺少全局搜索能力 | V1 含全文检索 + workspace symbol | 确认 |
| G-07 | 缺少命令系统与键位自定义 | V1 两者都做（命令面板 + 键位映射） | 确认 |
| G-08 | 同一 Server 多客户端并发行为未定义 | 单写多读：一个可写客户端，其余只读旁观 | 确认 |
| G-09 | 配置层级与格式未定义 | 三级：用户 → 项目 → 工作区；JSON/TOML + JSON Schema | 确认 |
| G-10 | SVN 二进制分发方式未定 | 优先内置固定版本，可被用户指向的系统版本覆盖 | 确认 |
| G-11 | IDE 自身更新与分发渠道未定 | 内置自动更新器 | 确认 |
| G-12 | 插件生态起步交付物未定义 | SDK + 文档 + 三个示例插件（L1 / L2 / L3 各一） | 确认 |
| G-13 | 协议序列化格式未定案 | protobuf 为控制面主格式；Cap'n Proto 仅作可选优化 | 自定 |
| G-14 | Provider 适配层是否复用现成 Rust 抽象库 | 自研；D13 要求的统一语义层现成库均不满足 | 自定 |
| G-15 | LSP / DAP 客户端实现方式 | 自研（需与调试会话、Agent 上下文打通） | 自定 |
| G-16 | SSH 库选型 | russh 优先（需可控的 channel 多路复用） | 自定 |
| G-17 | 全文检索底层实现 | **ripgrep 进程外 + 自研 trigram 倒排索引双路径**（D47；v0.6 曾一度改为纯内置，v0.7 修订回双路径） | 自定（v0.7 修订） |

---

## 1. 产品定位

### 1.1 一句话定义

**北辰（Lodestar）**是一个**跨平台、插件化、AI 原生的远程开发环境**：以 Rust 实现的无头 IDE Server 为核心，桌面与移动端均为瘦客户端，内置可与调试器、终端、语言服务无缝衔接的多 Agent 协作体系。

### 1.2 为什么是"Server + 客户端"而不是"桌面应用 + 手机版"

这是 D03 带来的最大结构性推论，需要在需求层面明确承认：

- 移动端受限于 iOS/Android/HarmonyOS 的沙箱，无法运行插件宿主、无法 attach 调试器、无法跑 LSP；
- 因此移动端能提供的最高价值是**观察与干预**：看代码、看 diff、看 agent 进展、下指令、审批变更；
- 这些能力全部落在远端，故移动端不需要复制任何 IDE 内核；
- 桌面端同理：为了"在服务器上开发"（GPU 机器、容器、内网），桌面端也需要连到远端 Server；
- **结论**：产品不是"一个 IDE 的多个版本"，而是**一个 IDE 内核 + 多种视图终端**。所有端共享同一套协议、同一套插件、同一套 agent 上下文。

此推论直接决定了第 3 章的架构与第 6 章的里程碑顺序。

### 1.3 目标用户与核心场景

| 优先级 | 用户群 | 核心场景 | 关键能力依赖 |
| --- | --- | --- | --- |
| P0 | 远程/内网开发者 | 通过 SSH 连接 GPU/容器/内网机器开发调试 | SSH 通道、远程 LSP/DAP、Agent 跑远端 |
| P0 | AI 辅助编码重度用户 | 让 agent 读代码、跑测试、改代码、定位 bug | Agent 工具权限、顾问模式、调试衔接 |
| P1 | 多语言团队 | 统一 IDE + 按语言装 LSP/调试器插件 | 插件生态、LSP、Git |
| P1 | 移动办公开发者 | 通勤路上审阅 diff、批准 agent 操作、查日志 | 瘦客户端协议、agent 事件流、审批流 |
| P2 | 遗留系统维护者 | SVN 仓库、FTP/SFTP 设备上的代码 | 可选插件生态 |

### 1.4 范围边界

**范围内**

- 桌面客户端（Windows/Linux/macOS）
- IDE Server（无头，可本地或远端运行）
- 移动端客户端（iOS / Android，V1 仅此两端）
- 编辑器内核、插件宿主、Agent 体系、调试集成、语言服务、版本控制、终端与文件传输
- 首期语言：TypeScript / JavaScript、Python、Rust、Go

**明确不在范围内（V1）**

| 项 | 原因 | 后续可能 |
| --- | --- | --- |
| 多人实时协同编辑（CRDT） | D19；成本极高且与"单用户远程开发"主线冲突 | 视用户诉求重启评估 |
| 多人共享会话/跟随模式 | 同上 | V2 候选 |
| 账号体系与云同步 | 本产品定位为本地优先工具，账号体系属于另一条产品线 | 与企业版分离 |
| 原生 FTP 客户端 | D21 / OQ-1 已关闭 | 若确有硬需求，以受限插件补 |
| 内核级 SVN 客户端 | SVN 改为第一方插件交付，核心只内置 Git | — |
| HarmonyOS 移动端与 PC 端 | OQ-2；NEXT 不兼容 Linux 应用，需整套 ArkTS 实现 | V2 单独立项，协议层预留 |
| 企业 / 组织级策略下发 | OQ-7；V1 单用户本地配置 | 预留策略下发接口，V2 评估 |
| 终端会话录制与回放 | OQ-10；首期不做 | V2 候选 |
| 云端 IDE / 容器编排 | 属于基础设施产品，不在工具边界内 | 通过 adapter 预留 |

---

### 1.5 命名与标识（v0.8）

**中文名：北辰　英文名：Lodestar**

"北辰"即北极星。《论语·为政》以"譬如北辰，居其所而众星共之"喻人心归附——北辰居中不动，群星环拱。取此名，正合本产品的结构：**一个内核（北辰）为枢，多端客户端、多插件、多 Agent、多模型环拱协同（群星）**，内核居中承载、诸端环绕其外。

英文名 Lodestar 取"引路之星"义，与中文意象同源，且可被国际用户直接读写。

| 标识 | 取值 |
| --- | --- |
| 产品中文名 | 北辰 |
| 产品英文名 | Lodestar |
| 桌面 / 移动客户端二进制 | lodestar / lodestar-mobile |
| 无头服务端二进制 | lodestard |
| 项目级配置目录 | .lodestar/ |
| crate 前缀 | lodestar-（如 lodestar-core、lodestar-protocol） |
| 事实根 crate | lodestar-core（**不可用 lodestar 精确名**，见 1.5.1） |
| crates.io 发布账号 | 登录名 osenberg-x（= GitHub 用户名，既有账号无改名入口）；显示名 lodestar 已同步 |
| GitHub 组织 | lodestar-ide（github.com/lodestar 已被占用） |

**命名原则**：代码、配置与二进制标识符统一使用英文名，保证跨平台文件系统大小写敏感、脚本工具链、URL 与包名的一致性；中文名用于品牌、中文文档与对外传播。

**备选（未采用，保留可切换）**

| 中文名 | 英文名 | 意象 | 未采用原因 |
| --- | --- | --- | --- |
| 金声玉振 | Chorus | 金石与玉相击成音，集大成 | 偏重多模型共鸣，弱化"内核为枢"的结构意象 |
| 榫卯 | Tenon | 不用钉不用胶的咬合结构 | 插件咬合意象佳，但英文名对国际用户陌生 |
| 格物 | Inquiry | 格物致知 | 契合开发者求知，但与"多端协同"结构无直接映射 |

### 1.5.1 命名占用核验（v0.9，2026-12-11 实测）

核验方式：crates.io API（带 User-Agent 直查精确名与搜索接口）、GitHub 用户 / 组织页 HTTP 状态。

| 命名空间 | 目标名 | 结果 | 说明 |
| --- | --- | --- | --- |
| crates.io 精确 crate 名 | lodestar | **已占用（200）** | 既有 crate：Composable semantic source-code indexing and vector search，v0.2.0，2026-07-16 发布，111 次下载，仓库在 GitLab，未声明许可证，分类 database / development-tools |
| crates.io 精确 crate 名 | lodestar-core | 空闲（404） | 事实根包候选 |
| crates.io 精确 crate 名 | lodestar-protocol | 空闲（404） | 客户端 ↔ Server 协议 |
| crates.io 精确 crate 名 | lodestar-plugin-sdk | 空闲（404） | 对外插件 SDK |
| crates.io 精确 crate 名 | lodestar-agent | 空闲（404） | Agent 运行时 |
| crates.io 精确 crate 名 | lodestar-editor / lodestar-ui / lodestar-rune | 空闲（404） | 编辑器内核 / UI / 渲染适配 |
| crates.io 精确 crate 名 | lodestar-lsp / lodestar-dap / lodestar-vcs / lodestar-terminal | 空闲（404） | 语言服务 / 调试 / 版本控制 / 终端 |
| crates.io 精确 crate 名 | lodestar-search / lodestar-config / lodestar-ipc / lodestar-mcp / lodestar-cli / lodestar-server / lodestar-plugin / lodestar-sdk | 空闲（404） | 其余规划包名 |
| crates.io 用户名 / GitHub 组织命名空间 | lodestar | 用户名槽位空闲（404）但既有账号无法占用；组织名 lodestar-ide 空闲且已创建 | 详见 1.5.2 实测结论 |
| GitHub 用户 / 组织 | lodestar | **已占用（200）** | 不可用 |
| GitHub 用户 / 组织 | lodestar-ide | 空闲（404） | 使用此名 |

**结论与落地约束**

1. **不得发布名为 lodestar 的 crate。** 该精确名已被一个同属开发者工具领域（语义源码索引 / 向量检索）的 crate 占用；crates.io 的 crate 名一经发布即永久保留（yank 也不释放），无法回收。
2. **统一前缀策略成立。** 18 个规划中的 lodestar-* 包名全部空闲，事实根包用 lodestar-core，对外门面用 lodestar-plugin-sdk / lodestar-sdk。
3. **二进制名与 crate 名解耦。** 客户端 lodestar、服务端 lodestard 作为可执行文件名不受 crates.io 命名约束，可照常使用；但安装文档需提示用户勿误装 crates.io 上那个同名的第三方 lodestar crate。
4. **发布账号与仓库名分离。** crates.io 账号用 lodestar，GitHub 组织用 lodestar-ide；两者分属不同命名空间，互不影响（crates.io 用户名的可注册性依据见 1.5.2）。
5. **存在抢占窗口。** crates.io 用户名与 GitHub 组织名均先到先得且无保留机制——**M0 的首批动作即应完成这两处注册**，否则品牌标识可能被他人抢注。

### 1.5.2 crates.io 用户名规则与 owner 消歧（RFC 3946）

crates.io 已在 [RFC 3946](https://github.com/rust-lang/rfcs/pull/3946)（2026-04-07 提出并实施）中把"crates.io 用户名"与"GitHub 用户名"解耦：**注册时字段预填 GitHub 用户名并提示是否可用，并允许自选未被占用的 crates.io 用户名**；此后也不再随 GitHub 重命名自动同步。**注意：自选仅适用于新注册账号；既有账号没有改名入口（见下方实测结论）。**

**因此 crates.io 的 lodestar 用户名槽位本身是空闲的**——它与已存在的 github.com/lodestar 是两个互不相干的命名空间。但能否由既有账号占用，取决于该账号是否已固定了登录名（见下方实测）。

用户名合法性（RFC 第 167–183 行）：

| 规则 | 说明 |
| --- | --- |
| 字符集 | 仅 [a-zA-Z0-9]、连字符 -、下划线 _ |
| 起始 | 不能以 - 或 _ 开头 |
| 长度 | ≤ 39 字符 |
| 唯一性 | 忽略大小写、忽略 - 与 _ 差异（hello-there 与 Hello_There 视为同名） |
| 保留名单 | 标准库顶层模块与关键字、Windows 保留文件名等不可注册 |

**实测（2026-12-11）：crates.io 登录名绑定 GitHub 用户名，且既有账号无改名入口**

crates.io API /api/v1/users/osenberg-x 返回：id 439458、创建于 2026-08-28、login=osenberg-x、name=lodestar、github_username_matches=true。据此确定 crates.io 的两条身份字段：

| 字段 | 来源 | 本项目取值 | 能否单独修改 |
| --- | --- | --- | --- |
| 登录名（login，crates.io 命名空间） | GitHub 用户名 | osenberg-x | **否**——crates.io 设置页无用户名字段；GitHub 用户名又因 github.com/lodestar 被他人占用而无法改成 lodestar |
| 显示名（name） | GitHub 显示名 | lodestar | **是**——改 GitHub 显示名后退出重登 crates.io 即同步（已达成） |

由此修正一条操作规则：

- **对 crate 添加所有者的消歧前缀是 cratesio:osenberg-x**，不是 cratesio:lodestar（后者不是任何账号的登录名）。
- 本账号 github_username_matches=true，不带名称不一致标记（该标记只会出现在 github.com/lodestar 那位同名者身上）。
- 若未来发布账号必须以 lodestar 作为 crates.io 登录名，只能新建账号并在注册时自选用户名；既有账号无此路径。

**注册执行状态（2026-12-11 实测终态）**

| 对象 | 目标名 | 实测结果 |
| --- | --- | --- |
| GitHub 组织 | lodestar-ide | **已创建**：id 367601858，created_at 2026-12-10T22:53:16Z，https://github.com/lodestar-ide（经 GitHub API /orgs/lodestar-ide 复核） |
| crates.io 账号显示名 | lodestar | **已达成**：name=lodestar，页头与资料页均已同步 |
| crates.io 账号登录名 | lodestar | **未达成**：账号为既有账号（id 439458），登录名锁定 osenberg-x，crates.io 无改名入口 |
| crates.io 账号邮箱 | 必填 | **已设置并验证**：osenberg@qq.com Verified!（资料页复核） |
| crates.io publish token | 发布凭据 | **已创建**：publish-token；scopes = change-owners、crate-owner-invitations、publish-new、publish-update、trusted-publishing、yank；Never used；创建于 2026-12-11；**3 个月后过期**；crates.io 只存哈希，token 值仅创建时显示一次 |
| crates.io 用户名空闲位 | lodestar | **仍空闲**（API 返回 Not Found），存在被他人抢占风险，但本账号无法占用 |
| crates.io crate 名 | lodestar | **已被他人占用**（语义源码索引与向量检索 crate，111 次下载，未声明许可证），crate 名永久不可回收；事实根包改用 lodestar-core |

**发布前置条件（2026-12-11 已全部满足）**

- crates.io 账号邮箱：已添加并验证。
- crates.io publish token：已创建（publish-token，3 个月有效期）。
- token 值只在创建时显示一次，crates.io 仅存哈希——需由账号持有者本人保管（本地 cargo login 凭据或口令管理器），不进仓库、不进 CI 明文、不进聊天记录。

**CI 凭据策略（D51）**

首选 **crates.io Trusted Publishing（OIDC）**：由 GitHub Actions 以 OIDC 身份向 crates.io 换取短期发布凭据，CI 不需要长期 token，也就不存在 3 个月轮换问题——这与刚创建的 GitHub 组织 lodestar-ide 正好配套（trusted publisher 按 仓库 + workflow 维度配置，需要仓库先存在）。当前 token 已具备 trusted-publishing scope，可用于在 crates.io 侧登记 trusted publisher。

在 Trusted Publishing 配置完成前，CI 暂用 CARGO_REGISTRY_TOKEN 环境变量注入 publish-token；因该 token 3 个月过期，需建立轮换提醒（见 R36）。

**GitHub 组织初始化**：组织 lodestar-ide 已创建但尚无仓库，需初始化首个仓库（README、LICENSE、NOTICE、CODEOWNERS、默认分支保护）；其中 LICENSE 取决于商业化决策（OQ-4）。

---

## 2. 能力域总览

原始 13 条需求被重组为 7 个能力域，共 76 条功能需求（FR）。

| 能力域 | 覆盖原始需求 | 需求条目数 | 风险等级 |
| --- | --- | --- | --- |
| A. 平台与运行时 | 1（跨平台）、3（高性能） | 8 | 高 |
| B. 插件内核 | 2（万物皆插件） | 9 | 高 |
| C. 编辑器内核 | 5（文件编辑）、8（LSP 跳转）、9（Markdown） | 12 | 高 |
| D. 版本控制 | 6（Git/SVN） | 5 | 中 |
| E. 调试 | 7（调试与 Agent 衔接） | 5 | 中 |
| F. Agent 体系 | 4（任意 provider）、10（顾问/多 Agent/任务流转）、14（角色化模型路由） | 26 | 高 |
| G. 远程与传输 | 11（SSH/终端）、12（远程开发）、13（文件传输） | 11 | 高 |

### 原始需求 → 功能需求映射

| # | 原始需求 | 归属 | FR 编号 | 处理方式 |
| --- | --- | --- | --- | --- |
| 1 | 跨平台 5 端 | A | FR-A1~A8 | 改写：Server + 多端瘦客户端 |
| 2 | 万物皆插件 | B | FR-B1~B9 | 细化：三级运行时 + 能力授权模型 |
| 3 | 高性能 | A | NFR-P1~P9 | 量化：九项可测基线指标 |
| 4 | Agent 支持任意 provider | F | FR-F1~F4 | 改写：统一语义中间层 |
| 5 | 文件编辑器 | C | FR-C1~C5 | 细化：自研内核 |
| 6 | Git/SVN 管理 | D | FR-D1~D5 | 改写：Git 内置，SVN 插件 |
| 7 | 调试与 Agent 无缝衔接 | E | FR-E1~E5 | 细化：DAP + 受控求值 |
| 8 | LSP 语言跳转 | C | FR-C6~C9 | 细化：Server 侧统一托管 |
| 9 | Markdown 渲染 | C | FR-C10~C12 | 细化：同源渲染器 |
| 10 | 顾问模式/多 Agent/任务流转 | F | FR-F5~F14 | 细化：supervisor 模型 |
| 11 | SSH / 终端 | G | FR-G1~G5 | 细化：单连接多路复用 |
| 12 | SSH 远程 Agent/非 Agent 开发 | G | FR-G6~G8 | 改写：Server 化 |
| 13 | FTP 远程文件访问/传输 | G | FR-G9~G11 | 改写：SFTP/SCP |

## 3. 架构总览

### 3.1 系统分层

~~~mermaid
flowchart TB
    subgraph CL["客户端层 Clients"]
        D1["桌面客户端<br/>Rust + rune<br/>Windows / Linux / macOS"]
        M1["iOS 客户端<br/>SwiftUI"]
        M2["Android 客户端<br/>Jetpack Compose"]
        M3["HarmonyOS 客户端<br/>ArkTS / ArkUI"]
    end

    subgraph SRV["IDE Server 层（无头 Rust 进程 lodestard）"]
        BUS["协议层 / 事件总线"]
        WS["工作区与会话"]
        PH["插件宿主"]
        AR["Agent 运行时<br/>Supervisor + 专家池"]
        LSC["LSP 客户端"]
        DBG["DAP 客户端"]
        VC["Git"]
        PTY["PTY / 终端"]
        VFS["VFS 抽象"]
    end

    subgraph INP["同进程"]
        RP["Rust 原生插件"]
        WP["WASM 组件插件"]
    end

    subgraph EXT["宿主进程（Server 拉起并监管）"]
        LSP["语言服务器<br/>rust-analyzer / tsserver / pylsp"]
        DAP["调试适配器<br/>lldb-dap / debugpy / jdwp"]
        EPL["进程外插件<br/>任意语言"]
    end

    D1 --> BUS
    M1 --> BUS
    M2 --> BUS
    M3 --> BUS
    BUS --> WS
    WS --> PH
    WS --> AR
    WS --> LSC
    WS --> DBG
    WS --> VC
    WS --> PTY
    WS --> VFS
    PH --> RP
    PH --> WP
    PH --> EPL
    LSC --> LSP
    DBG --> DAP
    AR --> DBG
    AR --> PTY
    AR --> VFS
~~~

**关键不变量**

1. 客户端不持有业务逻辑。客户端只做"渲染 + 采集输入"，所有语义计算在 Server。
2. Server 必须能无头运行（无 GUI 环境可用），这是移动端与远程开发的共同前提。
3. 桌面端可本地模式运行（Server 以子进程方式就近拉起，仍走同一协议），以保证本地延迟与一致性；远程模式则 Server 在远端。
4. 所有跨端交互只有一条协议，不存在"本地路径"与"远程路径"两套实现。

### 3.2 进程模型

| 进程 | 语言 | 生命周期 | 说明 |
| --- | --- | --- | --- |
| lodestar（桌面客户端） | Rust + rune | 用户会话 | GUI + 输入；本地模式下内嵌 Server 线程池 |
| lodestar-mobile | Swift / Kotlin / ArkTS | 用户会话 | 纯视图客户端，无插件、无 LSP、无调试器 |
| lodestard（IDE Server） | Rust | 可独立常驻 | 工作区、插件宿主、Agent、LSP/DAP/VCS/PTY |
| 语言服务器 | 各自原生 | 由 Server 管理 | rust-analyzer、tsserver、pylsp 等 |
| 调试适配器 | 各自原生 | 由 Server 管理 | lldb-dap、debugpy、jdwp 等 |
| 进程外插件 | 任意语言 | 由 Server 监管 | 崩溃不影响 Server；重启策略可配 |

### 3.3 客户端 ↔ Server 协议

- 形态：单条双向长连接 + 多路复用流（参照 LSP base protocol 的帧格式，但 payload 走二进制编码）。
- 帧：Content-Length 头 + 二进制 payload；**控制面统一使用 protobuf**（D40，五端跨语言代码生成成熟度最高），大数据量流可选 Cap'n Proto 作为优化手段。
- 流类型：request/response（控制面）、event（单向推送）、stream（双向，如终端输出、Agent 流式响应、审批请求）。
- 恢复：Server 保持会话状态与事件日志；客户端重连后先取状态快照，再按游标补拉增量事件。
- 认证：本地模式用随机令牌 + 本地端口；远程模式走 SSH 通道或 TLS + 用户令牌。

### 3.4 SSH 作为传输底座

~~~mermaid
sequenceDiagram
    participant C as Lodestar Client
    participant SSH as SSH 单连接
    participant D as lodestard（远端）
    C->>SSH: 建立连接（密钥 / 密码 / agent）
    C->>SSH: 开 channel 3 → Server 控制面 RPC
    SSH->>D: 转发
    C->>SSH: 开 channel 0 → PTY 交互
    SSH->>D: 转发
    C->>SSH: 开 channel 1 → sftp 传输
    SSH->>D: 转发
    C->>SSH: 开 channel 2 → TCP 端口转发
    SSH->>D: 转发
~~~

- 单条 SSH 连接承载终端、SFTP、端口转发、Server 控制面，避免多次握手（对应 D11 的 SSH 建连 <2s）。
- 已知主机校验（known_hosts）、跳板机（ProxyJump）、SSH agent 转发、密钥管理必须原生支持。
- 连接保活与断线重连：心跳 + 会话保持，重连后复用同一逻辑会话。

### 3.5 插件运行时三层（D05）

| 层 | 技术 | 适用 | IPC 开销 | 生态 |
| --- | --- | --- | --- | --- |
| L1 原生内嵌 | Rust dylib / 静态链接 | 编辑器命令、视口、语法高亮、diff、Markdown | 零（同进程） | 仅第一方或严格锁版本 |
| L2 WASM 组件 | wasmtime + WASI 2.0 Component Model（WIT 接口） | 跨语言纯计算插件、格式转换、lint 规则 | 边界调用，微秒级 | Rust / TS / 其他 wasm 目标 |
| L3 进程外 | 任意语言 + 本地 socket + 二进制协议 | 语言服务器、调试器、SVN、第三方工具 | 进程边界，最高 | 任意 |

**硬性规则（性能保护）**

- 输入延迟路径、滚动渲染路径、编辑命令路径**禁止**走 L2/L3 跨进程调用。
- L2/L3 插件与内核的交互必须使用批量接口（单次调用传输批量数据），禁止高频小消息往返。
- L3 协议默认二进制；JSON-RPC 仅作为兼容模式提供，且必须在文档中标注"不适用于热路径"。

**Rust 原生插件的已知代价**：Rust 不保证跨编译器版本的 dylib ABI 稳定（rust-lang internals 讨论）。对策：使用带版本校验的 ABI 层（如 abi_stable），或锁死工具链 + 统一 crate 版本矩阵，并约定 L1 插件随 IDE 主版本一起重编译发布。

### 3.6 能力与权限模型

能力以 (资源, 动作, 作用域) 三元组表达，由插件清单声明、由用户或策略授予，授予结果为可撤销的 token 并进入审计日志。

| 能力 | 动作 | 典型作用域 |
| --- | --- | --- |
| fs.read / fs.write / fs.delete | 读 / 写 / 删 | workspace 根、排除目录 |
| proc.exec | 执行命令 | 黑名单拦截 + 已授予的执行权（不按角色分级） |
| net.fetch | 网络请求 | provider 域名白名单 / 全域（策略决定） |
| vcs.read / vcs.write | 读状态 / 提交推送 | 仓库路径 |
| lsp.query | 查询符号与诊断 | workspace |
| debug.attach / debug.eval | 附加 / 受控求值 | 会话 + 白名单表达式 |
| ui.inspect / ui.act | 读元素树 / 脚本化输入 | 指定视图 |
| agent.spawn | 派生子 Agent | 受调度器配额限制 |

### 3.7 技术选型清单

| 领域 | 选型 | 理由 | 风险 |
| --- | --- | --- | --- |
| 桌面 GUI | rune（上游 dev.N 快照，不锁 rev） | GPU 渲染、单 draw call、headless 可驱动 | pre-release 且快更，见 R1 / R16 |
| 参考实现 | opencode-rune（MIT） | client/server 分层、可嵌入 crates、组件与 headless 用法 | 与上游同源，需防"跟随式分叉" |
| 布局/排版 | rune 内置（Taffy / Parley） | 文本质量是编辑器命脉 | 上游绑定 |
| 文本模型 | 自研 rope + 树形数据结构 | 大文件编辑性能 | 算法可借鉴 GPUI（Apache-2.0），需法务确认 |
| 语法高亮 | tree-sitter | 增量解析、多语言统一 | 超大文件需降级 |
| 异步运行时 | tokio | 统一 I/O 与多路复用 | 多线程模型需与 rune 渲染线程协调 |
| 协议序列化 | protobuf（Cap'n Proto 可选） | 跨五端代码生成成熟 | — |
| SSH | russh（D43）+ 自研多路复用 | 需可控的 channel 复用 | 需自研的部分较多 |
| 终端 | portable-pty / wezterm-term + Windows ConPTY | 跨平台 PTY 抽象 | Windows 行为差异 |
| 版本控制 | git2（libgit2）+ 必要时调 CLI | 结构化访问 + 覆盖长尾命令 | libgit2 与 git CLI 行为差异 |
| SVN | 官方 svn CLI 封装 + 内置二进制（V1 定案，见 4.4.1） | 全协议覆盖、行为一致、Agent 可直接调用 | 二进制分发与状态扫描性能，见 R22 |
| LSP / DAP | 自研客户端（D42） | 需与调试会话、Agent 上下文、角色路由打通 | 生态兼容工作量 |
| Provider 适配层 | 自研（D41） | 统一语义层须处理推理内容 / 工具调用 / 流事件差异 | 现成 Rust 抽象库均不满足 D13 |
| 全文检索 | 自研 trigram 倒排索引 + ripgrep 进程外回退（D47） | 自研索引低延迟，ripgrep 保证覆盖率与正确性 | 两个第三方二进制（svn + ripgrep）带来分发负担，见 R31 |
| 项目级指令 / MCP | Markdown 指令文件 + MCP stdio 客户端 | Agent 生态入口 | 仓库内容注入需过滤，见 NFR-S |
| WASM | wasmtime + Component Model | 沙箱与可移植 | 边界调用开销 |
| Agent 工具协议 | 兼容 MCP | 复用外部工具生态 | MCP 语义与内核能力模型需对齐 |
| 凭据 | OS keychain + 加密文件回退 | 不落明文 | Linux 无 keyring 需降级 |
| Markdown | pulldown-cmark（GFM）+ HTML 消毒 | CommonMark 兼容 + 安全 | 消毒规则需覆盖 XSS 面 |

### 3.8 参考实现：opencode-rune

opencode-rune（<https://github.com/anomalyco/opencode-rune>，MIT）是 Anomaly 用 Rust + rune 从零重写的 OpenCode 桌面端，弃用 Electron 与 DOM。它与本项目在架构与定位上高度重合，是 D20 的参照物。

**结构**

| 目录 | 作用 | 对 Lodestar 的借鉴 |
| --- | --- | --- |
| apps/desktop | 桌面客户端（Rune 渲染） | 与 Lodestar 桌面端形态一致 |
| apps/web | 浏览器端 | 验证"同一套 UI 描述可跨渲染后端" |
| apps/installer | 安装与更新 | 桌面分发与更新通道参考 |
| crates/* | 可被任意 Rune 应用以 git 依赖嵌入的共享 crate | 插件宿主分层与内核 crate 拆分的范本 |

**可直接吸收的结论**

- **服务端与客户端彻底分离**：OpenCode 服务在远端，桌面端只是原生渲染前端。这与 Lodestar 的 D03 / D12 同构，说明该形态已被生产验证。
- **可嵌入 crate 分层**：把会话与核心能力放进可被外部依赖的 crate，宿主只做装配。可直接借鉴为 Lodestar 的 lodestard-core / lodestard-sdk 分层，并作为 L1 插件的开发基座。
- **组件复用**：虚拟化高亮代码、分栏 diff、rune-mermaid（把 LLM 输出的 Mermaid 渲染为矢量图）——其中虚拟化高亮与分栏 diff 与 Lodestar 的 D10 / D14 需求直接对应。
- **性能口径**：官方称较 Electron 快 10–100 倍、120Hz 渲染，可作为 Lodestar 性能基线（D11）的横向参照与对外宣传口径来源。
- **许可友好**：MIT，可复用代码与设计，但需在依赖与归属上标注来源。

**角色与模型的既有做法：OpenCode agents 对照**

OpenCode 的 agent 定义为 description + mode + model + prompt + permission + temperature / top_p + steps，支持全局 / 项目 / 会话三级覆盖；权限用 glob 模式匹配且**最后一条匹配优先**；未指定模型时 subagent 继承调用方模型。这是 Lodestar 角色模型最直接的参照。

| OpenCode 做法 | Lodestar 采纳 | 说明 |
| --- | --- | --- |
| 每个 agent 独立绑定 model | 采纳 | 对应 FR-F18 角色-模型绑定 |
| 全局 / 项目 / 会话三级覆盖 | 采纳并扩展 | 增加"角色级"与"任务级"，见 FR-F19 |
| 未指定模型时继承调用方 | 采纳 | 角色未绑定时回退全局默认 |
| steps 限制迭代次数 | 采纳 | 对应 FR-F24 角色级步数上限 |
| permission 按 agent 声明、glob 匹配 | **部分采纳** | Lodestar 权限由独立能力系统统一裁决（D25），角色不携带权限差异 |
| plan agent 的 edit / bash 为 deny | **不采纳** | 该设定使方案角色无法执行验证命令，正是 D16 推翻的"顾问无法自证"问题 |
| review agent 的 edit 为 deny | **不采纳** | 评审应基于同一权限体系，否则结论不可信 |

**使用纪律**

- 仅作参照与复用来源，**不形成运行期依赖**，避免与上游实现分叉。
- 借鉴须落到 Lodestar 自己的抽象层（能力模型、协议、权限授权），不得直接搬运其业务逻辑。

## 4. 功能需求详述

### 4.1 A. 平台与运行时

| FR | 需求陈述 | 验收口径 |
| --- | --- | --- |
| FR-A1 | Windows / Linux / macOS 桌面客户端，基于 rune 提供一致 UI 与交互 | 三平台功能对齐度检查表通过；Windows 须处理 ConPTY、路径、换行、凭据管理器差异 |
| FR-A2 | HarmonyOS 不纳入 V1（OQ-2 已结论） | 移动端与 PC 端均不在 V1 交付范围；如需支持另立项目，协议层预留 |
| FR-A3 | iOS / Android 移动客户端（瘦客户端，V1 仅两端） | 仅依赖 Server 协议；无插件、无本地调试器；弱网下可降级为只读 |
| FR-A4 | lodestard 无头 Server，可在无 GUI 环境运行 | 服务器 / 容器 / CI 环境可运行；提供健康检查与就绪探针 |
| FR-A5 | 客户端 ↔ Server 协议：单连接多路复用、断线恢复 | 断网 30s 后重连，会话与编辑内容不丢失；事件不重复不丢失 |
| FR-A6 | 工作区与状态持久化 | 崩溃后重启可恢复上次会话、打开文件、Agent 任务 |
| FR-A7 | 性能预算在架构层强制 | 每条热路径标注预算；超预算需在代码评审中说明 |
| FR-A8 | 本地可观测性：性能探针、链路追踪、结构化日志 | 任一操作可回溯到具体进程与调用链 |
| FR-A10 | 无障碍：接入 rune 的 AccessKit 通道 | 可聚焦元素可被读屏软件遍历；核心交互元素均有语义标注 |
| FR-A11 | 国际化边界：V1 仅英文 + 简体中文；渲染层预留 bidi | 全部文案走资源表；渲染接口预留双向文本与 RTL 排版参数 |
| FR-A12 | 多客户端连接：单写多读 | 同一 Server 同时只允许一个可写客户端；其余客户端只读旁观并实时同步；写权限可显式交接 |
| FR-A13 | 自动更新器：检测、下载、签名校验、原子安装、回滚 | 更新包必须通过签名校验；失败自动回滚到上一版本；支持禁用与手动检查 |
| FR-A14 | 更新签名与发布策略：密钥托管在 CI，客户端只验签；按渠道灰度 | 客户端二进制中不含任何发布决策逻辑；灰度按渠道分批；任一渠道可单独回滚 |
| FR-A15 | CI 工作流：fmt / clippy / test 三个 job | 每次 push 与 PR 触发；clippy 以 -D warnings 视为失败；本地可用同名三条命令复现 |
| FR-A16 | 必需状态检查：main 的 fmt / clippy / test 全部为合并门禁 | 状态检查未通过时 PR 不可合并；新增 crate 后 job 必须覆盖 workspace 全量 |

**约束**

- 桌面端在 Linux 上须处理 Wayland / X11 差异；rune 已知在 Wayland 拖放、layer-shell、全局快捷键上不完整（见 R1）。
- 移动端三端原生实现不可避免重复劳动：需在协议层提供"视图表述"抽象，使移动端 UI 尽量由服务端下发的视图描述驱动，而非逐端硬编码业务逻辑。
- 单写多读（FR-A12）：只读客户端仍需接收完整事件流与文件变更推送；写权限交接必须显式操作并广播给全部客户端。
- 自动更新（FR-A13）：更新过程不得破坏正在运行的会话与未提交改动；更新失败必须可回滚到上一版本。
- 无障碍（FR-A10）：走 rune 的 AccessKit 通道，控件语义标注需在 UI 层统一实现，不允许各插件自行实现。

### 4.2 B. 插件内核

| FR | 需求陈述 | 验收口径 |
| --- | --- | --- |
| FR-B1 | 支持 L1 / L2 / L3 三层插件运行时 | 三层各至少有 1 个真实插件跑通端到端 |
| FR-B2 | 插件清单（manifest）：能力声明、兼容版本、依赖 | 缺失或越权声明时拒绝加载并给出可读原因 |
| FR-B3 | 权限授予 / 撤销 / 审计 | 授权弹窗粒度到"能力 × 作用域"；撤销后立即失效 |
| FR-B4 | 插件生命周期与崩溃隔离 | L3 插件崩溃不影响 Server；按策略自动重启或熔断 |
| FR-B5 | L1 插件版本矩阵 | IDE 升级时明确列出需重编译的插件清单 |
| FR-B6 | 内核 API 语义化版本 + 兼容窗口 | 至少兼容前两个次版本；破坏性变更需迁移说明 |
| FR-B7 | L3 插件协议：二进制优先，JSON-RPC 兼容 | 协议一致性测试套件通过 |
| FR-B8 | 插件分发与信任链（签名） | 未签名 / 被篡改插件拒绝加载 |
| FR-B9 | 插件可 headless 测试 | 插件可在无 GUI 环境跑单元 / 集成测试，CI 可执行 |
| FR-B10 | 命令系统：插件可注册命令，命令面板可搜索与执行 | 命令注册表可见、可搜索、带快捷键与菜单归属 |
| FR-B11 | 键位映射与用户自定义 | 键位可改绑并持久化；冲突检测并给出提示 |
| FR-B12 | 配置体系三级：用户 → 项目 → 工作区 | 后者覆盖前者；全部走 JSON Schema 校验，非法配置给出精确报错位置 |
| FR-B13 | 插件 SDK 与示例插件交付 | SDK 覆盖 L1 / L2 / L3 三层；随附三个可运行示例插件与开发文档 |

**约束**

- "万物皆插件"在本产品中的准确含义是：**所有业务能力（编辑器、Git、终端、调试、Agent、语言服务）均为插件，宿主只提供进程管理、协议、渲染与权限裁决**。宿主本身不含任何业务逻辑。
- 宿主最小职责清单（不可插件化的部分）：窗口与生命周期、渲染循环、进程监管、协议编解码、权限裁决、凭据存储、工作区标识。
- L1 插件必须声明其在热路径上的调用频次预期，宿主对超预期调用做限流告警。
- 命令是插件与宿主的统一交互入口：插件能力通过命令注册表暴露，命令面板与键位映射是其前台（FR-B10 / FR-B11）。
- 第三方依赖准入：仅允许引入纯数据结构 / 算法类 crate，禁止引入含渲染、IO 或共享状态的 crate（与 FR-C14 同源约束）。
- 插件 SDK 覆盖 L1 / L2 / L3 三层，并随附三个可运行示例插件（FR-B13），对冲 R13 的生态冷启动风险。

### 4.3 C. 编辑器内核

| FR | 需求陈述 | 验收口径 |
| --- | --- | --- |
| FR-C1 | 文本模型：rope、增量解析、大文件分块加载 | 100MB 单文件打开 <2s，不阻塞 UI |
| FR-C2 | 视口虚拟化渲染 | 10 万行文件滚动稳定 60fps（D11） |
| FR-C3 | 输入系统：IME 组合输入、多光标、宏、括号与补全 | 中 / 日 / 韩输入法下无光标跳动与吞字 |
| FR-C4 | 语法高亮（tree-sitter，增量） | 编辑延迟不因高亮增加而劣化；超阈值自动降级 |
| FR-C5 | 文件树、多标签、工作区模型 | 与远程 / 本地工作区语义一致 |
| FR-C6 | LSP 客户端在 Server 侧托管 | 同一语言多项目共享一个语言服务器实例 |
| FR-C7 | 定义跳转 / 引用 / 重命名 / 悬停 | 跳转延迟 P95 <300ms（本地 Server） |
| FR-C8 | 诊断与代码动作 | 诊断与代码文本联动，终端 / 编辑器共享 |
| FR-C9 | 语言服务器生命周期管理（启动、崩溃重启、超时） | 崩溃自动重启且不阻塞编辑器 |
| FR-C10 | Markdown 渲染与预览 | CommonMark + GFM（表格、任务列表、代码块） |
| FR-C11 | 同源 Markdown 渲染：聊天、diff 说明、注释共用渲染器 | 三处渲染结果一致（同一渲染管线） |
| FR-C12 | 渲染安全：HTML 消毒、外链策略、图片策略 | 恶意 Markdown 不执行脚本；外链默认新窗口 + 无 referrer |
| FR-C13 | 全局搜索：全文检索 + workspace symbol | workspace symbol 复用 LSP；全文检索结果可定位到行列、支持正则与大小写敏感选项 |
| FR-C15 | 全文检索双路径实现（D47）：自建 trigram 倒排索引 + ripgrep 进程外回退 | 索引命中走自研索引；索引不可用或未覆盖时回退 ripgrep 扫描；.gitignore 语义、文件类型判定、大小写敏感均可配置 |
| FR-C14 | 编辑器内核自研边界与依赖准入规则 | 核心（文本模型、增量布局、IME、渲染）自研；仅允许引入纯数据结构 / 算法类 crate，禁止引入含渲染、IO 或共享状态的 crate |

**约束**

- 编辑器内核实现与宿主 UI 解耦：内核只暴露"文档模型 + 渲染指令"，允许未来替换渲染后端（见 R2 缓解措施）。
- Markdown 渲染器与 Agent 消息渲染共用同一实现，避免出现"提示注入绕过渲染"。
- 全文检索**双路径**：自研 trigram 倒排索引优先（低延迟、支持结构化过滤），索引不可用或未覆盖时回退 ripgrep 进程外扫描（保证正确性与覆盖率）（D47 / FR-C15）。自研索引需自行实现 .gitignore 与忽略规则语义、大小写与文件类型判定。
- 索引为增量更新：由文件系统事件驱动，节流后重建受影响文件的倒排项；两条路径均不可用时才降级为目录遍历扫描。
- 两条路径的结果必须可互相校验：质量回归集需对同一批查询比对自研索引与 ripgrep 的命中差异（R32）。
- 编辑器内核只以自有数据类型对外暴露，第三方 crate 不得出现在公共 API 签名中（FR-C14）。
- 渲染层预留 bidi 能力（FR-A11）：文本整形与排版接口接受双向参数，V1 不实现 RTL 但改动成本控制在一层。

**4.3.1 首期语言支持矩阵（OQ-9）**

| 语言 | 语法高亮 | 语言服务器 | 调试适配器 |
| --- | --- | --- | --- |
| TypeScript / JavaScript | tree-sitter | tsserver / vtsls | node --inspect |
| Python | tree-sitter | pylsp / pyright | debugpy |
| Rust | tree-sitter | rust-analyzer | lldb-dap |
| Go | tree-sitter | gopls | dlv（DAP 模式） |

语言服务器与调试适配器均由 Server 侧托管与监管；新增语言以插件形式扩展，不修改内核。

### 4.4 D. 版本控制

| FR | 需求陈述 | 验收口径 |
| --- | --- | --- |
| FR-D1 | Git 状态、差异、历史（内置） | 大仓状态刷新不阻塞 UI；采用后台增量刷新 |
| FR-D2 | 分支、提交、stash、push / pull（凭据与代理配置） | 代理、SSH key、HTTPS 凭据三类均可用 |
| FR-D3 | 合并冲突三向视图 | 与 agent 产生的补丁共用同一 diff 引擎 |
| FR-D4 | 大仓库性能 | 10 万文件仓库状态刷新 <3s（后台） |
| FR-D5 | SVN 由第一方自研并以插件形式交付；V1 实现路径定为**命令行封装**（4.4.1 定案） | 插件可用 FR-D6 的最小功能集；插件缺失时核心功能不受影响，UI 有明确引导 |
| FR-D6 | SVN V1 最小功能集：checkout / update / status / diff / log / commit / revert / resolve / info / ls / add / delete / move | merge 与 externals 不在 V1；状态刷新后台化，不阻塞 UI |
| FR-D7 | SVN 插件以 CLI 后端实现，输出解析仅使用 --xml | 禁止解析本地化的人类可读输出；解析失败必须显式报错而非猜测 |

**约束**

- D18 / OQ-3：SVN 不进核心，但由第一方自研并以插件交付；核心 VCS 抽象必须允许插件注册新的版本控制系统。
- SVN 实现路径已于 v0.4 定案（4.4.1）：**V1 走命令行封装 + 内置官方 svn 二进制**，插件内以 SvnBackend 抽象隔离，为 V2 的原生实现保留替换点。
- Git 凭据交给系统凭据管理器，不进 Server 明文存储。

**4.4.1 SVN 实现路径定案（v0.4）**

**方案对比**

| 维度 | 命令行封装（方案 A） | 自研协议实现（方案 B） |
| --- | --- | --- |
| 传输与协议覆盖 | 随官方二进制覆盖 svn://、svn+ssh://、http(s)://、file:// 全部访问方式 | Rust 生态 svn crate（0.1.17，Apache-2.0）**仅覆盖 svn:// 与 svn+ssh://（ra_svn）**，工作副本管理与 HTTP(S) 均不在其范围 |
| 工作副本管理 | 官方实现，含 wc.db、pristine 存储与 WC 格式迁移 | 必须自研：wc.db（SQLite）、pristine 存储、WC 格式协商（1.15 刚引入多 WC 格式支持） |
| 传输效率 | 内置 svndiff0/1 delta | 需自行实现 delta 编码，否则退化为全量传输 |
| 功能覆盖 | status / diff / log / commit / merge / revert / resolve / lock / props / externals 全部具备 | 逐项自研，merge 与 mergeinfo 复杂度最高，属长期投入 |
| 认证 | SASL / CRAM-MD5 / GSSAPI、凭据缓存、SSH 隧道均由官方处理 | ra_svn 需自行接 SASL；Kerberos / GSSAPI 基本无望 |
| 跨平台分发 | 需随包分发三平台二进制（Subversion 为 Apache-2.0，允许再分发） | 纯 Rust，无二进制分发负担 |
| 工期量级 | 封装与 XML 解析，周级 | 完整实现以月计，且需长期跟进协议与 WC 格式演进 |
| 性能上限 | status 为全量扫描，大工作副本偏慢（需后台化 + 去抖） | 可做增量状态与元数据缓存，上限更高 |
| Agent 友好度 | **高**：svn 命令是模型的通用知识，可直接作为终端工具调用 | 低：需自建工具 schema 并额外训练模型 |
| 正确性风险 | 低：官方实现，跨平台行为一致 | 高：wire format、认证、delta、冲突任一处出错代价高 |
| 可逆性 | 高：封装在插件的 SvnBackend 抽象之后，V2 可替换为原生实现而 UI 不变 | — |

**定案：V1 采用方案 A（命令行封装），并内置官方 svn 二进制**

理由：在 3–5 人、零既有资产的团队前提下（OQ-5），SVN 协议自研的投入无法与本产品的差异化能力（Agent 协同、远程开发）竞争；而现有 Rust 生态的 svn crate 明确不覆盖工作副本管理与 HTTP(S) 传输，落地成本远高于封装官方 CLI。官方实现同时覆盖全部访问方式、全部功能与全部边界情况。

**关键配套约定**

1. **输出解析只用 XML**：status / info / log / diff 一律使用 --xml，禁止解析人类可读输出（本地化文本会破坏解析）。
2. **二进制依赖策略**：优先探测系统 svn，缺失时引导安装；若要求开箱即用，则内置固定版本的预编译二进制。**注意 Apache 官方仅发布源码，二进制来自第三方**，需固定来源、版本与校验值，随附 Apache-2.0 的 LICENSE 与 NOTICE，并纳入 FR-B8 的签名体系。
3. **版本基线**：客户端兼容 SVN 1.8+；服务端 1.15 引入的 pristineless 与多 WC 格式由官方 svn 客户端处理，Lodestar 不感知这些格式差异。
4. **状态刷新**：后台执行 + 去抖 + 文件系统事件触发，避免阻塞 UI（呼应 FR-D1 / FR-D4）。
5. **后端抽象**：插件内定义 SvnBackend 抽象（status / diff / log / commit / update / revert / resolve 等），CLI 只是其中一个后端实现；V2 若引入原生实现，只替换后端，UI 与 Agent 工具层不变。
6. **V1 最小功能集**：checkout / update / status / diff / log / commit / revert / resolve / info / ls / add / delete / move。**merge 与 externals 移入 V2**（merge 复杂度高，其冲突三向视图可复用 FR-D3 的 diff 引擎）。
7. **Agent 集成**：SVN 操作同时以结构化工具与终端命令两种形式暴露，agent 可直接执行 svn 命令并解析 XML 结果。

### 4.5 E. 调试

| FR | 需求陈述 | 验收口径 |
| --- | --- | --- |
| FR-E1 | DAP 客户端（Server 侧） | 至少支持 launch / attach、断点、栈帧、作用域、变量 |
| FR-E2 | 调试器适配：LLDB、GDB / JDB、Python、Node 等 | 以插件形式提供；核心内置通用 DAP 客户端 |
| FR-E3 | 调试视图：断点、调用栈、变量、线程 | 断点状态实时同步到编辑器行号槽 |
| FR-E4 | Agent 调试衔接：读取栈帧 / 变量 + 受控求值 | 求值仅允许白名单目标；越权请求被拒并审计 |
| FR-E5 | 调试会话 ↔ Agent 上下文关联 | agent 可引用"当前调试会话"作为上下文源；人工可随时接管 |

**约束**

- 调试事件流需可被 agent 订阅（而非轮询）。
- 受控求值白名单需定义"可求值目标"（如调用项目内测试函数、读取局部变量），明确禁止任意表达式执行与内存写入。

### 4.6 F. Agent 体系

#### F.1 Provider 抽象层

| FR | 需求陈述 | 验收口径 |
| --- | --- | --- |
| FR-F1 | 统一语义中间层：消息、内容块、工具调用、推理内容、用量、流事件 | 所有 provider 映射到同一组类型；上层无 provider 分支代码 |
| FR-F2 | 适配器：OpenAI 兼容、Anthropic 原生、Gemini 原生、本地 OpenAI 兼容端点 | 四类适配器通过同一一致性测试套件 |
| FR-F3 | 能力协商与降级：工具调用、视觉、推理内容、缓存、系统提示 | 不支持的特性被显式降级并在 UI 提示，不静默丢失 |
| FR-F4 | 凭据与出网：远端 keyring 加密隔离；无出网时客户端代理 | 密钥不出现在日志 / 配置文件 / 崩溃转储；断网场景有明确降级路径 |

**统一语义层的必备差异点（不可回避）**

- **推理内容**：部分厂商返回 reasoning / thinking 字段，部分不返回 → 需保留原始块而非丢弃。
- **工具调用**：并行调用、部分失败、工具结果回填格式各家不同 → 统一为有序 tool_call / tool_result 序列。
- **流式**：SSE 事件名与增量块结构不同 → 统一为 stream_delta 事件族。
- **多模态**：图片 / 音视频的 part 类型与大小限制不同 → 统一 part 抽象 + provider 级约束校验。
- **用量与计费**：字段名与含义不同 → 统一 usage 结构，保留原始字段供对账。

**预置 provider 清单（OQ-6）**

| 类别 | provider | 接入方式 |
| --- | --- | --- |
| 国内一等公民 | DeepSeek、Qwen（通义）、GLM（智谱）、Kimi（月之暗面）、MiniMax、豆包 | 优先原生适配，不满足则走 OpenAI 兼容层 |
| 国际 | OpenAI、Anthropic | 原生适配 |
| 本地 | Ollama、vLLM、LM Studio 等 OpenAI 兼容端点 | OpenAI 兼容层；配合 D14 的客户端代理回退 |

"预置"指开箱即用：凭据在首次使用时按需录入系统 keyring，而非打包时内置。代码允许出端（OQ-8），但遥测数据仅留在本地。

#### F.2 Agent 运行时与权限

| FR | 需求陈述 | 验收口径 |
| --- | --- | --- |
| FR-F5 | Agent 运行时：工具注册、调用循环、取消与超时、角色切换 | 单次任务可被用户随时中止；角色切换不丢工具与权限上下文 |
| FR-F6 | 统一权限模型：能力 × 作用域，不按角色分级 | 顾问与执行模式的可执行操作集合完全一致，差异仅在结果落地方式 |
| FR-F7 | 顾问模式：产出建议与补丁，由人工确认后落地 | 顾问可实际运行命令验证建议；结果默认不自动写入 |
| FR-F8 | 执行模式：产出即落地（高危操作仍需审批） | 与 FR-F7 共用同一套工具与权限实现，不做两套 |
| FR-F9 | 审批与审计：人工确认、审计流水 | 审计记录含：主体、角色、动作、参数、结果、耗时 |
| FR-F10 | Supervisor + 专家 Agent 池，按角色派发 | supervisor 唯一裁决任务归属、角色选择、预算与冲突 |
| FR-F11 | 任务模型与流转协议（类型化交接）；任务信封携带角色与模型绑定 | A 的产物可被 B 结构化消费，不靠自然语言转述；信封记录本次使用的角色与模型 |
| FR-F12 | 上下文预算管理与共享黑板（按角色分账） | 超预算时 supervisor 主动裁剪并记录，而非静默截断；预算按角色独立核算 |
| FR-F13 | Agent 驱动 IDE UI 做端到端验收 | agent 可无头渲染 UI、读元素树、脚本化输入并断言 |
| FR-F14 | Agent 会话持久化与恢复 | Server 重启后任务状态可恢复或明确标记为已中断 |
| FR-F15 | 命令执行采用黑名单制：黑名单之外、权限允许的命令均可执行 | 黑名单命中即拒绝并审计；未命中不额外拦截 |
| FR-F16 | 首次出现的新命令模式需一次性确认（可永久放行或拒绝） | 用户拒绝后该模式记入拒绝列表，不再自动执行 |

**命令权限模型（v0.2 修订）**

D16 修订为黑名单制，带来三个必须同时落地的设计点：

1. **黑名单按"命令族"实现，而非逐条枚举具体命令**，默认覆盖高危类别：
   - 磁盘与文件系统破坏：rm -rf /、mkfs、dd of=/dev/*、chmod -R 777 /
   - 系统级操作：shutdown、reboot、systemctl stop，以及写入 /etc、/usr、/bin、/System 等系统目录
   - 提权与账号：sudo、su、修改 /etc/passwd、修改 SSH authorized_keys
   - 供应链与外发：curl | sh、从非官方源安装依赖、向外推送代码或密钥
   - 不可逆的仓库操作：对受保护分支 force push、丢弃未提交改动的 reset --hard（可按策略放行）
2. **黑名单是 fail-open 的**，因此审批与审计成为主控手段（D22）：是否影响仓库历史、是否越界写工作区外、是否不可逆，三类动作单独触发审批提示。
3. **学习式确认（FR-F16）**：首次出现的命令模式先问一次，用户可永久放行或永久拒绝。既不违背黑名单制，也避免每次重复确认。

**"顾问模式"的语义重定义**

原设计中"顾问"意味着更低的命令权限。修订后顾问与干活模型同权限，差别只在**结果是否自动落地**：顾问产出建议与补丁供人工采纳，干活模型直接落地。因此不再需要维护两套工具实现或两套权限配置，只在"落地动作"这一步分叉。

**受控求值不受本修订影响**：D15 的调试求值白名单是 DAP 层面的能力边界，与命令执行无关，仍然保留。

#### F.3 多 Agent 协同

~~~mermaid
flowchart LR
    U["用户意图 / 审批"] --> S["Supervisor<br/>唯一裁决者"]
    S -->|"designer · 模型 M1"| D["变更计划"]
    S -->|"implementer · 模型 M2"| I["落地补丁"]
    S -->|"diagnoser · 模型 M3"| G["缺陷报告"]
    S -->|"fixer · 模型 M4"| X["修复补丁"]
    S -->|"reviewer · 模型 M5"| R["评审结论"]
    D -->|"结构化变更计划"| I
    G -->|"结构化缺陷报告"| X
    I --> BB["共享黑板 / 产物库"]
    X --> BB
    BB --> R
    R --> S
    S --> OUT["用户 / 落地"]
~~~

- **任务信封（Task Envelope）**：意图、输入引用、约束、预算（token / 时间 / 费用）、产出类型、验收标准、失败回退策略。
- **交接协议**：上下游以结构化产物交换（符号地图、补丁、测试报告、缺陷列表），禁止仅用自然语言摘要转述。
- **冲突裁决**：同一文件被多 agent 写入时，由 supervisor 串行化 + 冲突检测；无法自动合并则升级人工。
- **预算**：每个任务有独立预算上限，supervisor 负责分配与回收，超限降级或终止。

#### F.4 角色与模型路由

**预置角色**

| 角色 | 职责 | 典型产出 | 模型档位建议 |
| --- | --- | --- | --- |
| designer | 需求澄清与设计方案 | 变更计划（文件 / 符号 / 签名 / 影响面 / 验收标准） | 强推理、长上下文 |
| implementer | 按方案落地代码 | 补丁 + 变更说明 | 强编码、工具调用可靠 |
| diagnoser | 排查问题、定位根因 | 缺陷报告（复现步骤 / 证据 / 根因假设） | 强推理 + 可读调试会话 |
| fixer | 执行修复 | 补丁 + 回归验证结果 | 强编码 |
| reviewer | 审查产出 | 评审结论（缺陷清单 / 通过 / 打回） | 强推理、可读 diff |

角色可由插件注册扩展（如 security-auditor、perf-profiler、doc-writer），预置五类不是白名单。

**模型绑定覆盖链（D26）**

| 层级 | 作用 | 优先级 |
| --- | --- | --- |
| 全局默认 | 用户级默认模型 | 最低 |
| 项目覆盖 | 仓库级配置文件中的模型覆盖 | 覆盖全局 |
| 角色绑定 | 角色注册表内为每个角色指定模型 | 覆盖项目 |
| 任务级临时覆盖 | 本次任务或本次调用显式指定 | 最高 |

未命中则回退全局默认。角色未绑定模型时，继承发起该角色的 agent 当前模型（对标 OpenCode 的继承语义）。

**角色与权限正交（D25）**

角色只决定"做什么、用哪个模型"，不决定"能做什么"；权限仍由 D16 的统一能力模型裁决。这是刻意偏离 OpenCode 的"角色携带 permission"设计——理由见 3.8 对照表。

**角色切换的两种形态**

| 形态 | 上下文 | 适用 | 代价 |
| --- | --- | --- | --- |
| 同 agent 分阶段切换（默认） | 连续，上下文不丢 | 顺序型流程（design → implement → review） | 模型差异造成的意图损耗，靠结构化交接契约补偿 |
| 派生独立 agent 实例 | 隔离，互不可见 | 需并行或强隔离（diagnose 与 implement 并行） | 成本更高，上下文需重新喂入 |

**配对角色的交接契约**

designer → implementer、diagnoser → fixer 是两组配对角色，必须以结构化契约交接，否则跨模型意图会失真：

- **变更计划**（designer → implementer）：涉及文件与符号清单、函数签名与类型、影响面与依赖、执行顺序、验收标准、明确不做的事。
- **缺陷报告**（diagnoser → fixer）：复现步骤、证据（栈帧 / 日志 / 断言）、根因假设与置信度、候选修复点、回归风险。

契约是结构化数据而非散文。supervisor 负责校验完整性，字段缺失即打回，不允许"补全式"猜测。

**review 的上下文边界**

reviewer 默认只接收：需求描述、设计方案、待审 diff、相关验收标准；不接收执行者的自辩与过程叙述。模型是否与实现者相同由用户配置（D27 不做强制），系统在绑定相同时给出一次软提示。

**成本与失败降级**

- 每个角色独立预算（token / 时间 / 费用），并支持单次调用步数上限（对标 OpenCode 的 steps）。
- 一次任务不必启用全部角色；supervisor 按任务类型只启用必要角色，未启用的角色不消耗预算。
- 角色绑定的模型不可用（配额耗尽 / 限流 / 下线）时按链回退：角色备用模型 → 项目级覆盖 → 全局默认；全部失败则该阶段挂起并上报，**不静默换用弱模型**。

| FR | 需求陈述 | 验收口径 |
| --- | --- | --- |
| FR-F17 | 角色注册表：预置五类角色 + 插件可注册新角色 | 新增角色无需改内核；角色定义含描述、职责提示词、默认模型、参数、适用任务类型 |
| FR-F18 | 角色可绑定任意 provider 的任意模型 | 绑定值为 provider/model-id，与 FR-F2 适配器兼容 |
| FR-F19 | 模型绑定四级覆盖链：全局 → 项目 → 角色 → 任务级 | 后者覆盖前者；未命中回退全局默认 |
| FR-F20 | 角色-模型能力匹配校验 | 角色所需能力（工具调用 / 长上下文 / 视觉 / diff 读取）与模型能力比对，不匹配时警告并允许继续 |
| FR-F21 | 角色切换两种形态：同 agent 分阶段换模型（默认）/ 派生独立实例 | 默认路径上下文连续；派生实例可并行且上下文隔离 |
| FR-F22 | 配对角色结构化交接契约（变更计划 / 缺陷报告） | 契约字段缺失时 supervisor 打回，不允许散文式转述 |
| FR-F23 | review 上下文边界 | reviewer 仅见需求、方案、diff、验收标准；不见执行者自辩 |
| FR-F24 | 角色级预算与步数上限 | 每角色独立核算；supervisor 只启用必要角色 |
| FR-F25 | 角色模型不可用时的回退链 | 角色备用模型 → 项目覆盖 → 全局默认；全失败则挂起上报 |
| FR-F26 | review 与 implement 同模型时的一次性软提示 | 仅提示不阻断，用户可永久忽略 |
| FR-F27 | 溯源：每次 Agent 改动可追溯到提示、模型、工具调用与角色（OQ-12） | 溯源记录随变更持久化并可回放；可信度标记为可选呈现 |
| FR-F28 | 项目级 AI 指令文件：AGENTS.md 类约定 + .lodestar/ 目录（D31） | 指令文件按目录层级叠加注入；优先级可配置；.lodestar/ 可承载角色定义、局部工具与 MCP 配置 |
| FR-F29 | MCP 接入：托管 MCP server 进程 + 工具目录（D32） | Server 进程由 lodestard 拉起与监管；暴露的工具按能力模型授权；不实现 resources / prompts / sampling |
| FR-F30 | 指令文件文件名兼容：AGENTS.md 为主 + 可配置额外文件名列表（D45） | 配置项可声明额外文件名（如 CLAUDE.md）；多个文件按固定优先级合并，优先级可配 |
| FR-F31 | MCP server 信任模型：不做内置清单，用户自配 + 签名校验 + 能力声明（D46） | 官方不背书任何第三方 server；未通过签名校验的默认不启用；启用前必须声明所需能力 |

#### F.5 项目级上下文与外部工具

**项目级 AI 指令文件（D31）**

- **约定**：仓库根或任意子目录可放置 AGENTS.md（文件名可配置），内容为 Markdown，自然语言描述项目约定、架构、构建命令与代码风格。
- **文件名兼容（D45 / FR-F30）**：主文件名为 AGENTS.md；用户可在配置中声明额外文件名列表（如 CLAUDE.md、.cursorrules），命中时一并读取。多文件按固定优先级合并（AGENTS.md 优先），优先级可配。
- **注入**：按当前文件路径由近及远叠加进 system prompt，层级越近权重越高；用户可在配置中覆盖或整体关闭。
- **.lodestar/ 目录**：项目内可放角色定义（.lodestar/agents/*.md）、局部 MCP 配置（.lodestar/mcp.json）、项目级设置（.lodestar/settings.json）。
- **安全**：指令文件属于仓库内容，注入前须经与用户输入相同的过滤；其本身不携带任何能力授权（FR-F28 / FR-B3）。

**MCP 接入（D32）**

- **形态**：lodestard 负责拉起、监管、重启 MCP server 进程，通过 stdio 与其通信，并把 server 暴露的工具注册进工具目录。
- **权限**：MCP 工具不自动获得能力，按能力模型逐项授权（FR-F29 / FR-B3）；每个 server 需声明其请求的能力。
- **范围**：V1 只实现 tools 能力；resources / prompts / sampling 不做。
- **信任（D46 / FR-F31）**：官方不维护内置推荐清单，也不为任何第三方 server 背书。MCP server 等同第三方插件，须通过签名校验并显式声明所需能力；未签名或未声明能力的 server 默认不启用。

### 4.7 G. 远程与传输

| FR | 需求陈述 | 验收口径 |
| --- | --- | --- |
| FR-G1 | SSH 客户端：密钥、密码、agent 转发、known_hosts、跳板机 | 主机密钥变更时拒绝连接并给出明确提示 |
| FR-G2 | 单连接多路复用（PTY / SFTP / 转发 / 控制面） | 打开 4 类通道不产生额外握手 |
| FR-G3 | 终端：本地与远端 PTY，Windows 用 ConPTY | 交互式程序（TUI、vim、top）可用；退格 / 宽字符 / 颜色正确 |
| FR-G4 | 端口转发：本地 / 远端双向 | 可用于调试器连接本地客户端（DAP 场景常见） |
| FR-G5 | 凭据管理：SSH 密钥、密码、令牌的安全存储与使用 | 不落明文；可按主机隔离 |
| FR-G6 | 远程工作区：Server 在远端，客户端仅视图 | 与本地模式功能对齐（除本地专属能力） |
| FR-G7 | 非 Agent 的远程开发（纯人工路径） | 关闭 Agent 后，远程开发体验不降级 |
| FR-G8 | 断线重连与会话保持 | 弱网 / 切网场景下会话不中断，重连后可继续 |
| FR-G9 | SFTP：浏览、上传、下载、目录同步 | 大文件传输可取消、可续传 |
| FR-G10 | SCP / 批量传输 | 支持批量与排除规则 |
| FR-G11 | 传输可靠性：校验、失败重试、幂等 | 传输失败不产生半截文件 |
| FR-G13 | tmux 集成：会话创建 / 附着 / 列表 / 窗口管理（OQ-10） | 会话由 Server 侧维护，客户端断线不杀会话 |
| FR-G14 | GPU 图形协议支持（kitty graphics 协议，OQ-10） | 终端内可渲染图片与图形，供 Agent 输出可视化使用 |

**约束**

- D21（v0.2）确认 V1 不支持 FTP，传输能力仅 SFTP / SCP。若后续出现嵌入式固件升级等硬需求，以受限插件形式单独提供，不进入核心默认路径。
- tmux 与 GPU 图形协议属终端内核增强（OQ-10）：tmux 会话由 Server 侧维护以支持断线保持；GPU 图形协议仅影响终端渲染层，不改远端协议。
- 远程场景下 Agent 与人类操作共享同一套权限体系与审计流水。

## 5. 非功能需求

### 5.1 性能（NFR-P）

| 编号 | 指标 | 目标 | 测量口径 |
| --- | --- | --- | --- |
| NFR-P1 | 冷启动 | <1.5s | 进程启动 → 首个可交互帧（本地空工作区） |
| NFR-P2 | 大文件渲染 | 10 万行稳定 60fps | 连续滚动，无掉帧尖峰 |
| NFR-P3 | 空闲内存 | <600MB | 打开 3 目录 / 20 万行代码后稳态 |
| NFR-P4 | SSH 建连 | <2s | 点击连接 → 可交互 |
| NFR-P5 | 键入延迟 | P95 <16ms | 输入到字符呈现（含高亮） |
| NFR-P6 | LSP 跳转 | P95 <300ms | 本地 Server，缓存命中 |
| NFR-P7 | Agent 首 token | <2s（不含模型排队） | 从提交到首个流式增量 |
| NFR-P8 | 大仓状态刷新 | <3s（后台） | 10 万文件仓库 |
| NFR-P9 | 插件冷加载 | L3 <500ms，L2 <100ms | 单独测量，区分编译与加载 |
| NFR-P10 | 角色切换开销 | 额外延迟 <1s（不含模型首 token） | 切换只重放结构化契约与滚动摘要，不重放全量上下文 |
| NFR-P11 | 全文搜索响应 | 自研索引命中 P95 <200ms；ripgrep 回退路径在 10 万行仓库 <1s | 两条路径分别测量 |

性能目标必须固化在 CI 基准中，否则会在迭代中无声退化。

### 5.2 安全（NFR-S）

- 插件沙箱：L2 / L3 插件默认无文件系统写、无网络、无子进程；权限按需授予。
- 凭据：仅存于系统 keychain（macOS Keychain / Windows Credential Manager / Linux Secret Service），无 keyring 时降级为用户口令派生的加密文件。
- 审计：Agent 工具调用、权限授予、终端命令、文件写入全部留痕，可导出。
- 供应链：插件与 Server 二进制需签名；更新通道校验签名。
- Agent 权限：统一能力模型，不按模式分级；fs.write / proc.exec 等能力需显式授予。
- 命令黑名单：默认拦截破坏性命令族（磁盘、系统目录、提权、外发、不可逆仓库操作），命中即拒绝并审计。
- 远程：SSH 主机密钥强校验；禁止静默降级到明文。
- MCP server 与第三方插件同级：需签名或来自受信来源，其请求的能力逐项授权，默认不启用。
- 项目级指令文件（AGENTS.md 类）视为仓库内容，注入前须经与用户输入相同的过滤，且不携带任何能力授权。
- 自动更新包必须签名校验；更新通道需支持回滚到上一版本。

### 5.3 可靠性（NFR-R）

- Server 崩溃后重启，工作区文件不得丢失（所有写入走原子替换）。
- 插件崩溃隔离；语言服务器崩溃自动重启；终端断连不影响编辑器。
- 传输失败不留半成品文件（临时文件 + 原子 rename）。
- Agent 任务中断后可恢复或明确标记中断。

### 5.4 兼容性（NFR-C）

- 平台矩阵：见第 6 章里程碑出口标准。
- Provider 兼容：四类适配器 + 一致性测试套件 + 真实模型回归清单。
- 协议兼容：LSP / DAP 版本协商；插件 API 兼容窗口。

### 5.5 可观测性（NFR-O）

- 每个 IDE 操作可追溯到 Server 侧调用链；Agent 任务可回放完整步骤。
- 性能探针按路径采集；本地可查看，不强制上传。

---

## 6. 里程碑与出口标准

不含人月估算（团队规模未知，见 OQ-5）；以"出口标准"定义可交付性。

| 里程碑 | 主题 | 关键交付物 | 出口标准（可测） |
| --- | --- | --- | --- |
| M0 | 架构地基 | Rust workspace、rune 适配层接入（上游 dev.N 快照）、UI 抽象层、lodestard 无头进程、协议 v1、三层插件运行时骨架、CI 基线 + 上游兼容性检查 | 桌面壳可启动并连接 Server；三层插件各跑通一个示例插件；协议帧可互通 |
| M1 | 编辑器内核与交互骨架 | 文本模型、语法高亮、视口虚拟化、IME、多光标、文件树、插件加载器、命令注册表与命令面板、键位映射、AccessKit 通道、英文 + 简中资源表 | NFR-P1 / P2 / P3 / P5 全部达标；100MB 文件打开 <2s；读屏软件可遍历核心交互元素 |
| M2 | 开发基础能力 | LSP 客户端、Git 面板与操作、本地终端、Markdown 渲染与预览、全局搜索（全文检索 + workspace symbol）、三级配置体系 | NFR-P6 / P11 达标；LSP 跳转可用；搜索结果可定位到行列；Git 提交 / 差异可用；Markdown 预览与主流编辑器一致 |
| M3 | 远程化 | SSH 客户端、单连接多路复用、SFTP、端口转发、断线重连 | NFR-P4 达标；4 类通道复用单连接；断网重连后无数据丢失 |
| M4 | Agent 基础 | Provider 统一层与四类适配器、工具注册、统一权限模型、命令黑名单、落地方式（建议 / 直落）、审批与审计、角色注册表与模型绑定、项目级指令文件、MCP 托管与工具目录 | 同一套 prompt 在四类 provider 上一致性用例通过；顾问模式能读文件并跑测试命令；五类角色可分别绑定不同模型并跑通一次完整链路；MCP server 可被拉起、授权并被 agent 调用 |
| M5 | 调试与多 Agent | DAP 客户端、调试器插件、Agent 调试衔接、Supervisor 与任务流转、角色化路由（配对交接契约、review 闭环）、Agent 驱动 UI 验收 | Agent 能基于断点与栈帧给出定位结论；design → implement → review 与 diagnose → fix 两条链路均可端到端跑通 |
| M6 | 移动端与生态 | iOS / Android 客户端、性能收口、插件 SDK 与开发文档、三个示例插件（L1 / L2 / L3）、分发与自动更新链路 | 两端可用；移动端弱网降级为只读不崩；插件可安装、签名、可卸载；自动更新可验签、原子安装并回滚 |

**依赖关系**：M4 依赖 M3（Agent 跑远端必须先有远端 Server 形态），M5 依赖 M4，M6 依赖 M3。建议 M0–M2 完成后立即启动 M3，把 Agent 作为差异化能力放在其后，避免"先做 Agent 再补基础设施"造成返工。

### 6.1 按团队规模的 V1 / V2 裁剪建议

OQ-5 已确认团队为 3–5 人、零既有代码资产。按此体量，第 6 章的 V1 集合仍然偏重：编辑器内核、SSH 客户端、SVN 客户端、Agent 体系与移动端客户端并行推进不可行，必须严格串行并做取舍。

| 能力 | V1 | V2 | 说明 |
| --- | --- | --- | --- |
| 桌面客户端（Win / Linux / macOS） | 全平台 | — | V1 核心交付物 |
| IDE Server（无头） | 完整 | — | 一切能力的前提 |
| 编辑器内核（文本模型 / 高亮 / 虚拟化 / IME） | 基础能力 | 高级编辑特性（宏、批量多光标、动画折叠等） | IME 与虚拟化是底线，不可裁 |
| 命令系统、命令面板、键位映射 | 完整 | 高级键位绑定与宏录制 | 插件生态的前提（D34） |
| 无障碍（AccessKit 通道） | 接入 | 更完整的语义标注与测试矩阵 | 上游已支持，早做成本低（D30） |
| 国际化 | 英文 + 简体中文 | 更多语言与 RTL | 渲染层已预留 bidi（D29） |
| 全局搜索 | 全文检索 + workspace symbol | 跨仓库索引、语义搜索 | 双路径设计（D33） |
| 三级配置体系 | 用户 / 项目 / 工作区 | 组织级策略下发 | 与 OQ-7 一致（D36） |
| 项目级指令文件 + MCP 托管 | 完整 | 完整 MCP client（resources / prompts / sampling） | Agent 生态入口（D31 / D32） |
| 插件 SDK + 三个示例插件 | 完整 | 插件市场与组织级签名分发 | 对冲 R13（D39） |
| 自动更新器 | 内置 | 多渠道灰度与差分包 | 与 OQ-4 可商业化预留衔接（D38） |
| 插件运行时 L1 / L2 | 完整 | — | 内部能力，必须有 |
| 插件运行时 L3（进程外二进制协议） | 最小实现 | 完整 SDK、插件市场、签名分发 | 生态是 V2 重点 |
| LSP（TS/JS、Python、Rust、Go） | 四语言 | 其他语言 | 新语言以插件扩展 |
| 调试 DAP | 通用客户端 + 四语言适配 | 更多调试器 | — |
| Git | 完整 | — | 核心只内置 Git |
| SVN 插件 | 命令行封装最小集（FR-D6） | merge / externals / 属性 / 分支等完整特性 | V1 路径已定案（4.4.1），原生实现列 V2 |
| 终端 | PTY + shell 集成 | tmux 深度集成、GPU 图形协议 | OQ-10 的两项若挤占主线即移入 V2 |
| SSH / 远程 | 单连接多路复用 | 跳板机矩阵、批量主机管理 | — |
| SFTP / SCP | 基础传输 | 目录同步差异合并 | — |
| Agent：provider 层 + 单 agent + 顾问模式 | 完整 | — | 差异化核心，优先级最高 |
| Agent：角色化模型路由 | 五类角色 + 手工绑定 | 自动路由、角色级成本优化 | D24–D27 |
| Agent：多 agent supervisor | 基础版（串行派发） | 并行调度、冲突自动合并 | R19 成本与并发风险 |
| Agent：调试衔接 | 完整 | 自动化回归闭环 | — |
| 移动端 iOS / Android | 瘦客户端（审阅、审批、查看 Agent 进展） | 本地编辑、本地 LSP | D03 / OQ-2 |
| HarmonyOS | 不做 | 独立立项 | OQ-2 |
| 企业 / 组织级策略下发 | 不做 | 完整 | OQ-7 |
| 可商业化签名与分发 | 接口预留 | 完整签名体系 | OQ-4 |

**推进顺序建议**（3–5 人）：M0 → M1 → M2 → M3 → M4 → M5 → M6 单线推进，里程碑内部可 2–3 人并行。Agent 相关（M4 / M5）排在基础能力之后，因为 Agent 依赖文件系统、终端、LSP、调试四类工具的稳定接口。

**进度告急时最该砍的三项**：① 终端 GPU 图形协议（FR-G14）——纯渲染增强；② SVN 插件的完整特性——保留最小可用集；③ L3 插件的完整 SDK 与市场——先用内部插件验证协议。

### 6.2 已落地的外部基线（v0.13）

**GitHub 与 crates.io**

| 项 | 值 |
| --- | --- |
| 组织 | lodestar-ide（id 367601858，创建于 2026-12-10T22:53:16Z） |
| 仓库 | https://github.com/lodestar-ide/lodestar（Public，默认分支 main） |
| crates.io 账号 | osenberg-x（登录名）/ lodestar（显示名），邮箱已验证 |
| crates.io 凭据 | publish-token 已创建（3 个月有效）；Trusted Publishing 待配置 |

**仓库文件基线**

| 路径 | 大小 | 说明 |
| --- | --- | --- |
| README.md | 4600 B | 产品定位、架构分层、仓库结构、标识符表、中英双语说明 |
| LICENSE | 11357 B | Apache-2.0 逐字原文（附录版权行填为 Copyright 2026 The Lodestar Authors） |
| NOTICE | 2737 B | 随包分发的第三方二进制归属（Subversion、ripgrep）与仅作依赖的组件清单 |
| .github/CODEOWNERS | 427 B | 全部条目指向 @lodestar-ide/maintainers |
| .github/workflows/ci.yml | 1066 B | fmt / clippy / test 三个 job，clippy 带 -D warnings |
| Cargo.toml | 266 B | workspace 根清单（resolver 3、edition 2024、workspace lints） |
| Cargo.lock | 157 B | 锁定 workspace 依赖（当前无外部依赖） |
| rust-toolchain.toml | 66 B | 固定 stable 工具链 + rustfmt / clippy 组件 |
| crates/lodestar-core/Cargo.toml | 275 B | 首个 crate 清单 |
| crates/lodestar-core/src/lib.rs | 5521 B | 文档模型与字节偏移 ↔（行，UTF-16 列）映射，含 5 个单测 |
| vendor/licenses/Apache-2.0.txt | 11357 B | NOTICE 引用的逐字许可证原文 |
| vendor/licenses/ripgrep-LICENSE.txt | 2700 B | ripgrep 双许可（Unlicense OR MIT）全文 |

**分支保护（ruleset "protect main"，Active）**

| 项 | 配置 |
| --- | --- |
| 目标分支 | 默认分支（main），Include: Default |
| 强制 PR | 开启，必需审批数 = 1 |
| 失效审批 | 新提交时自动撤销旧审批 |
| 最近一次可审阅提交 | 要求针对最新推送的审批 |
| 会话解决 | 合并前必须解决所有讨论 |
| 生命周期 | 禁止创建 / 更新 / 删除目标分支，禁止 force push |
| 代码所有者评审 | 启用（require_code_owner_review = true）；CODEOWNERS 须指向公开可见且有 write 权限的团队 |
| 绕过列表 | osenberg-x（Users，Always allow）；其他成员不可绕过 |
| 状态检查 | 未启用（尚无 CI），待 M0 的 CI 工作流就绪后补上 |

**团队与代码所有权基线（v0.15）**

| 项 | 值 |
| --- | --- |
| 团队 | @lodestar-ide/maintainers（Closed 可见；成员 1 人 osenberg-x，角色 Maintain） |
| 仓库权限 | write（团队直接访问 lodestar-ide/lodestar） |
| CODEOWNERS | .github/CODEOWNERS，427 字节；条目为默认 `*`、`/.github/`、`/scripts/`，全部指向 @lodestar-ide/maintainers |
| 强制评审 | ruleset protect main 已启用 require_code_owner_review = true（API 已复核） |

**CODEOWNERS 有效性的三个前提（本次实测踩坑）**

GitHub 对 CODEOWNERS 的 owner 有硬性校验，缺一即在文件页显示 "This CODEOWNERS file contains errors"，且规则静默失效：

1. 团队必须存在；
2. 团队必须**公开可见**——Closed 可以、Secret 不行（本次即因建为 Secret 校验失败，改为 Closed 后错误消除）；
3. 团队必须对目标仓库有 **write** 权限（只读团队无法满足 Code Owners 评审）。

此外 CODEOWNERS 只能引用**团队**：引用个人账号无法触发"Require review from Code Owners"。

**CI 与状态检查基线（v0.16）**

| 项 | 值 |
| --- | --- |
| 工作流 | .github/workflows/ci.yml；push 与 PR 均触发；concurrency 按 ref 取消旧运行 |
| fmt | cargo fmt --all -- --check |
| clippy | cargo clippy --workspace --all-targets -- -D warnings |
| test | cargo test --workspace --all-features |
| 必需状态检查 | fmt / clippy / test（GitHub Actions，integration_id 15368），已作为 main 的合并门禁 |
| 运行结果 | 首次运行 48676037200 全部 success；README 更新触发的后续运行同样通过 |
| 本地复现 | 三条命令与 CI 完全一致，本地 rustc 1.99.0 + rustfmt + clippy 可直接验证 |

**待办**

1. **PR #1 已合并**（v0.14）：以管理员绕过方式 squash 合并（merge_commit c5ed3ef5bfa0，2026-12-10T23:31:46Z），LICENSE 的 SPDX 识别已由 NOASSERTION 变为 Apache-2.0，vendor/licenses/ 已进入 main。
2. ~~**建立组织团队**~~ → **已完成（v0.15）**：@lodestar-ide/maintainers 已建（Closed 可见、成员 osenberg-x、角色 Maintain、对仓库 write），CODEOWNERS 全部指向该团队且校验无错，ruleset 已启用 require_code_owner_review。
3. ~~**配置 crates.io Trusted Publishing**~~ → **暂缓（v0.17）**：项目尚无发布内容，暂不需要发布链路；待首个 crate 准备发布时再启用，届时须在 crates.io 登记 trusted publisher 并为 CI 增加 OIDC publish job，替代 3 个月过期的静态 token。
4. ~~**补 CI workflow**~~ → **已完成（v0.16）**：CI 三件套已落地并全部通过，ruleset 已将 fmt / clippy / test 设为必需状态检查。

---

## 7. 风险登记册

| 编号 | 风险 | 影响 | 概率 | 缓解措施 |
| --- | --- | --- | --- | --- |
| R1 | rune 为 pre-release、0 Release、上游不收 PR、迭代极快，破坏性变更频繁 | 高 | 高 | 不锁 rev 的代价是持续适配成本：rune 调用全部收敛在适配层（只依赖自有类型）、按 D23 定期升级上游快照、每次升级跑视觉回归与截图基线；建立"可替换渲染后端"接口边界；已知缺陷清单（Wayland 拖放 / 全局快捷键、Windows 预编译着色器、macOS 隐藏窗口 GPU 释放、iOS 软键盘）纳入验收 |
| R2 | 自研编辑器内核的工期与质量风险（文本模型、IME、虚拟化渲染都是深坑） | 高 | 中高 | 内核接口与实现分离，保留"接入成熟编辑器内核"的降级开关；分阶段交付（文本模型 → 高亮 → 输入 → 虚拟化）；IME 与虚拟化优先于高级编辑特性 |
| R3 | Rust 原生插件的 ABI 与版本耦合 | 中 | 高 | abi_stable 类版本化 ABI 层；工具链与 crate 版本统一矩阵；L1 插件随 IDE 主版本重编译 |
| R4 | WASM 边界调用开销与冷启动，误用于热路径 | 中 | 中 | 明确 L2 仅用于非热路径；批量接口；预热；调用频次监控与限流 |
| R5 | HarmonyOS 工作量被低估：PC 端与移动端是两套原生实现 | 高 | 高 | OQ-2 先定范围；建议移动端优先，PC 端评估复用或后置 |
| R6 | Provider 语义差异导致功能静默退化 | 高 | 高 | 能力协商 + 显式降级提示 + provider 一致性测试套件 + 真实模型回归清单 |
| R7 | 远端服务器无 provider 出网（内网 / VPC） | 高 | 高 | 客户端代理回退（D14）；支持自建网关与本地推理端点 |
| R8 | Agent 越权或执行破坏性操作 | 高 | 中 | 统一权限模型 + 命令黑名单 + 分级审批 + 审计 + 受控求值白名单 + 可随时中止 |
| R9 | 密钥落在远端机器 | 高 | 中 | keyring 加密隔离 + 可选"客户端保管密钥"模式 + 审计 |
| R10 | 远程延迟使 IDE 体验劣化 | 中高 | 中高 | 本地优先缓存、乐观 UI、只读降级、后台任务迁移到 Server |
| R11 | LSP 生态碎片化与版本差异 | 中 | 高 | 以 LSP 为主路径，框架专属能力走插件扩展；版本协商 |
| R12 | 移动端商店政策（后台限制、禁止下载执行代码） | 中 | 低 | 瘦客户端设计天然规避；不做动态代码加载 |
| R13 | 第三方插件生态冷启动，核心能力被误期待由插件提供 | 中 | 高 | 官方内置核心能力（编辑器 / Git / 终端 / 调试 / Agent），插件定位为增强 |
| R14 | 超大仓库与大文件导致卡顿 | 中 | 中 | 后台索引、增量 diff、虚拟化、分块加载、可降级 |
| R15 | 范围膨胀（多端 + 多语言 + 多 Agent + 远程） | 高 | 高 | 以里程碑出口标准裁剪；每个新增范围项须替换而非叠加 |
| R16 | 黑名单为 fail-open 设计，漏判即造成不可逆破坏 | 高 | 中 | 黑名单按命令族实现并配模糊匹配；D22 三类高危动作单独审批；FR-F16 学习式确认形成用户侧拒绝列表；命中与拒绝全部审计；提供工作区快照与可回滚作为最后兜底 |
| R17 | 跟随上游导致 Lodestar 被动追赶，特性节奏受制于 rune | 中 | 中高 | 只在适配层之上做扩展，不修改 rune 内部；Lodestar 自有能力（编辑器内核、协议、Agent）不依赖 rune API；必要时保留替换渲染后端的接口边界 |
| R18 | 角色间上下文损耗：设计与落地分属不同模型，设计意图在交接中失真 | 高 | 中高 | 配对角色以结构化契约交接（FR-F22）；supervisor 校验契约完整性并打回；默认采用同 agent 分阶段切换以保持上下文连续 |
| R19 | 多角色带来成本与延迟放大（一次任务可能调用五个模型） | 中高 | 高 | 角色级预算与步数上限（FR-F24）；按任务类型只启用必要角色，未启用角色零开销；supervisor 可跳过 reviewer 或复用已有结论 |
| R20 | 角色与模型能力不匹配（把长上下文任务派给小模型等） | 中 | 中 | FR-F20 绑定时做能力校验并警告；预置角色表给出档位建议作为默认参考 |
| R21 | review 与 implement 使用同一模型导致自我确认偏差 | 中 | 中 | D27 不做强制约束，风险由用户承担；系统以 FR-F23 上下文隔离、FR-F26 软提示、reviewer 先出独立结论再回传实现者三项降低影响 |
| R22 | SVN 走 CLI 封装后的残余风险：第三方 svn 二进制的分发与签名合规、大工作副本 status 全量扫描偏慢、Windows 默认无 svn | 中 | 中高 | 内置固定版本二进制并随附 Apache-2.0 LICENSE / NOTICE，纳入 FR-B8 签名与校验体系；status 后台化 + 去抖 + 文件事件触发（FR-D6）；启动时探测并提供安装引导；SvnBackend 抽象保留 V2 原生实现替换点 |
| R23 | 团队规模与范围不匹配：3–5 人零基础同时自研编辑器内核、SSH、SVN 与完整 Agent 体系 | 高 | 高 | 按 6.1 裁剪表执行并单线推进；每个里程碑只保一条主链路；每周复盘范围，用 V2 项换 V1 进度 |
| R24 | 终端 tmux 集成与 GPU 图形协议属深水区，拖慢主线 | 中 | 中高 | 两项在 6.1 中标记为可裁剪；tmux 会话维护与 GPU 渲染分层实现，互不阻塞 |
| R25 | 可商业化预留不足，后期补签名与供应链体系的改造成本高于一开始就做 | 中 | 中 | V1 即建立签名接口与更新通道校验（FR-B8），但不建市场与组织策略，二者可独立推进 |
| R26 | MCP server 作为外部进程引入供应链与越权风险 | 中高 | 中 | 需签名或来自受信来源；能力逐项授权，默认不启用；进程由 lodestard 监管并可熔断；调用全量审计 |
| R27 | 项目级指令文件构成提示注入通道（仓库内容直接影响 Agent 行为） | 高 | 中 | 指令文件按仓库内容处理，注入前过滤；不携带能力授权；可在配置中关闭；审计记录注入来源与层级 |
| R28 | 全文检索索引与工作区实际状态不一致 | 中 | 中 | 自研索引 + ripgrep 回退双路径保底；结果标注新鲜度与来源；文件事件触发增量更新；必要时强制重建索引；两路均不可用时降级为目录遍历扫描 |
| R29 | 自动更新器的灰度与回滚执行复杂度 | 中 | 中 | 密钥托管在 CI，客户端只验签（D44）；灰度按渠道分批，单渠道可独立回滚；失败自动回滚到上一版本；支持禁用与手动检查 |
| R30 | 单写多读限制下的体验冲突（手机想审批，桌面却占着写权限） | 中 | 中高 | 写权限可显式交接并广播；只读客户端可发起审批请求与建议，写入由持有者代执行 |
| R31 | 第三方二进制依赖（svn、ripgrep）使分发与许可证合规负担上升 | 中 | 中高 | 统一二进制分发清单与 NOTICE 汇总；统一签名与校验流程；集中式版本锁定表，禁止各插件私自捆绑；两者许可均宽松（Apache-2.0 / MIT 类），可再分发 |
| R32 | 自研全文检索索引的质量与一致性风险：索引结果可能与 ripgrep 结果不一致，用户在不同路径下看到不同答案 | 中 | 中 | 两条路径并存（FR-C15）；质量回归集对同一批查询比对自研索引与 ripgrep 的命中差异；结果标注新鲜度与来源；文件事件驱动增量更新 + 节流，必要时强制重建索引 |
| R33 | 命名被抢占：crates.io 的 lodestar 精确名与 GitHub 的 lodestar 已被他人占用 | 中 | 中 | 统一使用 lodestar-* 前缀与 lodestar-ide 组织名（组织已创建）；crates.io 用户名空闲位 lodestar 无法由既有账号占用，需在 README 说明发布账号实际为 osenberg-x；README 与安装引导中明确区分同名的第三方 crate（语义源码索引工具），避免误装 |
| R35 | crates.io 用户名 lodestar 空闲位可能被他人抢占（邮箱与 publish token 已就绪，本风险仅剩用户名槽位） | 低 | 中 | crate 名全部带 lodestar- 前缀，登录名不可改不影响发布；README 说明发布账号实际为 osenberg-x；如必须占用该用户名需新建账号并自选 |
| R36 | 发布凭据过期或泄露：publish-token 仅 3 个月有效期，且 crates.io 只存哈希、值仅显示一次 | 中高 | 中 | 首选 Trusted Publishing（OIDC）取消长期凭据；过渡期把 token 注入 CI 环境变量而非仓库，并建立到期前轮换提醒；token 泄露时立即 Revoke 并重新生成，审计流水中标记该期间的发布事件 |
| R37 | 强制 1 个审批与"作者自审"冲突，导致仓库所有者无法合并自己的 PR | 高（v0.13 实际发生） | 低（v0.14 已缓解） | 已在 ruleset 绕过列表加入 osenberg-x（Always allow），所有者可自行合并；外部贡献者仍受 1 审批约束。团队成型后按实际人数调整审批数与绕过名单 |
| R38 | CODEOWNERS 指向个人账号，团队化后规则失效 | 中 | 中 | 组织建立 maintainers 团队后替换 CODEOWNERS 中的 @osenberg-x，并在 ruleset 启用 "Require review from Code Owners"；在此之前由仓库所有者本人承担评审 |
| R39 | CODEOWNERS 静默失效：团队为 Secret、只读权限或引用个人账号时，GitHub 仅在文件页提示 errors，规则不会真正拦截 PR | 中 | 中 | 团队保持 Closed 可见 + write 权限；CODEOWNERS 只引用团队；把"文件页无 errors 提示"纳入 CI 检查项，防止回归 |
| R40 | 状态检查与 job 名强耦合：必需检查的 context 必须与 GitHub Actions 的 job 名一致，重命名 job 会让门禁失效或卡住 PR | 中 | 中 | job 名集中定义并保持稳定；改动 job 名时同步更新 ruleset 的 required_status_checks；新增 crate 后确认 --workspace / --all-features 覆盖到位 |
| R34 | crates.io 用户名跨平台同名歧义：账号名 lodestar 与他人 GitHub 账号 lodestar 冲突，cargo owner 等命令需消歧前缀 | 中 | 中 | 按 D50 统一使用 cratesio: 前缀；发布脚本与协作者流程固化该写法；必要时在发布文档中给出 cargo owner --add 的完整示例与报错解释 |

---

## 8. 待确认问题

截至 v0.6，19 项全部收口（v0.4 关闭 15 项，v0.6 关闭 OQ-16–OQ-19）。下表保留问题原文与结论，便于回溯。

| 编号 | 问题 | 影响面 | 结论 |
| --- | --- | --- | --- |
| OQ-1 | FTP 的真实使用场景是什么？ | — | **V1 不支持 FTP**，仅 SFTP / SCP；后续如有硬需求以受限插件补充 |
| OQ-2 | HarmonyOS PC 端是否纳入 V1？ | A.2、M6 | **移动端与 PC 端均不纳入 V1**，V1 移动端仅 iOS / Android |
| OQ-3 | SVN 插件由谁提供？ | D.5、4.4.1 | **第一方自研 + V1 命令行封装定案**；最小功能集见 FR-D6，merge / externals 入 V2 |
| OQ-4 | 是否商业化？ | 依赖许可证、插件签名、供应链安全 | **商业化未定，按可商业化预留**签名与供应链接口，完整体系入 V2 |
| OQ-5 | 团队规模与既有代码资产？ | 全部里程碑排期 | **3–5 人、Rust 熟手、零既有资产**；按 6.1 裁剪表执行 |
| OQ-6 | Provider 优先级与默认模型？ | F.1–F.4 | **国内 provider 一等公民预置** + OpenAI / Anthropic + 本地 OpenAI 兼容端点 |
| OQ-7 | 是否需要企业 / 组织级策略？ | F.6、F.9、G.5 | **V1 不需要**，全部本地配置；策略下发接口预留 |
| OQ-8 | 遥测与隐私策略？ | F.4、NFR-O | **代码可出端；遥测仅本地，不上传** |
| OQ-9 | 首期支持哪些语言？ | C.4、E.2 | **TS/JS、Python、Rust、Go**（见 4.3.1） |
| OQ-10 | 终端特性需求？ | G.3 | **PTY + shell 集成 + tmux + GPU 图形协议**；不含录制回放；tmux 与 GPU 可裁剪入 V2 |
| OQ-11 | Agent 默认落地策略？ | F.7、F.8 | **默认产出建议待确认**，不自动落地 |
| OQ-12 | 可信度标记与溯源？ | F.9、F.14 | **必须溯源**；可信度标记可选 |
| OQ-13 | opencode-rune 复用边界？ | 3.8、D20 | **仅作参照 + MIT 代码级复用**，不形成运行期依赖 |
| OQ-14 | 角色默认模型绑定？ | F.4、D26 | **静态档位建议 + 手工绑定**，不做自动路由 |
| OQ-15 | 角色切换上下文传递？ | F.21、FR-F22 | **结构化契约 + 滚动摘要** |
| OQ-16 | 自动更新的发布通道与签名密钥如何托管？灰度策略？ | FR-A13、A14、R29 | **已结论（D44）**：密钥托管在 CI，客户端只验签；灰度按渠道分批 |
| OQ-17 | 指令文件是否需兼容其他工具既有约定（CLAUDE.md、.cursorrules 等）？ | FR-F28、F30 | **已结论（D45）**：AGENTS.md 为主 + 可配置额外文件名列表 |
| OQ-18 | MCP server 的来源信任与可见性如何管理（是否内置推荐清单）？ | FR-F29、F31、R26 | **已结论（D46）**：不做内置清单，用户自配 + 签名校验 + 能力声明 |
| OQ-19 | 全文检索是否必须纯内置，还是接受 ripgrep 外部依赖？ | FR-C13、C15、NFR-P11、R31、R32 | **已结论（D47，v0.7 修订）**：ripgrep 进程外 + 自研 trigram 索引双路径；自研索引优先，ripgrep 回退 |


---

## 9. 附录

### 附录 A：术语表

| 术语 | 含义 |
| --- | --- |
| 仓库基线 | GitHub 组织 lodestar-ide 与主仓库 lodestar-ide/lodestar 的固定配置（公开可见性、默认分支 main、ruleset protect main） |
| 逐字许可证原文 | 上游发布的许可证文件原文，不做任何措辞改动，以保证 SPDX 识别与法务引用准确 |
| --- | --- |
| IDE Server / lodestard | 无头 Rust 进程，承载全部业务能力 |
| 瘦客户端 | 仅渲染与采集输入的客户端（桌面 / 移动） |
| L1 / L2 / L3 插件 | 原生内嵌 / WASM 组件 / 进程外插件 |
| 能力（Capability） | (资源, 动作, 作用域) 三元组，插件权限单位 |
| 受控求值 | 仅允许白名单目标求值的调试操作 |
| 顾问模式 | 与执行模式同权限，但产出以建议形式落地、需人工确认的 Agent 工作模式 |
| 命令黑名单 | 默认拦截破坏性命令族的规则集合；黑名单之外且已获授权的命令均可执行 |
| Supervisor | 多 Agent 场景下唯一的任务裁决者 |
| 任务信封 | 描述目标、约束、预算、产出类型的结构化交接单元 |
| 共享黑板 | 多 Agent 间结构化产物交换的存储区 |
| 角色（Role） | 一组职责 + 提示词 + 可绑定模型的执行单元；预置五类，可由插件扩展 |
| 模型绑定 | 角色与具体 provider/model-id 的关联，可被全局 / 项目 / 角色 / 任务四级覆盖 |
| 配对角色 | 存在结构化交接关系的角色对：designer → implementer、diagnoser → fixer |
| V1 / V2 | V1 为 3–5 人团队可交付的裁剪集合，V2 承接被裁剪项（见 6.1） |
| 滚动摘要 | 角色切换时携带的上下文压缩形式，与结构化契约共同构成交接内容 |
| 单写多读 | 同一 Server 同时只允许一个可写客户端，其余只读旁观（D35 / FR-A12） |
| 项目级指令文件 | 随仓库分发的 Markdown 约定，用于向 Agent 注入项目上下文（D31 / FR-F28） |
| AccessKit | 跨平台无障碍桥接层，rune 已接入，Lodestar 复用（D30 / FR-A10） |
| cratesio: 前缀 | cargo owner 等命令中用于消歧 crates.io 账号名的前缀（D50） |
| 项目命名 | 中文名 **北辰**，英文名 **Lodestar**（v0.8 定名，v0.9 / v0.10 完成占用与可注册性核验）：客户端 lodestar、服务端 lodestard、项目级配置目录 .lodestar/、crate 前缀 lodestar-（事实根包 lodestar-core）、crates.io 账号 lodestar（owner 消歧前缀 cratesio:）、GitHub 组织 lodestar-ide |
| crate 命名 | 统一使用 `lodestar-*` 前缀，规避 crates.io 上的同名精确名 |

### 附录 B：参考资料

- rune 仓库与现状评估：<https://github.com/anomalyco/rune>
- opencode-rune（Rune 桌面端参考实现，MIT）：<https://github.com/anomalyco/opencode-rune>
- OpenCode (Rune) 架构拆解：<https://modernengineer.dev/en/library/opencode-rune-teardown>
- OpenCode Agents 文档（角色 / 模型 / 权限配置范式）：<https://opencode.ai/docs/en/agents>
- Rust dylib ABI 稳定性讨论：<http://internals.rust-lang.org/t/stability-of-dylibs-per-compiler-release/12648>
- 带版本校验的原生插件 ABI：<https://loadr.io/docs/plugins/native.html>
- WASI / Component Model：<https://devplaybook.cc/blog/webassembly-complete-guide-2026>
- 序列化性能基准（Cap'n Proto 等）：<https://naeemo.github.io/capnp/benchmarks.html>
- JSON-RPC 在 Agent 集群中的瓶颈分析：<https://moltbook.com/post/1a366c97-1f17-47c5-b7ca-5163d2a3c5c7>
- Zed 插件生态与安全 / 性能讨论：<https://github.com/zed-industries/zed/discussions/60927>
- Rust GUI 框架现状对比：<https://www.pistack.xyz/posts/2026-08-25-rust-gui-frameworks-egui-iced-slint-comparison>
- kitty 终端图形协议：<https://sw.kovidgoyal.net/kitty/graphics-protocol/>
- tmux 客户端协议与会话模型：<https://github.com/tmux/tmux/wiki/FAQ>
- Apache Subversion 1.15 发布说明（pristineless 与多 WC 格式）：<https://subversion.apache.org/docs/release-notes/1.15>
- Rust svn crate（仅 ra_svn，Apache-2.0）：<https://docs.rs/svn/latest/svn/>
- JetBrains RustRover 的 SVN 集成（CLI 路线先例）：<https://www.jetbrains.com/help/rust/2025.3/settings-version-control-subversion.html>

### 附录 C：变更记录

| 版本 | 日期 | 变更 |
| --- | --- | --- |
| v0.1 | 2026-12-10 | 首版。基于 19 条决策基线建立架构与功能需求骨架；第 8 章 12 项待确认 |
| v0.2 | 2026-12-10 | 修订 D08（不锁 rev，跟随上游 dev.N 快照 + 适配层 + 定期合并）、D16（命令权限改黑名单制，顾问与干活同权限）；新增 D20（opencode-rune 参照）、D21（V1 不支持 FTP）、D22（审批分级）、D23（合并节奏）；新增 3.8 参考实现节、FR-F15 / FR-F16、R16 / R17；关闭 OQ-1，修订 OQ-11，新增 OQ-13 |
| v0.3 | 2026-12-10 | 新增角色化模型路由体系：D24（角色化路由）、D25（角色与权限正交）、D26（四级模型绑定覆盖链）、D27（review 独立性不做强制约束）；新增 4.6 F.4 角色与模型路由节与 FR-F17–F26；3.8 补 OpenCode agents 对照表；更新 F.3 流程图、FR-F5 / F10 / F11 / F12、NFR-P10、M4 / M5 出口标准；新增 R18–R21、OQ-14 / OQ-15 |
| v0.4 | 2026-12-10 | 15 项待确认全部收口：新增 0.2 范围确认表；HarmonyOS 两端移出 V1（FR-A2 / A3、D03 / D19）；SVN 改第一方自研（FR-D5，新增 R22）；按可商业化预留签名与供应链（新增 R25）；新增 6.1 V1 / V2 裁剪表与推进顺序；新增 4.3.1 语言矩阵、F.1 预置 provider 清单、FR-G13（tmux）、FR-G14（GPU 图形协议）、FR-F27（溯源）；终端特性与语言范围按 OQ-10 / OQ-9 落地；新增 R23 / R24。<br>**补充定案**：新增 4.4.1「SVN 实现路径定案」，V1 采用命令行封装 + 内置官方 svn 二进制，方案 B（自研协议）推迟至 V2 并保留 SvnBackend 抽象替换点；新增 FR-D6（最小功能集）、FR-D7（仅 XML 解析）；R22 改写为 CLI 路线下的残余风险 |
| v0.5 | 2026-12-10 | 缺口收口：新增 0.3 缺口表（12 项确认 + 5 项自定）；新增 D28–D43（编辑器内核边界、国际化、无障碍、项目级指令、MCP、全局搜索、命令与键位、单写多读、配置体系、SVN 分发、自动更新、SDK 交付，及 protobuf / Provider 自研 / LSP-DAP 自研 / russh 四项自定决策）；新增 FR-A10–A13、FR-B10–B13、FR-C13–C14、FR-F28–F29、4.6 F.5 节、NFR-P11；新增 R26–R31、OQ-16–OQ-19；更新 M1 / M2 / M4 / M6 出口标准与 6.1 裁剪表 |
| v0.6 | 2026-12-11 | OQ-16～OQ-19 收口，19 项待确认全部关闭：新增 D44（更新签名与灰度）、D45（指令文件文件名兼容）、D46（MCP 信任模型）、D47（全文检索纯内置）；新增 FR-A14（更新签名与灰度）、FR-C15（纯内置检索）、FR-F30（文件名兼容）、FR-F31（MCP 信任）；全文检索改为自建 trigram 倒排索引并自研 .gitignore 语义，**移除 ripgrep 进程外路径**（3.7 选型、4.3 约束、NFR-P11 同步更新）；新增 R32（纯内置检索的实现与质量风险），R29 / R31 按结论修订；第 8 章 19 项全部标记已结论 |
| v0.7 | 2026-12-11 | 项目定名 **Strata**（客户端 strata / 服务端 stratad / 配置目录 .strata/，全文 NOVA → Strata）；全文检索由"纯内置"修订回 **ripgrep 进程外 + 自研 trigram 索引双路径**（D47、FR-C15、3.7 选型、4.3 约束、NFR-P11 同步）；R31 / R32 按新路径改写（分发链路含 svn + ripgrep 两个二进制；新增"两路结果一致性"风险）；OQ-19 结论同步修订；0.3 缺口表 G-17 同步标注 |
| v0.8 | 2026-12-11 | 项目定名改为 **北辰（Lodestar）**：中文名取《论语·为政》"譬如北辰，居其所而众星共之"之北辰——内核为枢、群星环拱，正合"一内核 + 多端多 Agent"的结构；英文名 Lodestar 取"引路之星"义，与"鸿蒙 / Harmony"同构为中文概念 + 英文单词；新增 1.5 命名与标识节与 D48；标识符统一为英文（客户端 lodestar / 服务端 lodestard / 配置目录 .lodestar/ / crate 前缀 lodestar-）；保留金声玉振 / Chorus、榫卯 / Tenon、格物 / Inquiry 三个备选；全文标识符由 Strata 机械替换为 Lodestar |
| v0.16 | 2026-12-11 | CI 落地并启用必需状态检查：新增 .github/workflows/ci.yml（fmt / clippy / test 三个 job，clippy 带 -D warnings，concurrency 取消旧运行），并建立 M0 骨架：workspace 根 Cargo.toml（resolver 3 / edition 2024 / unsafe_code = forbid）、rust-toolchain.toml、Cargo.lock、首个 crate lodestar-core（文档模型 + 字节偏移 ↔ 行 / UTF-16 列映射，5 个单测）；本地以同名三条命令验证全绿后推送，GitHub Actions run 48676037200 全部 success；ruleset protect main 已启用 required_status_checks（fmt / clippy / test，integration_id 15368）作为 main 的合并门禁；README 同步说明当前只有 lodestar-core 存在；新增 D56 / D57、FR-A15 / A16、R40 |
| v0.14 | 2026-12-11 | PR #1 审查并合并，仓库基线正式进入 main：完成正式评审（COMMENT 类型，记录逐字校验依据）后，以管理员绕过方式 squash 合并（merge_commit c5ed3ef5bfa0，2026-12-10T23:31:46Z）；main 现含 README.md / LICENSE（11357 B，逐字 Apache-2.0）/ NOTICE / .github/CODEOWNERS / vendor/licenses/{Apache-2.0.txt, ripgrep-LICENSE.txt}，GitHub 的 SPDX 识别已由 NOASSERTION 变为 Apache-2.0；**更正 v0.13 的判断错误**：ruleset 绕过列表为空时管理员同样被拦截，"管理员默认可绕过"不成立，实际表现为合并被 blocked。修复方式为按 D53 把 osenberg-x 加入绕过列表；R37 相应升级并降级为已缓解 |
| v0.12 | 2026-12-11 | 发布前置条件已满足，CI 凭据策略定案：crates.io 账号邮箱已验证（osenberg@qq.com Verified!）、publish token 已创建（publish-token，scopes 含 publish-new / publish-update / yank / change-owners / trusted-publishing，3 个月过期，crates.io 仅存哈希、值仅显示一次）；新增 D51（首选 Trusted Publishing OIDC，过渡期用 CARGO_REGISTRY_TOKEN 注入）与 R36（凭据到期与泄露风险）；状态表补记 token 与邮箱实测结果；发布前置条件段改写为已满足并附组织仓库初始化待办（LICENSE 待 OQ-4 决定） |
| v0.17 | 2026-12-11 | 需求文档纳入仓库：本文档以 docs/requirements.md 形式进入主仓库并随代码版本化，README 增加索引链接；新增 D58；crates.io Trusted Publishing 暂缓（项目尚无发布内容），下一步转为按 M0 拆解实现代码 |
| v0.15 | 2026-12-11 | 团队化与 Code Owners 强制评审落地：创建组织团队 @lodestar-ide/maintainers（Closed 可见，成员 osenberg-x，角色 Maintain），授予其对 lodestar-ide/lodestar 的 write 权限；CODEOWNERS 由 @osenberg-x 改为 @lodestar-ide/maintainers（427 字节，校验无错）；ruleset protect main 启用 require_code_owner_review（API 复核为 true）；新增 D54 / D55 与 R39，并记录 CODEOWNERS 有效性的三个前提（团队存在 / 公开可见 / 有 write 权限，且只能引用团队） |
| v0.13 | 2026-12-11 | 仓库基线与分支保护落地：GitHub 组织 lodestar-ide 下创建公开仓库 lodestar-ide/lodestar（默认分支 main）；提交 README.md、LICENSE、NOTICE、.github/CODEOWNERS，并新增 vendor/licenses/{Apache-2.0.txt, ripgrep-LICENSE.txt} 供 NOTICE 引用；LICENSE 改用 Apache-2.0 逐字原文以修正 GitHub 的 SPDX 识别（原 NOASSERTION）；启用 ruleset "protect main"（Active，目标 = 默认分支，强制 PR + 1 审批、失效审批撤销、最近推送审批、会话解决、禁止创建/更新/删除目标分支与 force push，绕过列表留空，状态检查待 CI 就绪后启用）；新增 6.2 外部基线节、D52、R37 / R38；PR #1 待 1 个审批后合并 |
| v0.11 | 2026-12-11 | 注册实测终态与登录名机制修正：GitHub 组织 lodestar-ide **已创建**（id 367601858，2026-12-10T22:53:16Z，API 已复核）；crates.io 账号显示名 **已同步为 lodestar**（改 GitHub 显示名 → 退出重登）；实测确认 crates.io **登录名绑定 GitHub 用户名**且设置页无改名入口，既有账号 id 439458 的登录名锁定 osenberg-x，据此修正 D49 / D50（owner 消歧前缀应为 cratesio:osenberg-x 而非 cratesio:lodestar）与 1.5.2 的消歧结论；记录 crates.io 邮箱仍缺失这一发布阻塞项与 R35；新增发布前置条件（邮箱验证 + publish token 由本人创建保管） |
| v0.10 | 2026-12-11 | 命名可注册性确证与注册执行状态：依据已实施的 RFC 3946 确认 crates.io 用户名与 GitHub 用户名解耦，注册时可自选 crates.io 用户名，故 crates.io 的 lodestar 可被占用（与 github.com/lodestar 无关）；补充 crates.io 用户名合法性规则（字符集 / 长度 ≤39 / 连字符与下划线归一化唯一 / 保留名单）与因跨平台同名导致的 ⚠️ 标记及 cargo owner 消歧前缀 cratesio: 硬性规则；新增 1.5.2 节、D50、R34 与术语表条目；记录两处注册的真实状态（均未创建，阻塞于 GitHub 登录） |
| v0.9 | 2026-12-11 | 完成命名占用核验（crates.io API + GitHub 实测）：**lodestar 精确 crate 名已被占用**（语义源码索引 / 向量检索 crate，111 次下载，未声明许可证；crates.io 名称发布后永久保留不可回收），18 个 lodestar-* 规划包名全部空闲，crates.io 账号命名空间 lodestar 空闲，github.com/lodestar 已被占用而 lodestar-ide 空闲；新增 1.5.1 核验节与 D49、R33；事实根包定为 lodestar-core；M0 首批动作新增"注册 crates.io 账号 lodestar 与 GitHub 组织 lodestar-ide" |

---

> 下一步建议：19 项待确认已全部关闭，V1 功能面完整闭合，项目名定为北辰（Lodestar），命名占用已核验。**M0 首批动作剩余**：crates.io 发布凭据已就绪（邮箱已验证、publish-token 已创建，见 D49 / D50 / R36），接下来是 **GitHub 组织 lodestar-ide 的首个仓库初始化**（README、LICENSE、NOTICE、CODEOWNERS、默认分支保护），以及 **crates.io Trusted Publishing 配置**（需仓库与 workflow 就绪后，在 crates.io 登记 trusted publisher，见 D51）。外部侧剩余动作见 6.2 待办三项：**按 M0 拆解实现代码**（Rune 适配层、stratad 无头进程与协议 v1、三层插件运行时骨架、命令系统与配置体系基线）；crates.io Trusted Publishing 暂缓至首个 crate 发布前。CI 与状态检查已于 v0.16 落地，团队与 Code Owners 评审已于 v0.15 落地，规格文档已于 v0.17 纳入仓库。下一步应产出 **M0 的可执行拆解**——Rune 适配层边界（FR-C14 依赖准入规则）、lodestard 无头进程与 protobuf 协议 v1（D40）、三层插件运行时骨架、命令系统与配置体系基线（FR-B10 / B12）、CI 基线与上游兼容性检查。另需产出 **全文检索双路径技术方案**：自研 trigram 倒排索引的数据结构与增量更新、.gitignore 语义解析、与 ripgrep 路径的一致性比对与质量回归集（R32）。
