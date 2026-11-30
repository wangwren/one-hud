# one-hud

给 AI 编程命令行工具用的统一底部状态栏：一个程序、一份配置，同时接入 Claude Code 和 Antigravity CLI，在输入框下方显示模型、上下文用量、额度、费用和 git 分支。

> 状态：开发中，还没有发布。状态栏已经能用，安装命令正在做。进度见 [ROADMAP.md](ROADMAP.md)。

## 支持范围

| 工具 | 第一版 |
|---|---|
| Claude Code | 支持 |
| Antigravity CLI | 支持 |
| Codex CLI | 暂不支持，接入方式还在核对 |

第一版只支持 macOS。

## 架构

![one-hud 架构图](docs/design/architecture.svg)

- 工具每次刷新状态栏时启动 one-hud，通过标准输入把会话数据（JSON）传进来
- `hosts/` 里每个工具一个文件，负责把各自的数据换成统一快照 `Snapshot`
- `render/` 只认快照，不知道是哪个工具在调用。接入新工具只需在 `hosts/` 加一个文件，显示部分不用改
- `install/` 负责安装和卸载：扫描本机装了哪些工具，备份原配置后，只改各工具配置里的状态栏一项

详细设计见 [docs/design/architecture.md](docs/design/architecture.md)。

## 原则

- **不静默覆盖**：已经配了其他状态栏的工具默认跳过；改之前先备份，可以一键还原
- **只读不写**：只读取各工具交过来的数据，不改它们的会话记录；生成状态栏时不联网
- **永远有输出**：数据缺失时少显示一项，不让整条状态栏变空白

## 许可证

MIT，全文见根目录的 `LICENSE` 文件。
