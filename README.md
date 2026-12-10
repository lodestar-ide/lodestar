# Lodestar 北辰

> A cross-platform, plugin-based, AI-native remote development environment.
> 跨平台、插件化、AI 原生的远程开发环境。

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**Lodestar** is a Rust implementation of an IDE whose every capability — editor,
version control, terminal, debugger, language services, and the agent runtime —
is a plugin. A single headless **IDE Server** carries all of that state, and
desktop / mobile clients are thin views onto it.

## Status

**Pre-alpha.** The architecture and scope in this repository are the source of
truth; usable binaries are not published yet.

The full product requirements specification is versioned alongside the code:
[`docs/requirements.md`](docs/requirements.md). The crates published under the
lodestar-* prefix will be incremental.

## Why

- **One kernel, many clients.** A server that runs on your laptop, a GPU box, a
  container, or a remote machine. The desktop and mobile apps are views; they
  hold no business logic of their own.
- **Everything is a plugin.** Three runtimes, chosen by how hot the code path
  is: native in-process (Rust), WASM components (portable, sandboxed), and
  out-of-process binaries over a binary protocol (any language).
- **Agents that use your tools.** The agent runtime talks to the same plugin
  APIs the UI does — the same file system, terminal, LSP, debugger and diff
  engine — so an agent can verify its own work.
- **One model per role.** Design, implementation, diagnosis, repair and review
  can each be bound to a different model, and different providers.

## Architecture

```
desktop (Lodestar, Rust + Rune)      mobile (iOS / Android)
            |                                  |
            +---------------+------------------+
                            |  wire protocol
                    IDE Server (Rust, headless)
                            |
   +------------+-----------+-----------+------------+
   |            |           |           |            |
 plugins    agent run   LSP / DAP   VCS / SVN   terminal
 (L1/L2/L3)   (roles)    clients     clients     (PTY/tmux)
```

## Repository layout

A single Cargo workspace. Only `lodestar-core` exists today — the remaining
crates are the planned layout, delivered incrementally:

| Crate | Purpose |
| --- | --- |
| lodestar-core | Text model, incremental parsing, document model, diff engine |
| lodestar-protocol | Client ↔ server wire protocol (protobuf) |
| lodestar-plugin-sdk | Plugin authoring SDK for all three runtimes |
| lodestar-agent | Agent runtime, provider layer, role routing |
| lodestar-ui | Rune-based desktop shell and rendering |
| lodestar-lsp / lodestar-dap | Language service and debug adapter clients |
| lodestar-vcs | Git client and the SVN plugin |
| lodestar-search | Trigram index plus ripgrep fallback |
| lodestar-terminal | PTY, shell integration, tmux sessions |

## Platform support

| Platform | Status |
| --- | --- |
| Windows / Linux / macOS | Desktop client + IDE Server |
| iOS / Android | Thin clients (view, approve, steer the agent) |
| HarmonyOS | Not in the first release |

Languages with first-class support in the first release: TypeScript / JavaScript,
Python, Rust, Go.

## Identifiers

| Item | Value |
| --- | --- |
| Binaries | lodestar (client), lodestard (server), lodestar-mobile |
| Config directory | .lodestar/ |
| Crate prefix | lodestar- (root crate is lodestar-core; the exact name lodestar is taken on crates.io) |
| crates.io account | osenberg-x (owner commands use the cratesio: prefix) |

## Building

```bash
cargo build --workspace
cargo test --workspace
```

## License

Licensed under the Apache License, Version 2.0 — see [LICENSE](LICENSE).

> The license choice is provisional pending a commercialization decision; it can
> be changed before the first release.

Third-party attributions are listed in [NOTICE](NOTICE).

## 中文简介

**北辰**是一个用 Rust 实现的 IDE：编辑器、版本控制、终端、调试器、语言服务与
Agent 运行时全部以插件形式存在，一个无头的 IDE Server 承载全部状态，桌面与移动端
只是它的瘦客户端。

三层插件运行时按“调用频次”分配技术：原生内嵌（Rust）、WASM 组件（可移植、沙箱）、
进程外二进制协议（任意语言）。Agent 与 UI 共用同一套插件 API，因此可以运行命令、
读调试器栈帧、验证自己的修改。角色化模型路由允许设计、落地、排查、修复、评审各
绑定不同模型与不同 provider。

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).
Code of Conduct: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## Security

Please report security issues privately to the maintainers rather than opening
a public issue.
