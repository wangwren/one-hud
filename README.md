# one-hud

给 AI 编程命令行工具用的统一底部状态栏：一个程序、一份配置，同时接入 Claude Code 和 Antigravity CLI，在输入框下方显示模型、上下文用量、额度、费用和 git 分支。

> 状态：开发中，还没有正式发布，目前只能从源码安装。进度见 [ROADMAP.md](ROADMAP.md)。

## 支持范围

| 工具 | 第一版 |
|---|---|
| Claude Code | 支持 |
| Antigravity CLI | 支持 |
| Codex CLI | 暂不支持，接入方式还在核对 |

第一版只支持 macOS。

## 安装

还没有正式发布，现在从源码安装，需要先装 [Rust](https://rustup.rs)：

```sh
git clone https://github.com/wangwren/one-hud.git
cd one-hud
cargo install --path .   # 程序装到 ~/.cargo/bin/one-hud
one-hud setup            # 给本机的 Claude Code、Antigravity CLI 配上状态栏
```

- `setup` 第一次运行时让你选显示语言，之后可以在 `~/.config/one-hud/config.toml` 里改（`zh` 中文 / `en` 英文）
- `setup` 会列出本机装了的工具，直接回车全部配置，也可以输入编号只配其中几个；已经配了别的状态栏的工具会标明「替换」。改任何配置前，原文件都先备份到 `~/.config/one-hud/backups/`
- 卸载：`one-hud uninstall`，同样可以只选其中几个工具，把它们的状态栏还原成安装前的样子，其余设置不动。所有工具都还原后，会问是否一并删除程序和 `~/.config/one-hud/`，直接回车就删
- 状态栏只在工具有动静时刷新（新消息、状态变化等），不操作时，用时、当前时间、额度倒计时会停在上次刷新时的值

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
