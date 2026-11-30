# one-hud

给 AI 编程命令行工具用的统一状态栏：一个程序同时接入 Claude Code 和 Antigravity CLI，在输入框下方显示模型、上下文、额度、费用和 git 分支。

[![Release](https://img.shields.io/github/v/release/wangwren/one-hud)](https://github.com/wangwren/one-hud/releases/latest)
[![License](https://img.shields.io/github/license/wangwren/one-hud)](LICENSE)
![Platform](https://img.shields.io/badge/platform-macOS-lightgrey)
![Rust](https://img.shields.io/badge/made%20with-Rust-orange)

简体中文 | [English](README.en.md)

![one-hud 在 Claude Code 里的状态栏](docs/images/claude-zh.png)

## 功能亮点

- **一个程序，多个工具**：Claude Code 和 Antigravity CLI 用同一个状态栏，显示风格一致
- **两行看全**：第一行是模型、项目与分支、用时、费用、当前时间；第二行是上下文和额度
- **额度一目了然**：5 小时、7 天或每周额度带进度条和重置时刻，5 小时额度另带倒计时；用到 70% 变橙、90% 变红
- **终端变窄自动精简**：按顺序省掉次要信息，不会挤成一团
- **中文、英文两种显示语言**
- **装卸都安全**：只改各工具配置里的状态栏一项，改之前先备份，卸载时原样还原

## 显示效果

| 位置 | 样例 | 含义 |
|---|---|---|
| 第一行 | `Opus 5.5 high` | 模型和推理强度 |
| | `my-project main* +12 -3` | 项目、git 分支；`*` 表示有未提交的改动，后面是增删行数 |
| | `◔ 1h 33m` | 会话用时 |
| | `费用 ~$1.24` | 按标价估算的会话费用 |
| | `现在 05:20` | 当前时间 |
| 第二行 | `上下文 ■■■■■□□□□□ 45%` | 上下文已用比例 |
| | `5小时 ■■■□□□□□□□ 25% 07:35 重置 (2h 15m)` | 5 小时额度：已用比例、重置时刻、还剩多久 |
| | `7天 ■■■■■■□□□□ 61% 周五 05:20 重置` | 7 天额度（Antigravity 是每周额度） |

没有数据的部分不显示。

额度快满时，用到 70% 变橙、90% 变红，用完显示「已用完」：

![额度快满时的状态栏](docs/images/claude-limit-zh.png)

Antigravity CLI 里的样子：

![one-hud 在 Antigravity CLI 里的状态栏](docs/images/antigravity-zh.png)

## 安装

```sh
curl -fsSL https://github.com/wangwren/one-hud/releases/latest/download/install.sh | sh
```

安装后会列出本机装了的工具，直接回车就全部配好。新开会话或发一条消息后，状态栏就会出现。

- **更新**：再运行一遍上面的命令
- **卸载**：`one-hud uninstall`
- **改显示语言**：编辑 `~/.config/one-hud/config.toml`，`language = "zh"` 或 `"en"`

支持 macOS（Apple 芯片和 Intel 芯片）。

<details>
<summary>从源码安装</summary>

需要先装 [Rust](https://rustup.rs)：

```sh
git clone https://github.com/wangwren/one-hud.git
cd one-hud
cargo install --path .
one-hud setup
```

</details>

## 支持的工具

| 工具 | 状态 |
|---|---|
| Claude Code | 支持 |
| Antigravity CLI | 支持 |
| Codex CLI | 暂不支持 |

## 架构

![one-hud 架构图](docs/design/architecture.svg)

- 工具每次刷新状态栏时启动 one-hud，通过标准输入把会话数据（JSON）传进来
- `hosts/` 里每个工具一个文件，负责把各自的数据换成统一快照 `Snapshot`
- `render/` 只认快照，不知道是哪个工具在调用。接入新工具只需在 `hosts/` 加一个文件，显示部分不用改
- `install/` 负责安装和卸载：扫描本机装了哪些工具，备份原配置后，只改各工具配置里的状态栏一项

详细设计见 [docs/design/architecture.md](docs/design/architecture.md)。

## 许可证

[MIT](LICENSE)
