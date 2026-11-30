# 架构设计

> 状态：讨论中，最后更新 2026-11-29。标「已定」的是和作者确认过的；标「建议」的还没确认，实现前要先定下来。接口事实见 [host-interfaces.md](../research/host-interfaces.md)，参考项目见 [reference-projects.md](../research/reference-projects.md)。

## 一、one-hud 做什么

各工具每次刷新时把会话数据交给 one-hud，one-hud 换算成统一的样子，打印几行文字，由工具显示在输入框下方。

数据有三种来源：

| 来源 | 例子 | 第一版 |
|---|---|---|
| 工具交过来的 JSON | 模型、上下文用量、额度、费用 | 用，主要来源 |
| one-hud 自己查 | git 分支、有没有未提交的改动 | 用 |
| 工具写在本地的会话记录 | 正在执行的工具、子代理、待办 | 不用（建议），放第二版 |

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

两次刷新之间屏幕内容不变，所以显示内容不能依赖「时间在走」，比如倒计时。

## 四、入口参数（已定）

同一个程序被多个工具调用，要知道这次是谁调用的，才能用对应的模块解读 JSON。Claude Code 传来的 JSON 里没有表明身份的字段（Antigravity 有 `product`），所以安装时把工具名写进命令参数：

```jsonc
// ~/.claude/settings.json
"statusLine": { "type": "command", "command": "~/.local/bin/one-hud --host=claude" }

// ~/.gemini/antigravity-cli/settings.json
"statusLine": { "type": "command", "command": "~/.local/bin/one-hud --host=antigravity" }
```

- 程序路径只是示意，实际位置随分发方式确定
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
│   │       └── repo.rs     项目名与分支
│   └── install/            setup、uninstall 两个命令
│       ├── mod.rs          流程：扫描 → 列清单 → 确认 → 备份 → 写入；卸载时还原
│       ├── backup.rs       备份与还原
│       └── settings.rs     改工具的 settings.json：只动 statusLine 一项，其余内容和键顺序不变
└── tests/
    ├── fixtures/           真实输入样本，脱敏后入库
    │   ├── claude/         订阅、API key、接 DeepSeek 各一份
    │   └── antigravity/
    ├── expected/           期望输出；改了显示，审查时能看到前后差异
    ├── statusline.rs       端到端：样本输入 → 实际输出，与 expected/ 比对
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

- 读标准输入、环境变量、当前时间：只在 `statusline.rs`，每次运行只读一次，再作为参数往下传
- 运行外部命令：只在 `git.rs`
- 写文件：只在 `install/`
- 所有路径都从传进来的用户主目录推出来，模块里不直接读 `HOME`。这样测试可以在临时目录里跑，碰不到真实配置

用一个测试把规则固定下来：检查 `render/` 的代码里不出现 `crate::hosts`、`crate::git`、`std::fs`、`std::process`。违反就测试失败，不靠人记。

新增文件或改变依赖方向，先改本节和第六节。

## 八、安装流程（已定）

分两步，可以用一条命令串起来：

1. 把 one-hud 程序装到固定位置。升级时路径不变，各工具的配置就不用重写
2. 运行 `one-hud setup`：扫描本机装了哪些工具 → 列出清单 → 用户确认一次 → 备份原配置 → 写入

清单示意：

```
发现 2 个工具：
  Antigravity   未配置状态栏            → 将配置
  Claude Code   已有状态栏（claude-hud） → 跳过（加 --replace 可替换，原配置会备份）
继续？[Y/n]
```

规则：

- 已经有状态栏配置的工具默认跳过，不静默覆盖
- `setup` 可以反复运行：只配置新发现的工具，已配置的不动
- `one-hud uninstall` 按备份还原所有工具
- 改配置文件只动状态栏一项，其余内容原样保留

## 九、平台（已定）

第一版只支持 macOS。作者只有 Mac，Windows、Linux 无法验证，暂不做。各工具在 Windows 上的执行方式差异记录在 host-interfaces.md，以后支持时再看。

## 十、建议方案（待确认）

| 事项 | 建议 | 理由 |
|---|---|---|
| 第一版是否读会话记录 | 不读 | Claude 官方字段够第一版用；Antigravity 会话记录格式还没确认 |
| 快照包含哪些字段 | 两个工具字段的总和，每项都允许缺失 | 一份配置两边通用，没有数据的块不显示 |
| 额度重置时间怎么显示 | 具体时刻，如「周一 08:00 重置」 | 两次刷新之间内容不变，倒计时会停在旧数字 |
| 外来文字在哪一步清洗 | 第②步转换时 | 渲染器自己会加颜色控制码，到最后统一清洗会把颜色也去掉 |
| git 查询要不要缓存 | 先直接调用并设超时，有代码后拿大仓库测耗时再定 | ccstatusline 缓存 git 结果，CCometixLine 把 git 放后台运行，说明大仓库下可能慢 |
| 第三方库 | serde、serde_json（打开保持键顺序的选项）解析和改写 JSON；unicode-width 算显示宽度；处理本机时区的时间库待选 | 标准库没有 JSON 解析，也没有本机时区；字符宽度表自己维护不划算 |
| one-hud 自己的配置与备份 | 放在 `~/.config/one-hud/`：配置文件一个，备份在 `backups/` 下 | 红线规定写文件只限 one-hud 自己的目录 |
| 配置文件格式 | TOML | 适合手改、能写注释；代价是多一个 toml 库。JSON 不用多加库，但不能写注释 |
| 默认显示内容 | 两行，见下 | 参考 claude-hud 默认只显示两行 |

默认显示建议：

```
Opus 5.5 · high │ 上下文 ▓▓▓▓▓░░░░░ 48% │ one-hud main*
5小时 32% · 19:00 重置 │ 7天 61% · 周一 08:00 重置 │ ≈$1.24
```

- `main*` 表示在 main 分支且有未提交的改动
- 费用前加「≈」，表示按标价估算，不是实际扣费
- 没有额度数据时（API key、接 DeepSeek 等），第二行只剩费用
- 会话时长、代码增删行数、运行状态、PR 做成可选项，默认不显示

还需要核对的事实（程序安装位置、Codex 接入方式等）列在 [ROADMAP.md](../../ROADMAP.md) 的待办里。
