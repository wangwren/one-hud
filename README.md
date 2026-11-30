# one-hud

给 AI 编程命令行工具用的统一底部状态栏：一个程序、一份配置，同时接入 Claude Code 和 Antigravity CLI，在输入框下方显示模型、上下文用量、额度、费用和 git 分支。

> 状态：第一版 v0.1.0。进度见 [ROADMAP.md](ROADMAP.md)，各版本的变化见 [CHANGELOG.md](CHANGELOG.md)。

## 支持范围

| 工具 | 第一版 |
|---|---|
| Claude Code | 支持 |
| Antigravity CLI | 支持 |
| Codex CLI | 暂不支持，接入方式还在核对 |

第一版只支持 macOS。

## 安装

在终端里运行：

```sh
curl -fsSL https://github.com/wangwren/one-hud/releases/latest/download/install.sh | sh
```

它会下载最新版放到 `~/.local/bin/one-hud`，然后运行 `one-hud setup`：

- 第一次运行时让你选显示语言，之后可以在 `~/.config/one-hud/config.toml` 里改（`zh` 中文 / `en` 英文）
- 列出本机装了的工具，直接回车全部配置，也可以输入编号只配其中几个；已经配了别的状态栏的工具会标明「替换」。改任何配置前，原文件都先备份到 `~/.config/one-hud/backups/`
- 新开会话或发一条消息后，状态栏就会出现

安装脚本不会改你的 shell 配置文件。`~/.local/bin` 不在 PATH 里时，它会告诉你要往 `~/.zshrc` 里加哪一行，加了才能在终端里直接输入 `one-hud`；不加也不影响状态栏。

命令一直没有反应、或者提示下载失败，多半是连不上 GitHub。如果你用代理，先在这个终端里设置再运行，例如 `export https_proxy=http://127.0.0.1:7890`（端口换成你自己代理的）。

**更新**：再运行一遍上面那条命令。新版覆盖同一个位置，各工具的配置不用动。

**卸载**：运行 `one-hud uninstall`。可以只选其中几个工具，把它们的状态栏还原成安装前的样子，其余设置不动；所有工具都还原后，会问是否一并删除程序和 `~/.config/one-hud/`，直接回车就删。

**状态栏什么时候刷新**：只在工具有动静时刷新（新消息、状态变化等）。不操作时，用时、当前时间、额度倒计时会停在上次刷新时的值。

### 手动下载

1. 从 [Releases](https://github.com/wangwren/one-hud/releases/latest) 下载 `one-hud-macos.tar.gz`（Apple 芯片和 Intel 芯片通用）
2. 解压，把 `one-hud` 放到 `~/.local/bin/`，然后运行 `~/.local/bin/one-hud setup`
3. 程序还没有经过苹果认证，用浏览器下载的第一次运行会被系统拦截，提示无法验证是否包含恶意软件。放行办法二选一：
   - 在「系统设置 → 隐私与安全性」里点「仍要打开」
   - 在终端运行 `xattr -d com.apple.quarantine ~/.local/bin/one-hud`

用上面那条一行命令安装不会遇到拦截：curl 下载的文件不带浏览器加的「来自网络」标记。

### 从源码安装

需要先装 [Rust](https://rustup.rs)：

```sh
git clone https://github.com/wangwren/one-hud.git
cd one-hud
cargo install --path .   # 程序装到 ~/.cargo/bin/one-hud
one-hud setup
```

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
