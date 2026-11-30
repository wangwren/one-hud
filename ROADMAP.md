# ROADMAP

> 本文件记录项目真实进度。只有已实现并验证的事项才写进「已完成」；未确认的信息写「待确认」。

## 当前阶段

**阶段 1：第一版已完成。v0.1.0 于 2026-11-30 发布，作者按真实用户方式安装后已在日常使用。** 下一阶段待定，候选见「待办」和「后续版本候选」。 状态栏部分分五步完成：① 项目骨架和规则 ② 快照、文字清洗、两个工具的转换 ③ 渲染和配置 ④ git ⑤ 真实环境试用、采集样本，两个工具都在作者电脑上实际跑过。安装命令（`setup`、`uninstall`）2026-11-30 作者确认方案，分四步：① 文档 ② 安装信息、改配置文件、备份 ③ 两个命令的流程和测试 ④ 在作者电脑上实测。发版 2026-11-30 作者确认方案，分五步：① 文档和规则 ② `install.sh` 并在本地完整测一遍 ③ `scripts/release.sh` 编译合成打包 ④ 公开发布（运行前再问作者）⑤ 作者从零模拟真实用户安装。

## 已确定的决策

- 2026-11-29 项目名定为 one-hud
- 2026-11-29 项目开源：作者自用，同时供他人使用
- 2026-11-29 第一版只支持 Claude Code 和 Antigravity CLI
- 2026-11-29 Codex CLI 第一版不接入（官方不支持自定义状态栏命令；ccusage 文档的说法与此冲突，待核对）
- 2026-11-29 第一版只支持 macOS（作者只有 Mac，Windows、Linux 无法验证）
- 2026-11-29 运行方式：每次刷新启动一次 one-hud，命令参数 `--host` 指明是哪个工具调用的
- 2026-11-29 模块划分：每个工具一个模块（识别、转换、安装与卸载），其余共用；不做插件系统；「数据怎么进来」与「怎么换算」分开
- 2026-11-29 技术栈定为 Rust。理由：编译成单个文件，用户不用装运行环境，配置里的路径不会因为换 Node 版本而失效；程序小、内存低（本机实测同类 Rust、Go 小工具峰值内存 3–7 MB、启动约 4 ms，Node 空跑 38 MB、22 ms）；`Option` 适合「字段可能缺失」；serde_json 能保住用户配置文件原来的键顺序。代价是学习成本，作者愿意承担
- 2026-11-29 安装流程：装好程序后运行 `one-hud setup`，扫描本机已装的工具，列清单确认一次后统一配置；已有状态栏的默认跳过；可反复运行，可整体还原
- 2026-11-29 目录结构与模块依赖规则（architecture.md 第六、七节）：单个 crate，`lib.rs` 加 `main.rs`；`render/` 不能用 `hosts/`；读输入、运行外部命令、写文件各只在一处；依赖规则用测试检查
- 2026-11-29 第一版不读会话记录，只用官方 JSON 和 git；读会话记录能做的功能列入「后续版本候选」
- 2026-11-29 快照收两个工具字段的总和，每项允许为空；意思相同、格式不同的合成一种（如额度统一成「名称 + 已用比例 + 重置时刻」）
- 2026-11-29 外来文字在数据进来时清洗（`hosts/` 转换时、`git.rs` 拿到输出时），控制字符替换成 `?` 而不删除；字符范围参考 claude-hud
- 2026-11-29 git 不缓存，每次刷新直接查；查改动超时 1 秒，超时只显示分支；照 claude-hud 加三道防护：不加可选锁、不弹密码不联网、不执行仓库配置里的命令
- 2026-11-29 额度重置时间显示具体时刻：今天只显示时间，不是今天加星期几，已过的不显示；时区优先用终端的 `TZ` 环境变量，再用系统设置，读取失败时标明 `UTC`
- 2026-11-30 大数字缩写规则（1000 以下原样，往上用 k、M，每个数最多 4 个字符）；英文界面不用缩写（保留 h、m、k、M、Mon、$）；费用带标签「费用约 / cost ~」
- 2026-11-30 默认显示用方案 B（均衡，两行）
- 2026-11-30 进度条用刻度格（表示已用比例），不用油量表；进度条和用时图标的字符待定（`▰▱`、`◷` 在作者终端字体 JetBrains Mono 里没有字形，实测会画宽压字）；当前时间带文字标识「现在 / Now」
- 2026-11-30 英文额度窗口写 `5h`、`7d`；每块开头的英文标签首字母大写（`Context`、`Cost`、`Now`）
- 2026-11-29 第三方库：serde、serde_json（开 `preserve_order`）、unicode-width、jiff；不引命令行解析、终端颜色、正则、超时这几类库
- 2026-11-29 one-hud 自己的配置文件用 TOML，引入 toml 库（只开读取功能）
- 2026-11-29 配置和备份都放 `~/.config/one-hud/`（`config.toml`、`backups/`），遵守 `XDG_CONFIG_HOME`；卸载只把 `statusLine` 一项改回安装前的样子，不用备份盖回整个文件
- 2026-11-30 显示字符定稿：进度条 `■□`、分隔符 `│`、用时图标 `◔`，Ghostty、iTerm2、「终端」App 实测一致
- 2026-11-30 5 小时额度加倒计时 `(2h 15m)`，Claude、Antigravity 都显示；不设定时刷新，两个工具都只在交互时刷新
- 2026-11-30 费用标签改为 `费用 ~$1.24` / `Cost ~$1.24`
- 2026-11-30 第一版只有显示语言可选（安装时选一次），其余样式固定；颜色、字符、图标集中在 `render/theme.rs`，给以后多套样式留口子
- 2026-11-30 范围：只做状态栏，不做用量统计报表和模型定价表；Codex 不做「回答后追加两行文字」的变通接入
- 2026-11-30 第一版先做状态栏，安装命令另出方案；Antigravity 的转换提前到和 Claude 一起做，好同时对着两种输入设计快照
- 2026-11-30 代码注释用中文；`--help` 提示文字用英文；每完成一步提交一次（不推送）
- 2026-11-30 分发方式：GitHub Releases 放签名并经苹果认证的程序（作者有苹果开发者账号），仓库里放固定的 `install.sh`，程序固定在 `~/.local/bin/one-hud`，重跑脚本即更新；暂不做自更新命令、后台检查新版、Homebrew、crates.io、Windows。依据是同类项目调研（reference-projects.md「安装、更新、卸载的做法对比」）
- 2026-11-30 `setup` / `uninstall` 细则见 architecture.md 第八节：已有别的状态栏时在终端里逐个问要不要替换，直接回车 = 替换；没法提问时跳过；去掉原定的 `--replace` 参数（作者指出普通用户不会知道它）；uninstall 从备份里找安装前的状态栏，默认不删程序和配置目录
- 2026-11-30 第一版不做苹果签名认证（作者定）：一行命令安装用 curl 下载，不受系统拦截；程序带编译时自动加的临时签名；用浏览器手动下载的第一次运行会被拦，README 写放行办法；以后视反馈再加。发版产物和流程见 architecture.md 第八节
- 2026-11-30 提交信息简短写；Release 说明和 CHANGELOG 只列功能，给用户看的说明放 README（作者定）
- 2026-11-30 时区维持原规则：先读环境变量 `TZ`，没设才用系统设置。作者环境里设了 `TZ=America/Los_Angeles`，状态栏显示洛杉矶时间，作者确认按环境变量来
- 2026-11-30 Antigravity 只显示当前模型对应的那组额度（Gemini 组或第三方组），作者从三种方案里选定
- 2026-11-30 显示细则补充（display.md）：大数字去掉末尾 `.0`；百分比四舍五入、没到 100 最多显示 99%；变窄时丢块顺序补全；不认识的 Antigravity 额度分组照原名显示
- 2026-11-29 许可证 MIT，版权人 wangwren（GitHub 用户名）
- 2026-11-29 仓库内容：`docs/` 入库；`build/`（生成的 HTML）和 `scripts/docs-html/`（作者本地阅读工具）不入库

## 已完成

- 2026-11-29 参考项目调研：claude-hud 0.17.1（提交 `936d537`）、token-tracker 0.5.9（提交 `990ef70`），结论见 [docs/research/reference-projects.md](docs/research/reference-projects.md)
- 2026-11-29 状态栏接口核对：读完 Claude Code、Antigravity CLI 的官方状态栏文档，字段对照见 [docs/research/host-interfaces.md](docs/research/host-interfaces.md)
- 2026-11-29 建立项目规范：CLAUDE.md、ROADMAP.md、.gitignore
- 2026-11-29 项目目录由 `one-hub` 改名为 `one-hud`
- 2026-11-29 文档 HTML 阅读版：`scripts/docs-html/build.sh` 用 pandoc 把所有 `.md` 生成到 `build/docs/`，带侧栏导航和本页目录，浅色、深色跟随系统。Markdown 仍是唯一源文件
- 2026-11-29 架构草案：[docs/design/architecture.md](docs/design/architecture.md)，含运行方式、入口参数、模块划分、安装流程、平台
- 2026-11-29 其他状态栏项目简查（ccstatusline、CCometixLine、ccusage），结论补进 [docs/research/reference-projects.md](docs/research/reference-projects.md)
- 2026-11-29 目录结构、模块依赖规则、架构图，见 [architecture.md](docs/design/architecture.md) 第二、六、七节；架构图是 `docs/design/architecture.svg`，HTML 阅读版生成脚本已支持文档里引用的图片
- 2026-11-29 初始化 git，首次提交 `3e15061` 推送到 github.com/wangwren/one-hud（公开），GitHub 已识别为 MIT 许可证；提交身份用 GitHub 隐私邮箱
- 2026-11-29 LICENSE（MIT）；.gitignore 加入 `scripts/docs-html/`
- 2026-11-29 README.md：项目介绍、支持范围、架构图、原则；使用方式等有可用版本后再补
- 2026-11-29 梳理 claude-hud、token-tracker 能显示的全部内容及各项数据来源，并给出 one-hud 自己的配色与字符（主色琥珀、颜色只表示紧急程度、`▰▱` 进度条、深浅两种终端底色上对比度都超过 3）和三个显示方案，样例中英双语；又补了两种进度条样式（刻度格、油量表）、信息明暗两层（次要信息用终端的暗淡样式）、用时前的小时钟 `◷`、第一行末尾的当前时间，见 [display.md](docs/design/display.md)
- 2026-11-29 核对两个参考项目对不可信文字的清洗：claude-hud 有（删除方式、分散约 30 处），token-tracker 没有，结论见 reference-projects.md
- 2026-11-30 查 crates.io 包名：`one-hud` 未被占用（`cargo search` 无结果，接口返回 404）
- 2026-11-30 显示设计定稿：[display.md](docs/design/display.md) 重写为规格、配色与字符、参考对比、没采用的做法；新增真实终端预览脚本 `docs/design/display-preview.sh`
- 2026-11-29 安装 Rust 工具链：rustup，minimal 加 rustfmt、clippy，rustc 1.100.1。rustup 在 `~/.zshenv`、`~/.profile`、`~/.bash_profile` 各加了一行加载 `~/.cargo/env`
- 2026-11-29 调研不同登录方式下状态栏字段的差异（订阅、API key、云平台、接 DeepSeek、Antigravity 各种认证方式），结论见 [host-interfaces.md 第五节](docs/research/host-interfaces.md#五不同登录方式下的字段差异)
- 2026-11-30 动手前重新核对两个工具的官方状态栏文档，字段换算写进 [architecture.md 第十节](docs/design/architecture.md#十细项决定)：Claude 官方样例的模型名是 `"Opus"`；Antigravity 额度的 `reset_time` 是 ISO 时间字符串，分组名只出现 `gemini-weekly`；Claude 每行要比 `COLUMNS` 窄至少 4 列
- 2026-11-30 实现第 ① 步：Cargo 项目（`Cargo.toml` 禁用 `unwrap`、`expect`）；`main.rs` 接住崩溃后输出保底的 `one-hud`；`cli.rs` 手写参数解析；`tests/module_rules.rs` 按 architecture.md 第七节检查模块依赖和「读输入、运行命令、写文件」的位置

- 2026-11-30 实现第 ② 步：`snapshot.rs`（统一快照）；`sanitize.rs`（控制字符换成 `?`，字符范围已对照 claude-hud `sanitize.ts` 提交 `936d537`）；`hosts/`（接口、登记列表、Claude 和 Antigravity 的转换）。样本 `tests/fixtures/claude/doc-example.json` 是官方文档的完整样例原文，`tests/fixtures/antigravity/doc-example.json` 按官方字段表和样例值手写。新增依赖 serde_json、jiff（Antigravity 的重置时刻是时间字符串，要解析）

- 2026-11-30 实现第 ③ 步：`render/`（七个显示块、按宽度降级和折行、颜色集中在 `theme.rs`）、`config.rs`（只有 `language`，写错退回默认，默认按 `LANG` 猜）、`statusline.rs` 串起「读输入 → 转换 → 渲染 → 打印」。输出比对测试 `tests/statusline.rs` 覆盖 display.md 六种情况的中英文、60 列和 20 列宽、`NO_COLOR`、读不到时区、官方完整样例、名字里夹控制字符，期望输出在 `tests/expected/`。手写样本统一用 `doc-` 开头

- 2026-11-30 实现第 ④ 步：`git.rs`，查分支、是否有改动、增删行，每条命令超时 1 秒，输出超过 1 MB 丢弃。动手前逐项对照 claude-hud `collector.mjs`、`src/git.ts`（提交 `936d537`），据此把方案里的 `git diff` 改成 `git diff-index`（`git diff` 会改写 `.git/index`），filter 驱动改用 `--show-scope` 查找，已写进 architecture.md 第十节

- 2026-11-30 第 ⑤ 步（部分）：经作者同意，临时把两个工具的状态栏改成「先存下输入再交给 one-hud」，采到 Claude 订阅用户、Antigravity Google AI Pro 各一份真实样本，脱敏后存为 `tests/fixtures/*/subscriber.json`，核对结论见 [host-interfaces.md 第六节](docs/research/host-interfaces.md#六真实样本核对)。作者看了两边真实状态栏的截图，指出 Antigravity 第二行顺序和 Claude 不一致、出现 `3p` 分组、模型名里推理强度写了两遍。原因是真实数据有 `gemini-5h`、`gemini-weekly`、`3p-5h`、`3p-weekly` 四组额度，文档只写了一组。已按作者选择修改：只显示当前模型对应的那组额度，`5h` 带倒计时，模型名去掉末尾和推理强度相同的括号

- 2026-11-30 作者确认修改后的 Antigravity 状态栏正常。两个工具的 `statusLine` 已改回原样：Claude 改回 claude-hud 的命令，和改动前的备份逐字节一致；Antigravity 删掉了这一项。试用期间 agy 自己往配置里加了一个目录，因为只还原 `statusLine` 一项，这条被保留了下来，印证了「卸载只改回 `statusLine`、不整个盖回备份」的规则

- 2026-11-30 调研同类项目怎么安装、更新、卸载（claude-hud、token-tracker、CCometixLine、starship、uv），结论见 [reference-projects.md](docs/research/reference-projects.md#安装更新卸载的做法对比)
- 2026-11-30 安装命令第 ① 步：architecture.md 第六、七、八节写入分发方式和 `setup` / `uninstall` 细则；模块规则调整为「读环境变量、标准输入、当前时间」也允许在 `install/mod.rs`，「运行外部命令」改为检查 `process::Command`、`Command::new`；README 状态改为「开发中，还没有发布」（「从源码安装」一节等第 ③ 步命令做好再写，免得写出还不能用的命令）

- 2026-11-30 安装命令第 ②、③ 步（合并成一次提交：第 ② 步的函数要到第 ③ 步才被调用，单独提交编译器会报「没用到」）：`hosts/` 加安装信息（`display_name`、`config_dir`）；`install/settings.rs` 只改 `statusLine` 一项，保持键顺序、缩进、末尾换行、权限，先写临时文件再替换，`settings.json` 是链接时改它指向的文件；`install/backup.rs` 备份（目录 0700、文件 0600）并从备份找安装前的状态栏；`install/setup.rs`、`uninstall.rs`、`ui.rs`（中英文提示）、`mod.rs`（共用部分）；`cli.rs` 加 `setup`、`uninstall` 子命令，`main.rs` 改为返回退出码。`install/mod.rs` 一度写到 370 行，按约定拆成 `setup.rs`、`uninstall.rs`，已同步 architecture.md 第六节。README 补「安装」一节
- 实现中补的一条规则：setup 新建配置文件时也存一份空配置 `{}` 当备份，卸载时才能如实提示「安装前没有状态栏」，而不是「没找到备份」
- 2026-11-30 按作者意见去掉 `--replace`：已有别的状态栏时，在终端里逐个问「换成 one-hud 吗？」，直接回车 = 替换；`--yes` 改为「不提问、全部用默认答案」；被脚本调用又没加 `--yes` 时跳过并提示在终端里运行 `one-hud setup`。architecture.md 第八节、README 已同步

- 2026-11-30 安装命令第 ④ 步第一轮实测（作者电脑，Ghostty）：`cargo install --path .` 后作者运行 `one-hud setup`，两个工具都写成 `~/.cargo/bin/one-hud --host=…`，备份目录 0700、文件 0600；`one-hud uninstall` 后两个工具的配置都和安装前逐字节一致；作者在删除提问答 y，程序和 `~/.config/one-hud` 被删除。作者指出两个问题：setup 要按两次 y（「替换吗」+「继续」），以及没法只卸载其中一个工具
- 2026-11-30 据此改为编号挑选（作者从「编号选择」和「方向键打勾」里选定前者）：setup、uninstall 都列带编号的清单，只问一个问题，直接回车 = 全部、输入编号只选部分、0 取消、看不懂重问、Ctrl-D 算取消；uninstall 只在所有工具都不再用 one-hud 时才问删除程序（配置文件读不出来但写着 one-hud 的也算在用）。architecture.md 第八节、README 已同步

- 2026-11-30 英文界面实测（作者电脑）：setup 选 English 后全程英文，uninstall 回车删除了程序和配置目录，两个工具的配置逐字节还原。之后按作者要求把本机 one-hud 清理干净（含 cargo 的安装记录），留给发版后从零模拟真实安装
- 2026-11-30 发版第 ① 步：CLAUDE.md 登记 `install.sh`、`CHANGELOG.md`、`scripts/release.sh`、`dist/`；architecture.md 第八节写入「不做认证」的取舍和发版流程；新增 `CHANGELOG.md`（v0.1.0）
- 2026-11-30 安装命令第 ④ 步第二轮实测（作者电脑）：编号挑选版本，作者 setup 回车全选、uninstall 回车全选，两个工具的配置都和安装前逐字节一致。作者指出删除提问直接回车没删，期望回车 = 删除；已改为 `[Y/n]`：只在所有工具都已还原时才问，`--yes` 按默认答案彻底卸载，被脚本调用又没加 `--yes` 时不删。**安装命令四步全部完成**

- 2026-11-30 发版第 ② 步：`install.sh`（下载最新版、用 `.sha256` 核对、装到 `~/.local/bin/one-hud`、能拿到终端时用 `< /dev/tty` 运行 setup、PATH 不含 `~/.local/bin` 时只打印要加的那一行）；README「安装」改为一行命令，补「手动下载」（含被系统拦截时的放行办法）和「从源码安装」

- 2026-11-30 发版第 ③ 步：装了 Intel 芯片的编译目标（`rustup target add x86_64-apple-darwin`）；`scripts/release.sh` 的 `build`、`publish` 两步。实现中修了两处：芯片检查的匹配规则把两个名字中间的空格算了两遍，两种都在也报缺少；macOS 自带的 bash 3.2 会把变量后面紧跟的中文标点当成变量名的一部分，改用 `${变量}` 写法

- 2026-11-30 发版第 ④ 步：经作者同意运行 `scripts/release.sh publish`，推送 `main`（18 个提交）和 tag `v0.1.0`，**发布 GitHub Release v0.1.0**：<https://github.com/wangwren/one-hud/releases/tag/v0.1.0>

- 2026-11-30 作者实测安装命令一直没反应：`raw.githubusercontent.com` 国内不走代理连不上（作者终端没开全局代理，只有 `claude()`、`agy()` 函数带代理）。改为 `install.sh` 随 Release 上传、安装命令走 `github.com` 的 Releases 地址；安装脚本下载加 10 秒连接超时和代理提示

- 2026-11-30 发版第 ⑤ 步：作者从零按真实用户方式安装（带代理运行 README 的一行命令），装到 `~/.local/bin/one-hud`，Claude 和 Antigravity 都已配置，状态栏显示正常。**发版五步全部完成**

- 2026-11-30 README 重写：中文 `README.md` 加英文 `README.en.md`，结构参考 claude-hud、tt（徽章、截图、功能亮点、显示效果表格、安装、支持的工具、架构）；截图用 `scripts/readme-demo.sh` 生成真实样例，作者在 Ghostty 里截了平时、额度快满、Antigravity 三种的中英文共 6 张，放在 `docs/images/`。中途修了截图脚本取窗口宽度的错误：`$(tput cols)` 量不到终端，退回 80 列，导致截出来的内容被省掉，改用 `stty size </dev/tty`

## 进行中

- 无

## 下一个会话从这里开始

1. **先读**：CLAUDE.md → 本文件 → [architecture.md](docs/design/architecture.md)（重点第五至十节）→ [display.md](docs/design/display.md)（第一、二节）。显示效果在终端里运行 `bash docs/design/display-preview.sh` 看，浏览器里的样例只做示意
2. **本轮方案的五步**（见「当前阶段」），每步做完跑通 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`，更新本文件，提交一次（不推送）
   - ③ 渲染：输出比对测试放 `tests/statusline.rs`，期望输出放 `tests/expected/`，颜色控制码换成能读的标记；改了显示规则后运行 `UPDATE_EXPECTED=1 cargo test` 重新生成，再逐个检查差别。作者在 Ghostty 里对照：先 `bash docs/design/display-preview.sh`，再 `cargo build --release && for f in tests/fixtures/*/doc-*.json; do h=$(basename $(dirname $f)); echo "== $f"; COLUMNS=$(tput cols) ./target/release/one-hud --host=$h < $f; done`（样本里的时刻固定在 2026-11-30，所以重置时刻可能显示为已过去而不出现）
   - ④ git：做法照 claude-hud `collector.mjs`（提交 `936d537`），实现时逐行对照源码
   - ⑤ 采集真实样本：要临时把工具的状态栏改成 `tee <采样文件> | one-hud --host=...`，会改作者的工具配置，先问作者，采完立即还原
3. **安装命令**：按 architecture.md 第八节细则做，四步见「当前阶段」。第 ④ 步要改作者的工具配置，先问作者；问答需要真实终端，让作者在自己的终端里运行
4. **发版**：五步见「当前阶段」；第 ④ 步公开发布前再问作者；不做苹果认证
5. **环境**：Rust 1.100.1 装在 `~/.cargo/bin`，新开的终端已在 PATH 里（Claude Code 的命令行里要先 `source ~/.cargo/env`）；本仓库的提交身份已设成 GitHub 隐私邮箱（见 CLAUDE.md「开源约定」），换电脑 clone 后要重设；HTML 阅读版脚本 `scripts/docs-html/` 只在作者本机，不入库

## 待办

- 视反馈加苹果签名认证（作者有开发者账号；要点已核对，见 architecture.md 第八节）
- 暂不做（2026-11-30，作者没有这些环境）：采 Claude 用 API key、Claude 接 DeepSeek、Antigravity 用第三方模型的真实样本。这几种情况目前只按官方文档和推断处理：API key 用户没有额度块；接 DeepSeek 时模型名、上下文窗口大小、费用怎么报不确定；Antigravity「按模型名选额度组」没在第三方模型上验证过。有用户反馈或作者有了环境再补
- 确认 Antigravity 订阅用户会不会出现 `cost` 字段（2026-11-30 的 Pro 样本里没有）
- 确认 Antigravity `terminal_width` 要不要像 Claude 一样留几列余量（文档未写明）
- 核对 Codex 是否支持 `[tui] status_line_provider`（ccusage 文档提到，与「Codex 不能接管」冲突），看 Codex 官方文档
- 核对 Claude Code 的 `subagentStatusLine` 设置（CCometixLine README 提到，官方文档还没核对）
- 确认 Antigravity 的 settings.json 是否允许写注释（允许的话，普通 JSON 库读写会丢注释）

## 后续版本候选

作者可能会做，还没排进计划：

- **读 Claude 会话记录**，显示正在执行的工具、子代理、待办进度、含缓存拆分的 Token 累计，效果参考 claude-hud（读取逻辑在它的 `transcript.js`）。动手前要先解决：增量读取和缓存；格式没有官方说明，工具升级后可能失效；Antigravity 会话记录的格式还没确认，要先取一份样本

## 阻塞

无

## 最近验证

- 2026-11-30 发布后核对：`gh release view` 显示 v0.1.0 非草稿、非预发布，两个文件都在；从「最新版本」固定链接下载的压缩包和本地打包的逐字节一致、校验通过；`raw.githubusercontent.com` 上的 `install.sh` 和本地一致
- 2026-11-30 `scripts/release.sh build`：fmt、clippy、测试全过；合成的程序 `lipo -archs` 为 `x86_64 arm64`，`codesign -dv` 显示 `Mach-O universal`、`Signature=adhoc`，`--version` 为 `one-hud 0.1.0`；压缩包校验通过、里面只有 `one-hud`；用这个压缩包经 `install.sh`（`file://`）安装成功、没有隔离标记、跑状态栏正常。`publish` 回答 no 试运行：待办事项和取自 CHANGELOG 的说明都正确，没打 tag、没推送。推送前扫描仓库：没有本机路径、真实邮箱、会话 ID，提交作者都是 GitHub 隐私邮箱
- 2026-11-30 `install.sh`：`sh -n` 语法检查通过；用本地编译的程序打成 `one-hud-macos.tar.gz` 加 `.sha256`，以 `ONE_HUD_DOWNLOAD_BASE=file://…` 在假用户主目录里走了六种情况：没有终端时安装并按默认配置（不提问）；假终端里模拟 `cat install.sh | sh`，照样提问，选 1 中文、只配 2 → Claude 没动；重跑即更新，已配置的显示「不动」；校验值不对 → 停止、不安装、退出码 1；下载地址不存在 → 报错、退出码 1；临时目录都已清理
- 2026-11-30 删除提问改为回车 = 删除：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 无警告，`cargo test` 92 个测试全过。用程序副本（放在假用户主目录的 `~/.local/bin/one-hud`，免得删掉编译出来的程序本身）走了三种情况：假终端里 setup、uninstall、删除提问都回车 → Claude 配置逐字节还原，程序和 `~/.config/one-hud` 都已删除；`uninstall --yes` → 彻底卸载；不在终端里又没加 `--yes` → 程序保留，只打印删除命令。`tests/install.rs` 开头注明不要在测试里运行 `uninstall --yes`
- 2026-11-30 编号挑选：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 无警告，`cargo test` 92 个测试全过（新增：挑选回答解析、提问文字、「还有工具读不出来但写着 one-hud 时不提删除程序」）。用假终端逐句回答走了五种情况：setup 只选 2 → Claude 没动；再 setup 回车 → Claude 被替换，已配置的 Antigravity 不编号；uninstall 先输错再选 1 → 重问一次，Claude 逐字节还原，提示 Antigravity 还在用、不问删除程序；再 uninstall 回车 → Antigravity 逐字节还原，删除提问回车不删；setup 输 0 → 两边都没动
- 2026-11-30 去掉 `--replace` 后：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 无警告，`cargo test` 89 个测试全过。在终端里逐个提问的流程自动测试覆盖不到（测试里标准输入不是终端），用 Python 开假终端、看到提问再逐句回答走了一遍：选语言 1 后全程中文；替换问题回车 → 替换，随后 uninstall 两次回车 → Claude 配置和安装前逐字节一致、程序没被删；替换问题答 n → Claude 配置没动。注意：用 macOS 的 `script` 命令一次把全部回答塞进去会错位一格，不能用它测
- 2026-11-30 安装命令第 ②、③ 步：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 无警告，`cargo test` 88 个测试全过。`tests/install.rs` 11 项直接运行程序：已有别的状态栏时默认跳过且文件逐字节不变；`--replace` 后只换了 `statusLine`，4 空格缩进、键顺序、权限 0644 不变，备份 0600、备份目录 0700；随后 `uninstall` 文件和 setup 前逐字节一致；安装后用户改的设置卸载时保留；新建、带注释、重复运行、程序换位置（保留 `padding`）、链接、`CLAUDE_CONFIG_DIR`、`config.toml` 生成与保留、没有工具、没有 `HOME` 都覆盖。用假的用户主目录手动运行看过中文提示的排版
- 2026-11-30 真实样本：两个工具的状态栏命令带参数、前面接管道都能正常运行，作者截图里两边都正常显示两行。修改 Antigravity 额度分组和模型名后，`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 无警告，`cargo test` 63 个测试全过；新增两份真实样本的输出比对，原有 16 份期望输出没有变化。用最新采到的 Antigravity 输入重跑，第二行变成 `Context … 2% │ 5h … 0% resets 07:00 (4h 38m) │ Weekly … 6% resets Wed 23:18`
- 2026-11-30 第 ④ 步：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 无警告，`cargo test` 60 个测试全过。`tests/git.rs` 在临时目录建真实仓库，测干净、有改动、只有新文件、没在分支上、还没有提交、不是仓库；另有两项安全测试：先用普通 git 命令确认仓库配置里的 filter 驱动和 fsmonitor 确实会执行命令，再确认 one-hud 查的时候不执行；查完 `.git/index` 的内容和修改时间都没变。耗时（发布版，含 git，每次运行）：one-hud 仓库约 25 毫秒，Homebrew 仓库（3428 个文件）约 35 毫秒，临时造的 5 万个文件的仓库约 167 毫秒
- 2026-11-30 第 ③ 步：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 无警告，`cargo test` 45 个测试全过。16 份期望输出逐份对照 display.md 检查过，60 列宽的降级结果和 display.md 情况 6 的样例一致。直接运行程序：5 组参数 × 8 种坏输入（空、非 JSON、数组、null、类型不对、二进制、官方样例等），退出码全为 0、输出都不为空。发布版程序 1.2 MB，不进 git 仓库时连续运行 100 次共 0.31 秒
- 2026-11-30 第 ② 步：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 无警告，`cargo test` 24 个测试全过。覆盖：两份官方样例的完整转换结果；空输入、字段为 null、类型不对时只少对应一项；名字里的控制字符被替换；Antigravity 停用的、只有剩余数量的额度分组被跳过
- 2026-11-30 第 ① 步：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 无警告，`cargo test` 8 个测试全过；`echo '{}' | one-hud --host=claude` 输出 `one-hud`、退出码 0；`--version`、`--help` 正常。改文档后重新生成 HTML 阅读版 7 份，Markdown 相对链接检查无失效
- 2026-11-29 文档阶段，没有代码可验证。接口字段来自官方文档页面（链接见 host-interfaces.md），还没有用真实输入数据核对过
- 2026-11-29 HTML 阅读版：用 macOS 自带 bash 3.2 运行 build.sh 成功，生成 4 份文档；站内链接和锚点检查 0 个失效；用无界面 Chrome 截图确认浅色、深色渲染正常
- 2026-11-29 新增架构文档、补充调研后重新生成 HTML 阅读版，5 份文档，站内链接和锚点检查 0 个失效
- 2026-11-29 架构图：HTML 阅读版里以内嵌图片显示，无界面 Chrome 截图确认浅色、深色模式下文字和箭头都清楚、没有重叠
- 2026-11-29 README 与架构图更新后重新生成 HTML 阅读版，6 份文档，站内链接和锚点检查 0 个失效；项目文件扫描未发现个人路径、邮箱
- 2026-11-29 加入 LICENSE、更新 README 与 CLAUDE.md 后重新生成 HTML 阅读版，6 份文档，站内链接和锚点检查 0 个失效
- 2026-11-30 显示字符：作者在 Ghostty、iTerm2、「终端」App 里运行预览脚本实测，`▰▱`、`⏱️` 有问题，`■□`、`│`、`◔` 三处一致；`display-preview.sh` 用 macOS 自带 bash 3.2 语法检查和干跑通过
- 2026-11-29 Rust 工具链：`rustc`、`cargo`、`cargo clippy`、`cargo fmt` 的版本命令都正常输出（rustc 1.100.1、cargo 1.100.1、clippy 0.1.100、rustfmt 1.11.0）
