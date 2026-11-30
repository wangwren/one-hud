# 参考项目分析

> 核对日期：2026-11-29。基于两个项目当时最新提交的源码与 README。

## claude-hud

- 仓库：<https://github.com/jarrodwatts/claude-hud>
- 版本：0.17.1，提交 `936d537`（2026-11-30 UTC）
- 许可证：MIT
- 只支持 Claude Code

### 技术栈与工作方式

- TypeScript，直接用 Node 22.18+ 运行源码（Node 能自己去掉类型标注，不需要编译步骤），运行时不依赖第三方包
- 每次刷新起一个新进程：
  1. 从标准输入读 Claude Code 传来的 JSON
  2. 按需读会话记录文件（Claude 把每条消息、每次工具调用逐行写入的日志），跑 git
  3. 渲染成文字，默认两行
- 作为 Claude 插件安装，`/hud` 命令负责改 `settings.json`。配置里写的是一个固定的启动器脚本，启动器每次运行已安装的最新版本，所以插件升级后不用重新配置
- 源码约 5500 行（`src/` 目录）

### 值得借鉴

- **官方字段优先**：官方给了的字段直接用，官方没给的才从会话记录里推算
- **渲染与读数据分开**：渲染部分只根据输入算输出，不读写文件；时间、终端宽度在入口处取一次
- **输出快照比对测试**：把完整输出存成文件，改了显示必须在审查时看到前后差异
- **清洗不可信文字**：git 输出、会话记录、配置里的文字打印前先去掉终端控制字符
- **启动器模式**：配置里指向固定路径，由它找最新版本运行，升级不用重新安装
- **默认克制**：默认只显示两行，其余约一百项可选内容按需打开
- 自动折行、中文界面

### 不借鉴 / 教训

- **全部绑死 Claude**：字段解析、会话记录格式、安装流程没有「换一个数据来源」的余地，改成多工具基本要重写外层
- **安全隔离过重**：0.17 版用 Node 权限控制禁止它起子进程、读凭据，拆出专门跑 git 的文件，加了导入白名单和一批校验脚本。对公开发布的插件说得过去，但代码难读、难改、难贡献。one-hud 只借「清洗文字」和「不执行外部输入的命令」这两条

## token-tracker

- 仓库：<https://github.com/stormzhang/token-tracker>
- 版本：0.5.9，提交 `990ef70`（2026-10-10）
- 许可证：MIT
- 支持 Claude Code、Codex、Kimi Code，不支持 Antigravity

### 技术栈与工作方式

- Python 3.11+，依赖 rich（终端排版和上色）、questionary（交互式配置向导）、textual（终端界面框架，用于侧边栏），通过 uv 或 pipx 安装
- 核心是每个工具一个适配层（`adapters/claude.py`、`codex.py`、`kimi.py`），读各自的本地日志，转成统一的数据结构 `UsageEntry`，再交给统计和计价模块
- 状态栏是三份独立的脚本模板：安装时把主题等参数填进模板，生成脚本写到磁盘
- Codex 没有状态栏接口，改用回答结束时触发的钩子，每次回答后追加两行纯文本。Codex 0.156 起会过滤这段文字里的颜色控制码
- 源码约 10000 行，功能包括状态栏、日报周报月报、热力图、实时侧边栏、iTerm2/Ghostty/tmux 自动分屏、技能、钩子、主题、配置向导

### 值得借鉴

- **适配层 + 统一数据结构**的分层，正是 one-hud 需要的方向
- **尊重用户已有配置**：已有状态栏配置时默认不覆盖，安装前备份，`tt unsetup` 精确还原
- **增量读取**：Kimi 状态栏读会话日志时记住上次读到的位置，只读新增部分
- **跟随官方的自定义目录**：设了 `CLAUDE_CONFIG_DIR`、`CODEX_HOME` 等环境变量时自动使用

### 不借鉴 / 教训

- **范围铺得太开**：一万行里大量是报表、侧边栏、分屏。定价表要手动跟进二十多家模型的价格，连 DeepSeek 的节假日低价都要按年补，长期维护负担重
- **数据层统一了，显示层没统一**：三份状态栏脚本各写各的排版（Claude 402 行、Codex 327 行、Kimi 530 行），每加一个工具就要再写一份显示逻辑
- **Python 安装麻烦**：专门写了 `install.sh` 绕开系统 Python 的安装限制，Windows 上还会遇到旧版本遮挡新版本的问题

## 其他状态栏项目（简查）

> 核对日期：2026-11-29。只读了 README 或文档页，没读源码。ccstatusline 页面较长，后半部分依据抓取工具的摘要，没有逐字核对。

| 项目 | 星标 | 实现 | 写进配置的命令 | 支持的工具 | 自己的配置 |
|---|---|---|---|---|---|
| [ccstatusline](https://github.com/sirmalloc/ccstatusline) | 13.7k | Node / Bun | `npx -y ccstatusline@latest` | Claude Code | `~/.config/ccstatusline/settings.json` |
| [CCometixLine](https://github.com/Haleclipse/CCometixLine) | 3.6k | Rust，单个可执行文件 | `~/.claude/ccline/ccline` | Claude Code | `~/.claude/ccline/config.toml` |
| [ccusage](https://ccusage.com/guide/statusline) | 未取到 | npm 包 | `bun x ccusage statusline`，可加参数如 `--visual-burn-rate emoji` | Claude Code；Codex（实验性） | 未读 |

对 one-hud 有用的几点：

- **都是每次刷新启动一个新进程**，没有常驻进程。所以启动速度直接影响体验：ccstatusline 专门讨论了用 npx 时每次刷新的启动开销，CCometixLine 强调一次输出只比进程启动多花几毫秒
- **git 都做了处理**：ccstatusline 缓存 git 结果，CCometixLine 把 git 放到后台运行，不拖慢输出
- **配置写错不能让状态栏变空白**：CCometixLine 原话「A config that fails to parse never blanks the status line」
- **支持多个工具的项目都在命令里写明是哪个工具**：ccusage 用子命令（Claude 用 `ccusage statusline`，Codex 用 `ccusage codex statusline --mcp`），token-tracker 每个工具一份脚本
- ccusage 文档说 Codex 可以通过 `[tui] status_line_provider` 指定一个 MCP 服务来提供状态栏。MCP 服务在这里指 Codex 启动后一直保持连接的外部程序。这与 [host-interfaces.md](host-interfaces.md) 里「Codex 不能接管」的结论冲突，待核对 Codex 官方文档

## 清洗不可信文字的做法对比

> 核对日期：2026-11-29。claude-hud 看提交 `936d537`，token-tracker 看提交 `990ef70`。

- **claude-hud 做了**：`src/utils/sanitize.ts` 的 `sanitizeDisplayText` 删掉以 ESC 开头的终端命令（颜色光标类、窗口标题 / 链接 / 剪贴板类、其他）、控制字符、DEL、能让文字倒着显示的字符。处理方式是直接删除。调用处约 30 个，数据进来时（`stdin.ts`、`transcript.ts`、`config.ts` 等）和渲染时（`render/parts.ts`、`render/vcs.ts` 等）都有
- **token-tracker 没做**：`templates/claude_statusline.py` 里项目名（目录名）、git 分支、模型名拿到就直接加颜色打印；代码里匹配颜色码的正则只用来计算自家彩色文字的显示宽度

one-hud 的取舍：字符范围参考 claude-hud；改成替换为 `?` 而不是删除；只在两个入口处理，不分散

## claude-hud 查 git 的做法

> 核对日期：2026-11-29，提交 `936d537`，代码在 `collector.mjs`、`src/git.ts`。

- **不缓存**：每次刷新直接运行 `git status --porcelain=v2 --branch -z --ignore-submodules=dirty`，超时 1 秒；超时就改用 `git rev-parse --abbrev-ref HEAD` 只取分支名（也是 1 秒）；输出上限 1 MB
- **不加锁**：`--no-optional-locks` 和环境变量 `GIT_OPTIONAL_LOCKS=0`，避免和用户自己的 git 操作争 `index.lock`
- **不弹密码、不联网**：`GIT_TERMINAL_PROMPT=0`、`GCM_INTERACTIVE=Never`、`GIT_NO_LAZY_FETCH=1`、`-c protocol.allow=never`
- **不执行仓库配置里的命令**：`-c core.fsmonitor=false`；仓库级（非全局、非系统级）的 filter 驱动逐个清空。注释原话：「A repository's own config is as untrusted as its files, and git runs commands it names.」

one-hud 照搬这套做法

## 安装、更新、卸载的做法对比

> 核对日期：2026-11-30。读的是各项目 README 或官方安装文档，token-tracker、starship 另读了安装脚本。文档没写的标「没写」。

| 项目 | 安装 | 程序放哪 | 更新 | 卸载 |
|---|---|---|---|---|
| claude-hud | Claude Code 插件：`/plugin marketplace add jarrodwatts/claude-hud`、`/plugin install claude-hud`，再运行 `/hud`，它「checks your setup and points your status line at the HUD, after asking you」 | 插件目录，由 Claude Code 管理 | 默认不自动更新（「Claude Code doesn't auto-update third-party plugins by default」），手动 `claude plugin update`，或在 `/plugin` 里打开自动更新 | 没写，也没写怎么还原原来的状态栏 |
| token-tracker | `curl -sSL …/install.sh \| bash`：脚本依次尝试 uv、pipx、独立的 Python 环境、`pip --user` 安装，清理其他位置的旧 `tt`，PATH 里没有安装目录时打印需要加的那一行，最后用完整路径运行 `tt setup` | uv / pipx 的目录，或 `~/.local/bin/tt` | 重跑同一条安装命令，「脚本幂等、自动升到最新」 | `tt unsetup`「卸载并恢复安装前的配置」；程序本身怎么删没写 |
| CCometixLine（Rust） | 三种：`npm install -g @cometix/ccline`（npm 包里带编译好的程序）；从 GitHub Releases 下载对应芯片的压缩包，手动解压、加执行权限；自己编译 | 固定在 `~/.claude/ccline/ccline` | `ccline update` 只检查不下载；它每天在后台检查一次，有新版在状态栏显示提示，「it never downloads anything」；npm 用户用 `npm update -g` | 没写 |
| starship（Rust） | `curl -sS https://starship.rs/install.sh \| sh`，或 Homebrew、cargo 等 | 默认 `/usr/local/bin`，可用 `-b` 改 | 重跑脚本（脚本开头写明「if starship is already installed it will be updated to the latest version」） | 没写 |
| uv（Rust） | `curl -LsSf https://astral.sh/uv/install.sh \| sh`，或 Homebrew、pip 等；可在地址里写版本号装指定版本 | `~/.local/bin/uv` | 用安装脚本装的可以 `uv self update`，其他方式装的用各自的包管理器更新 | 删掉 `~/.local/bin/uv`、`~/.local/bin/uvx` |

几点结论：

- **安装脚本是固定文件，不用每次发版上传**。starship 的脚本从 GitHub 的「最新版本」固定链接下载（`https://github.com/starship/starship/releases/latest/download/starship-<平台>.tar.gz`），指定版本时才换成带版本号的地址
- **单个程序文件的 Rust 工具，主流做法是「GitHub Releases 放程序 + 固定的安装脚本」**，更新就是重跑脚本；uv 另加了自己更新自己的命令
- **卸载普遍做得差**：五个里只有 token-tracker 有还原配置的命令
- CCometixLine 用 npm 分发，但把程序复制到固定目录，配置里的路径不随 Node 版本变化；它在状态栏运行时每天联网检查一次新版，违反 one-hud「渲染不联网」的红线，不学
- 五个项目的安装文档都没提 macOS 对下载程序的拦截和苹果认证

one-hud 的取舍（2026-11-30 和作者定）：GitHub Releases 放签名并经苹果认证的程序，仓库里放固定的 `install.sh`，程序固定在 `~/.local/bin/one-hud`，重跑脚本即更新；`one-hud uninstall` 还原配置。详见 [architecture.md 第八节](../design/architecture.md#八安装流程已定)。

来源：

- <https://github.com/jarrodwatts/claude-hud>
- <https://github.com/stormzhang/token-tracker>、<https://raw.githubusercontent.com/stormzhang/token-tracker/main/install.sh>
- <https://github.com/Haleclipse/CCometixLine>
- <https://starship.rs/guide/>、<https://starship.rs/install.sh>
- <https://docs.astral.sh/uv/getting-started/installation/>

## 对 one-hud 的取舍

| 方面 | 做法 | 来源 |
|---|---|---|
| 分层 | 每个工具一个适配层 → 统一快照 → **同一个**渲染器 | token-tracker 的分层，补上它缺的显示层统一 |
| 数据 | 官方字段优先，缺失才推算 | claude-hud |
| 范围 | 只做状态栏，不做报表和定价表（待确认） | token-tracker 的教训 |
| 安装 | 检测、备份、可还原；升级不用重新配置；Releases + 固定安装脚本 | token-tracker 的安装脚本和还原，starship 的「最新版本」固定链接 |
| 安全 | 清洗不可信文字；不搞重型隔离 | claude-hud 取一半 |
| 测试 | 输出快照比对 + 真实输入样本 | claude-hud |
| 显示 | 默认克制，更多内容可选 | claude-hud |

借用这两个项目的代码时，按 MIT 要求保留原版权声明，并在文档里注明出处和提交。
