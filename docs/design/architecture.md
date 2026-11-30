# 架构设计

> 状态：已定，进入实现，最后更新 2026-11-30。标「已定」的是和作者确认过的；标「建议」的还没确认，实现前要先定下来。接口事实见 [host-interfaces.md](../research/host-interfaces.md)，参考项目见 [reference-projects.md](../research/reference-projects.md)。

## 一、one-hud 做什么

各工具每次刷新时把会话数据交给 one-hud，one-hud 换算成统一的样子，打印几行文字，由工具显示在输入框下方。

数据有三种来源：

| 来源 | 例子 | 第一版 |
|---|---|---|
| 工具交过来的 JSON | 模型、上下文用量、额度、费用 | 用，主要来源 |
| one-hud 自己查 | git 分支、有没有未提交的改动 | 用 |
| 工具写在本地的会话记录 | 正在执行的工具、子代理、待办、Token 累计 | 不用（已定），以后可能做 |

主要工作量不在显示，而在「统一」：两个工具的字段名不同、额度方向相反、终端宽度来源不同，要换算成同一种结构，再用同一份配置、同一套样式显示。

## 二、架构图（已定）

![one-hud 架构图](architecture.svg)

- **上半部分是每次刷新**：工具启动 one-hud，`statusline.rs` 把 JSON 交给 `hosts/` 里对应工具的文件，换成统一快照 `Snapshot`；`git.rs` 补进分支信息；`render/` 按显示配置排成几行文字打印出来
- **下半部分是安装**：`install/` 向 `hosts/` 问清楚各工具装没装、配置文件在哪，先备份原配置，再只改状态栏一项
- **绿色虚线是最重要的边界**：转换成 `Snapshot` 之后，后面的代码不再知道是哪个工具调用的。接新工具只动边界左边，显示逻辑一行不改
- 虚线框是 one-hud 之外的东西：工具、用户、用户电脑上的文件

## 三、运行方式（已定）

这是两个工具官方唯一提供的接入方式：用户在工具配置里写一条命令，工具在会话开始、新的助手消息到达、代理状态变化等时机运行它，通过标准输入传入 JSON。具体触发时机见 [host-interfaces.md 第二节](../research/host-interfaces.md#二配置与运行规则对照)。

每次刷新的流程：

```
工具（Claude Code / Antigravity）
  │  启动 one-hud，标准输入传入会话 JSON
  ▼
① 入口   从命令参数得知是哪个工具调用的；读 one-hud 自己的配置文件，写错了就用默认值
  ▼
② 转换   对应工具的模块把 JSON 换成统一快照；额度方向、时间单位、宽度来源、空值在这一步统一
  ▼
③ 补查   工具不给的数据自己查：第一版只有 git 分支和未提交改动，设超时
  ▼
④ 渲染   所有工具共用一个渲染器：快照 + 配置 + 终端宽度 + 当前时间 → 几行文字
         只做计算，不读文件、不运行命令，可以用固定输入比对输出来测试
  ▼
⑤ 输出   按宽度截断后打印；任何错误都至少输出一行，退出码固定为 0
```

两次刷新之间屏幕内容不变：用时、当前时间、5 小时额度的倒计时显示的都是上次刷新时的值，不操作时会停住（见第十节「不设定时刷新」）。

## 四、入口参数（已定）

同一个程序被多个工具调用，要知道这次是谁调用的，才能用对应的模块解读 JSON。Claude Code 传来的 JSON 里没有表明身份的字段（Antigravity 有 `product`），所以安装时把工具名写进命令参数：

```jsonc
// ~/.claude/settings.json
"statusLine": { "type": "command", "command": "~/.local/bin/one-hud --host=claude" }

// ~/.gemini/antigravity-cli/settings.json
"statusLine": { "type": "command", "command": "~/.local/bin/one-hud --host=antigravity" }
```

- 用安装脚本装的程序固定在 `~/.local/bin/one-hud`（见第八节）；自己编译安装的，写的是程序实际所在的位置
- 参数由安装程序写入，用户不用手敲
- 两个工具都把命令交给 shell 执行，所以可以带参数：Claude Code 官方说明「The `command` field runs in a shell」，Antigravity 官方说明用 `sh -c` 执行。Antigravity 文档没有带参数的示例，接入时实测一次

## 五、模块划分（已定）

每个工具一个模块，负责三件事：

| 职责 | 说明 |
|---|---|
| 识别 | 本机装没装这个工具，看配置目录。Claude 看 `~/.claude`（设了 `CLAUDE_CONFIG_DIR` 就看它指向的目录）；Antigravity 看 `~/.gemini/antigravity-cli/`，不能只看 `~/.gemini`，Gemini CLI 也用这个目录 |
| 转换 | 把这个工具的 JSON 换成统一快照 |
| 安装信息 | 配置文件在哪、状态栏一项写什么。真正的备份、写入、还原由 `install/` 统一做 |

所有工具共用：渲染器、one-hud 自己的配置、文字清洗、git 查询、安装流程（扫描、列清单、确认、备份）。

接入新工具 = 新增一个模块 + 在登记列表加一行 + 补一份真实输入样本，其他代码不动。

另外两条约束：

- **不做插件系统**，即不在运行时加载外部写的代码。新工具直接在仓库里加模块。插件系统要多维护一套加载机制和版本兼容，两三个工具撑不起这个成本
- **「数据怎么进来」和「数据怎么换算」分开写**。Codex 可能由一个常驻进程提供状态栏（待核对，见 [ROADMAP.md](../../ROADMAP.md) 待办），和「每次刷新启动一次」不同。分开后，以后加新的进入方式，换算部分照样复用

## 六、目录结构（已定）

```
one-hud/
├── Cargo.toml              依赖、编译选项、clippy 检查规则（都写在这里，不另建配置文件）
├── Cargo.lock              锁定依赖版本，入库
├── README.md               项目介绍、架构图；有可用版本后补使用方式
├── LICENSE                 MIT
├── CLAUDE.md
├── ROADMAP.md
├── docs/
│   ├── design/             设计方案：本文件、architecture.svg
│   └── research/           调研结论
├── scripts/
│   └── docs-html/          生成 HTML 阅读版（作者本地工具，不入库）
├── src/
│   ├── main.rs             程序入口：调用 lib，最外层接住 panic。只有几行
│   ├── lib.rs              声明各模块，供 main.rs 和集成测试使用
│   ├── cli.rs              解析命令行参数（手写，不引第三方库）
│   ├── statusline.rs       状态栏命令的流程：读输入 → 转换 → 补查 → 渲染 → 打印
│   ├── snapshot.rs         统一快照：只有数据结构，没有逻辑
│   ├── config.rs           one-hud 自己的配置：读取、默认值、写错回退
│   ├── git.rs              查 git 分支和未提交改动，带超时
│   ├── sanitize.rs         清洗外来文字里的终端控制字符
│   ├── hosts/              每个工具一个文件
│   │   ├── mod.rs          工具接口定义 + 登记列表
│   │   ├── claude.rs       Claude Code：识别、转换、安装信息
│   │   └── antigravity.rs  Antigravity：同上
│   ├── render/             渲染：只计算，不读文件、不运行命令
│   │   ├── mod.rs          对外只暴露一个 render 函数
│   │   ├── layout.rs       把显示块拼成行，按宽度截断
│   │   ├── width.rs        计算显示宽度（中文、emoji 占 2 列）
│   │   ├── format.rs       百分比、金额、时间的写法
│   │   ├── theme.rs        颜色与符号
│   │   └── blocks/         每个显示块一个文件
│   │       ├── mod.rs
│   │       ├── model.rs    模型与推理强度
│   │       ├── context.rs  上下文用量
│   │       ├── quota.rs    额度与重置时间
│   │       ├── cost.rs     费用
│   │       ├── elapsed.rs  用时
│   │       ├── now.rs      当前时间
│   │       └── repo.rs     项目名与分支
│   └── install/            setup、uninstall 两个命令
│       ├── mod.rs          两个命令共用的部分：读环境变量、标准输入、当前时间，找工具，问答，备份后写入
│       ├── setup.rs        setup 流程：选语言 → 扫描 → 列清单 → 确认 → 写入
│       ├── uninstall.rs    uninstall 流程：找出安装前的状态栏 → 列清单 → 确认 → 还原 → 问是否删除程序
│       ├── backup.rs       备份，按工具列出备份，找出安装前的状态栏
│       ├── settings.rs     改工具的 settings.json：只动 statusLine 一项，其余内容、键顺序、缩进、权限不变
│       └── ui.rs           问答（Y/n、选语言）和中英文提示文字
└── tests/
    ├── fixtures/           输入样本：真实样本脱敏后入库；照官方文档手写的叫 doc-example.json 等，和真实样本区分
    │   ├── claude/         订阅、API key、接 DeepSeek 各一份
    │   └── antigravity/
    ├── expected/           期望输出；改了显示，审查时能看到前后差异
    ├── statusline.rs       端到端：样本输入 → 实际输出，与 expected/ 比对；另外直接运行程序，测各种坏输入下退出码为 0、输出不为空
    ├── module_rules.rs     检查第七节的模块依赖规则
    ├── git.rs              在临时目录里建真实的 git 仓库，测分支、改动、增删行，以及仓库配置里的命令不会被执行
    └── install.rs          安装与卸载：在临时目录里模拟各工具的配置
```

几条约定：

- **文件名就是职责**，一个文件只做一件事。超过约 300 行，先看能不能拆
- **只为已有的东西建文件**：第一版用不到的显示块（时长、代码增删行数、PR 等）等要做时再加，不预先建空文件
- **两处容易混的命名**：期望输出目录叫 `expected/` 而不叫 snapshots，免得和 `Snapshot` 混淆；显示项目与分支的块叫 `repo.rs`，免得和查 git 的 `git.rs` 重名
- **测试放哪**：只测单个文件内部逻辑的，写在该文件底部的 `#[cfg(test)]` 里（Rust 的惯例）；跨模块、走完整流程的，放 `tests/`

## 七、模块依赖规则（已定）

依赖只能朝一个方向，下表的「不能用」是硬规则：

| 模块 | 可以用 | 不能用 |
|---|---|---|
| `snapshot.rs`、`sanitize.rs`、`config.rs` | 只用标准库和第三方库 | 任何本项目模块 |
| `hosts/` | snapshot、sanitize | render、git、install |
| `git.rs` | snapshot、sanitize | hosts、render、install |
| `render/` | snapshot、config | **hosts**、git、install |
| `statusline.rs` | hosts、git、render、config | install |
| `install/` | hosts | render、git、statusline |
| `main.rs`、`cli.rs` | statusline、install | — |

`render/` 不能用 `hosts/`，这是解耦的关键：渲染器看不到是哪个工具在调用。

和外界打交道的地方也固定下来，其余代码只做计算：

- 读标准输入、环境变量、当前时间：只在两个命令的入口 `statusline.rs` 和 `install/mod.rs`，每次运行只读一次，再作为参数往下传
- 运行外部命令：只在 `git.rs`（检查 `process::Command`、`Command::new` 这两种写法；`main.rs` 用 `std::process::ExitCode` 返回退出码不算）
- 写文件：只在 `install/`
- 所有路径都从传进来的用户主目录推出来，模块里不直接读 `HOME`。这样测试可以在临时目录里跑，碰不到真实配置

用测试把规则固定下来（`tests/module_rules.rs`）：按上表和上面三条逐个检查源码文件，例如 `render/` 的代码里不出现 `crate::hosts`、`crate::git`、`std::fs`、`std::process`。违反就测试失败，不靠人记。按文本查，`use std::{fs, ...}` 这种合并写法查不出来，写代码时不用这种写法引入这几个模块。

新增文件或改变依赖方向，先改本节和第六节。

## 八、安装流程（已定）

分两步，可以用一条命令串起来：

1. 把 one-hud 程序装到固定位置。升级时路径不变，各工具的配置就不用重写
2. 运行 `one-hud setup`：选一次显示语言 → 扫描本机装了哪些工具 → 列出清单 → 用户确认一次 → 备份原配置 → 写入

**分发方式**（2026-11-30 和作者定，同类项目的做法见 [reference-projects.md](../research/reference-projects.md#安装更新卸载的做法对比)）：

- 每个版本在 GitHub Releases 放一个同时支持 Apple 芯片和 Intel 芯片的程序 `one-hud-macos.tar.gz`，加一个校验文件 `.sha256`。文件名不带版本号，「最新版本」固定链接（`…/releases/latest/download/<文件名>`）才能一直有效
- **第一版不做苹果签名认证**（作者 2026-11-30 定）：程序只带 Rust 编译时自动加的临时签名（`codesign -dv` 显示 `Signature=adhoc`），Apple 芯片要求至少有这个签名才能运行。用 curl 下载的文件不带隔离标记，系统不检查（本机实测），一行命令安装不受影响；用浏览器手动下载的，第一次运行会被系统拦截，要去「系统设置 → 隐私与安全性」放行，或运行 `xattr -d com.apple.quarantine ~/.local/bin/one-hud`，README 写明。以后视反馈再加认证，只改发版脚本，安装脚本和下载地址不变。认证要点已按 Apple 文档核对：要 Developer ID Application 证书、开启强化运行保护（`--options runtime`）、带时间戳（`--timestamp`）、打成 zip 用 `notarytool submit --wait` 提交；单独的程序文件没法附上认证结果，用户第一次运行时系统联网查
- `install.sh`：从「最新版本」固定链接下载，用 `.sha256` 核对，放到 `~/.local/bin/one-hud`，再运行 `one-hud setup`。能拿到终端时用 `< /dev/tty` 接上提问；`~/.local/bin` 不在 PATH 里时只打印要加的那一行，不自动改用户的 shell 配置。下载连接 10 秒连不上就放弃（重试 2 次，最多半分钟左右报错），并提示可以设置代理再试，不会一直卡着。设 `ONE_HUD_VERSION` 装指定版本，设 `ONE_HUD_DOWNLOAD_BASE` 换下载地址（测试用，支持 `file://`）。不想运行脚本的用户可以从 Releases 手动下载
- **`install.sh` 本身也随每个 Release 上传**，安装命令是 `curl -fsSL https://github.com/wangwren/one-hud/releases/latest/download/install.sh | sh`（2026-11-30 改）。原来用的 `raw.githubusercontent.com` 在国内不走代理完全连不上，作者实测时命令一直卡着没有输出；`github.com` 的 Releases 地址直连能通，但速度时好时坏（实测压缩包分别用了 27 秒和 4 秒）
- 更新：重跑同一条安装命令，新版覆盖同一个位置，工具配置不用动
- 暂不做：自己更新自己的命令、后台检查新版本（后者违反「渲染不联网」）、Homebrew、crates.io、Windows、GitHub Actions 自动发版

**发版流程**（`scripts/release.sh`，作者本机运行）：

1. `scripts/release.sh build`：检查在 `main` 分支、没有未提交的改动、版本号对应的 tag 还不存在、`CHANGELOG.md` 里有这个版本 → 跑格式、clippy、测试 → 分别编译 Apple 芯片和 Intel 芯片两个版本，用 `lipo` 合成一个 → 用 `codesign --force --sign -` 重新加临时签名并核对 → 打包到 `dist/`
2. `scripts/release.sh publish`：列出将要做的事，再确认一次，然后推送 `main`、打 tag 并推送、用 `gh release create` 建 Release 并上传两个文件，说明取自 `CHANGELOG.md`

清单示意：

```
发现 2 个工具：
  1) Claude Code      已有状态栏（bash -c 'exec node ~/.claude/plugins/ca…）→ 替换，原配置会先备份
  2) Antigravity CLI  未配置状态栏 → 配置
要配置哪些？直接回车 = 全部；只配部分就输入编号，如 2；输入 0 取消 [1,2]:
```

规则：

- 已经有状态栏配置的工具，在终端里运行时列在清单里由用户挑选；没法提问时跳过，不静默覆盖
- `setup` 可以反复运行：只配置新发现的工具，已配置的不动
- 改配置文件只动状态栏一项，其余内容原样保留
- 备份存整个原文件，文件名带工具名和时间（如 `claude-settings.json.20261129-1930.bak`），多次安装不互相覆盖
- `one-hud uninstall` 只把各工具的 `statusLine` 一项改回安装前的样子，安装前没有这一项就删掉；不用备份盖回整个文件，免得冲掉用户安装之后改的其他设置。整个原文件留着备份，出事时可手动找回
- `setup` 时还没有 one-hud 配置文件，就生成一份带注释的默认配置；已有的不动

细则（2026-11-30）：

- **命令**：`one-hud setup [--yes]`、`one-hud uninstall [--yes]`。`--yes` 表示不提问、全部用默认答案，留给想全自动安装的人。原先的 `--replace` 已去掉：作者指出普通用户不会知道这个参数（2026-11-30）
- **语言**：`config.toml` 已存在就用里面的语言、不再问，所以重跑安装脚本更新时不会再问；不存在才问一次（默认按 `LANG` 猜）。选语言之前的提示用 `LANG` 猜出的语言
- **清单里每个工具的动作**：没装不列；`settings.json` 读不出来（比如写了注释）跳过，并打印需要手动加的那一段；没有状态栏 → 配置；已经是 one-hud 且路径相同 → 不动；已经是 one-hud 但路径变了 → 更新路径；是别的状态栏 → 见下一条
- **已有别的状态栏时**：在终端里运行，列进带编号的清单，标明「替换，原配置会先备份」，和其他工具一起挑选；加 `--yes` 按默认答案替换；标准输入不是终端、又没加 `--yes` 时（被脚本调用，没法表态）跳过，不列编号，并提示「要替换，请在终端里运行 `one-hud setup`」。安装脚本用 `curl … | sh` 运行时，会把提问接到终端上（`one-hud setup < /dev/tty`），一行命令安装照样会问
- **挑选**（2026-11-30 作者定，替换原来「逐个问替换 + 再问继续」的两次确认，也解决「只想卸载其中一个工具」）：setup、uninstall 都把要改动的工具列成带编号的清单，只问一个问题：直接回车 = 全部；输入编号只选部分（如 `2`，多个用逗号或空格分开）；输入 `0` 取消；看不懂的输入重新问；按 Ctrl-D 结束输入也算取消。不用改动的工具（已在用 one-hud、配置文件读不出来）照样列出，但不编号。只有一个工具时提示里省掉「只选部分」。加 `--yes` 或标准输入不是终端时不问，全选。不用方向键打勾：Rust 标准库做不到逐键读取，要引第三方交互库或自己写底层终端控制，为一次性的设置不值得
- **写入**：只改 `statusLine` 一项，值为 `{"type": "command", "command": "<程序路径> --host=<工具名>"}`；保持原来的键顺序、缩进、末尾换行和文件权限；先写临时文件再改名替换；`settings.json` 是链接时写到它指向的真实文件，链接保留；目录在、文件不在时新建，权限 0600
- **程序路径**：取程序自己所在的位置，在用户主目录下的写成 `~/...`，配置里不出现用户名；有空格或特殊字符时写成加单引号的完整路径
- **判断是不是 one-hud**：命令里同时有 `one-hud` 和 `--host=<工具名>`
- **备份**：放 `~/.config/one-hud/backups/`，文件名 `<工具名>-settings.json.<年月日-时分秒>.bak`，同一秒重复加 `-2` 等后缀；目录权限 0700、文件 0600，因为 Claude 的配置里可能有用户写在 `env` 里的密钥。setup 和 uninstall 改文件前都先备份
- **卸载时安装前的状态栏从哪来**：这个工具最近一份「状态栏不是 one-hud」的备份里的 `statusLine`；那份备份里没有这一项就删掉；一份备份都没有时只删掉 one-hud 的配置，并提示备份目录。不另建记录文件
- **卸载最后**：所有工具都不再用 one-hud 时（还原完重新检查一遍，配置文件读不出来的也当作可能还在用），才问是否同时删除程序和 `~/.config/one-hud/`（含备份），直接回车 = 删除（2026-11-30 作者实测后定：和其他提问一样「回车 = 继续做下去」；这时所有工具都已还原，备份用不上了，有还原失败的根本不会问）；加 `--yes` 按默认答案删除，即彻底卸载；不在终端里运行、又没加 `--yes` 时没法确认，不删，只打印删除用的命令。还有工具在用 one-hud 时不问，只提示程序保留，免得删了程序让那个工具的状态栏坏掉
- **退出码**：`setup`、`uninstall` 成功返回 0，失败返回 1 并打印原因；状态栏命令仍然任何情况都返回 0

## 九、平台（已定）

第一版只支持 macOS。作者只有 Mac，Windows、Linux 无法验证，暂不做。各工具在 Windows 上的执行方式差异记录在 host-interfaces.md，以后支持时再看。

## 十、细项决定

已定：

- **第一版不读会话记录**（2026-11-29）。模型、上下文、额度、费用、时长来自官方 JSON，分支来自 git，够第一版用。读会话记录要维护缓存，格式没有官方说明，Antigravity 的格式也没确认。以后可能做，见 [ROADMAP.md](../../ROADMAP.md)「后续版本候选」
- **快照收两个工具字段的总和，每项都允许为空**（2026-11-29）。某个工具没给的项为空，对应的显示块就不显示。意思相同、格式不同的合成一种，例如额度统一成「额度窗口」：名称 + 已用比例 + 重置时刻。文档要写明每个显示块支持哪些工具。「总和」指概念取两边的并集；第一版显示用不到的字段（会话名、PR、子代理等）不收进快照
- **字段换算**（2026-11-30，按官方文档样例核对，还没用真实样本核对）。JSON 先读成通用的 JSON 值，再按路径逐个取字段，某个字段类型不对只少显示一项，不会整份读不出来。
  - Claude：模型 `model.display_name`（官方样例是 `"Opus"`，照原样显示，不拼版本号）、推理强度 `effort.level`、用时 `cost.total_duration_ms`、费用 `cost.total_cost_usd`、上下文 `context_window.used_percentage`、额度 `rate_limits.five_hour` / `seven_day`（`used_percentage` 0–100，`resets_at` 秒级时间戳）。`spend_limit`（网关用户的花费上限）显示设计里没有，第一版不读。可用宽度 = 环境变量 `COLUMNS` − 4（官方要求每行比终端窄至少 4 列，否则被截断）
  - Antigravity：模型 `model.display_name`，推理强度 `model.effort`，`model` 为 null 时没有模型块；真实样本的模型名自带推理强度（`Gemini 4 Neon (High)`），末尾括号里的内容和推理强度相同时去掉括号，和 Claude 的写法统一成 `Gemini 4 Neon high`。费用 `cost.total_usd`；上下文 `context_window.used_percentage`，0–100（真实样本 1.91 与剩余 98.09 相加为 100）；额度 `quota.<分组名>`：已用比例 = (1 − `remaining_fraction`) × 100，重置时刻优先用 `reset_time`（ISO 时间字符串），没有再用「当前时间 + `reset_in_seconds`」；只有 `remaining_amount`、没有比例的分组算不出百分比，不显示；`disabled` 为 true 的不显示。可用宽度 = `terminal_width`，文档没写余量，先原样用
  - Antigravity 额度分组（2026-11-30 按真实样本定）：有 `gemini-5h`、`gemini-weekly`、`3p-5h`、`3p-weekly` 四组。官方模型页把额度分成「Gemini Models」和「Claude and GPT models」两组，各有 5 小时和每周两个窗口，`3p` 应是 third-party（第三方模型）的缩写，文档没有直接写。只显示当前模型对应的那组：模型名以 Gemini 开头（不分大小写）或没有模型时用 `gemini-` 组，否则用 `3p-` 组；`5h` 显示为「5小时」并带倒计时，`weekly` 显示为「每周」。另一组不显示；两组以外不认识的分组照原名显示。还没开始计时的分组 `reset_time` 是 `1970-01-01T00:00:00Z`，按「重置时刻已过去」处理，不显示重置时刻
  - 两边共用：项目名取 `workspace.project_dir` 的最后一级目录名，没有再用 `workspace.current_dir`、`cwd`；git 在 `workspace.current_dir`（没有就用 `cwd`）里查
- **外来文字在数据进来时清洗，控制字符替换成 `?`，不删除**（2026-11-29）。只在两处做：`hosts/` 转换成快照时、`git.rs` 拿到输出时，渲染器拿到的已经是干净文字。替换而不删除，是为了让用户看得出名字里有特殊字符，做法同 macOS 的 `ls`。字符范围参考 claude-hud 的 `src/utils/sanitize.ts`：以 ESC 开头的终端命令、控制字符、DEL、能让文字倒着显示的字符；借用时保留其 MIT 版权声明。配一个测试：样本里故意塞控制字符，断言输出里除了我们自己的颜色码，没有别的控制字符
- **git 不缓存，每次刷新直接查**（2026-11-29）。每次最多三条命令，各自超时 1 秒，最坏 3 秒，小于 Antigravity 的 5 秒上限：① `git config --show-scope -z --get-regexp '^filter\.'` 找出 filter 驱动，除全局、系统两级以外的都当作仓库自己的配置，后面的命令对每个驱动加 `-c filter.<名字>.clean= -c filter.<名字>.process= -c filter.<名字>.required=false` 清空；驱动名里有字母、数字、`_.-` 以外的字符，或者这一步失败，就不再运行 git；② `git status --porcelain=v2 --branch -z --ignore-submodules=dirty` 取分支名和是否有改动（还没 `git add` 的新文件也算改动），没在分支上时显示提交号前 7 位；③ 有改动时 `git diff-index -M --numstat -z --ignore-submodules=dirty HEAD` 统计增删行，不用 `git diff`，因为它会顺手改写 `.git/index`。② 超时或输出超过 1 MB，改用 `git rev-parse --abbrev-ref HEAD` 只取分支名，只显示分支、不显示 `*` 和增删行。每条命令前面都加 `-c core.quotePath=false --no-optional-locks -c core.fsmonitor=false -c protocol.allow=never`。查 git 时加三道防护，做法照 claude-hud 的 `collector.mjs`：不加可选锁（`--no-optional-locks`、`GIT_OPTIONAL_LOCKS=0`），免得和用户自己的 git 操作撞锁；不弹密码、不联网（`GIT_TERMINAL_PROMPT=0`、`protocol.allow=never`、`GIT_NO_LAZY_FETCH=1`）；不执行仓库配置里写的命令（`core.fsmonitor=false`，并清掉仓库级的 filter 驱动）。有代码后拿大仓库测一下耗时，慢了再考虑缓存
- **额度重置时间显示具体时刻，5 小时额度另加倒计时**（2026-11-29 定具体时刻，2026-11-30 加倒计时）。今天之内只显示时间（`19:00 重置`），不是今天加星期几（`周一 08:00 重置`）；重置时刻已经过去的不显示。5 小时额度在后面加倒计时 `(2h 15m)`，括号里只放时长，Claude、Antigravity 都显示，额度用完时调亮；7 天和每周额度不加。时区先看环境变量 `TZ`，没设再用系统设置，这是 jiff 取本机时区的默认顺序（文档原话「The `TZ` environment variable overrides and sets the default system time zone」）；读取失败时显示 UTC 时间并标明 `UTC`，不悄悄当成本地时间
- **不设定时刷新**（2026-11-30）：两个工具都只在有交互时刷新，安装时不给 Claude 设 `refreshInterval`。用时、当前时间、倒计时显示的是上次刷新时的值，不操作时会停住，README 写明
- **第三方库：serde、serde_json（打开保持键顺序的 `preserve_order` 选项）、unicode-width、jiff**（2026-11-29）。都是标准库做不了的：JSON 解析、字符显示宽度、时区与日历。明确不引：命令行解析库、终端颜色库、正则库、超时库（git 超时用标准库自己写：开线程等待，超过 1 秒杀掉）。读 one-hud 配置的库随配置文件格式一起定
- **one-hud 自己的配置文件用 TOML**（2026-11-29）。主要给人手改，能写注释最重要；写错按「用默认值，不让状态栏变空白」处理。为此引入 toml 库，只开读取功能、关掉写出功能，少带间接依赖。没选 JSON：不能写注释，多一个逗号整个文件就读不了；没选 YAML：靠缩进表示层级容易改错，Rust 最常用的 YAML 库已停止维护
- **配置和备份都放 `~/.config/one-hud/`**（2026-11-29）：`config.toml` 加 `backups/` 目录；设了 `XDG_CONFIG_HOME` 就放到它指定的位置。没有配置文件也能运行，全部用默认值。不放进任何一个工具的目录（claude-hud、CCometixLine 放在 `~/.claude/` 下，是因为它们只服务 Claude）；备份不另放 `~/.local/state/`，好让用户找东西、彻底删除都只管一个目录
- **默认显示用方案 B（均衡，两行）**（2026-11-30）：第一行模型、项目与分支（带增删行）、用时、费用、当前时间；第二行上下文和额度的进度条。规格、样例、显示规则见 [display.md](display.md) 第一节；字符和颜色的真实效果在终端里运行 `bash docs/design/display-preview.sh` 查看
- **进度条用刻度格 `■□`，表示已用比例**（2026-11-30）。共 10 格，用到 70% 变橙、90% 变红。不用油量表（显示剩余，不够直观）；不用 `▰▱`：作者的 Ghostty 默认字体 JetBrains Mono 里没有这个字形，实测会画宽、压住百分比
- **分隔符 `│`、用时图标 `◔`**（2026-11-30）：在 Ghostty、iTerm2、「终端」App 里实测一致。不用 `⏱️`：是否要补空格各终端结论相反；不用 `❘`、`◷`：JetBrains Mono 里没有字形。选字符先看字体里是否普遍有，再看宽度，见 [display.md](display.md) 第二节
- **当前时间带文字标识**（2026-11-30）：`现在 14:32` / `Now 14:32`，不用图标，免得和用时的 `◔` 混
- **大数字缩写**（2026-11-30）：1000 以下原样；1000–9999 保留一位小数加 `k`；1 万–99 万取整加 `k`；100 万以上一位小数加 `M`；为 0 的一边不显示；每个数最多 4 个字符。增删行、token 数都用这套规则
- **英文界面不用缩写**（2026-11-30）：标签写完整的词，如 `subagents`、`background tasks`，不用 `ctx`、`wk` 这种要靠猜的写法；保留全世界通用的 `h`、`m`、`k`、`M`、星期 `Mon`、`$`，额度窗口写成 `5h`、`7d`（同时间单位）。每一块开头的英文标签首字母大写：`Context`、`Cost`、`Now`、`Weekly`；块中间的小词小写，如 `resets`
- **费用带标签**（2026-11-30）：中文 `费用 ~$1.24`，英文 `Cost ~$1.24`，`~` 表示估算。它是工具按标价估算的整个会话费用，包含输入、输出、缓存，不是实际扣费
- **第一版只有显示语言可选**（2026-11-30）：中文、英文两套，安装时让用户选一次，默认按 `LANG` 猜，存进 `config.toml`，之后可改。进度条、颜色、图标、显示哪些块都固定，不提供选项。留口子：颜色、字符、图标全部集中在 `render/theme.rs`，渲染代码不写死；以后提供多套样式时，新增一套样式定义、在配置里加 `style` 项即可，老配置没有这一项就用默认样式

待确认：无。

显示规格、配色与字符、两个参考项目能显示的内容、没采用的方案，见 [display.md](display.md)。

还需要核对的事实（程序安装位置、Codex 接入方式等）列在 [ROADMAP.md](../../ROADMAP.md) 的待办里。
