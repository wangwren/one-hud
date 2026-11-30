# ROADMAP

> 本文件记录项目真实进度。只有已实现并验证的事项才写进「已完成」；未确认的信息写「待确认」。

## 当前阶段

**阶段 0：调研与规划。** 第一版范围已定，技术栈定为 Rust，架构草案已写成 [docs/design/architecture.md](docs/design/architecture.md)，目录结构、模块依赖规则、架构图已定，第十节还有几项建议待确认。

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
- 2026-11-29 LICENSE（MIT）；.gitignore 加入 `scripts/docs-html/`
- 2026-11-29 README.md：项目介绍、支持范围、架构图、原则；使用方式等有可用版本后再补
- 2026-11-29 安装 Rust 工具链：rustup，minimal 加 rustfmt、clippy，rustc 1.100.1。rustup 在 `~/.zshenv`、`~/.profile`、`~/.bash_profile` 各加了一行加载 `~/.cargo/env`
- 2026-11-29 调研不同登录方式下状态栏字段的差异（订阅、API key、云平台、接 DeepSeek、Antigravity 各种认证方式），结论见 [host-interfaces.md 第五节](docs/research/host-interfaces.md#五不同登录方式下的字段差异)

## 进行中

- 架构建议项待确认：默认显示内容、第一版是否读会话记录、第三方库、配置文件格式等（architecture.md 第十节）

## 待办

- 程序安装位置与分发方式：待定
- 初始化 Cargo 项目（架构建议项定完之后）
- 文档语言（README 中文 / 英文 / 双语）
- 包名、仓库名是否可用
- 初始化 git 仓库
- 是否只做状态栏、不做用量统计报表和模型定价表：待确认（建议不做，理由见 reference-projects.md）
- Codex CLI 以后是否做「每次回答后追加两行文字」的替代方案：待确认（建议不做，等官方开放接口）
- 采集两边真实的状态栏输入数据作为测试样本（脱敏后入库）。Claude 要覆盖订阅、API key、接 DeepSeek 三种情况；接 DeepSeek 时的模型名、上下文窗口大小、费用怎么报，官方文档都没写
- 确认 Antigravity `context_window.used_percentage` 的取值范围是 0–100 还是 0–1（文档未写明）
- 确认 Antigravity `quota` 除 `gemini-weekly` 外还有哪些额度分组名（文档只举了这一个）
- 取一份 Antigravity 会话记录样本，确认格式（文档只给了位置）。第二版读取工具调用、子代理时需要
- 核对 Codex 是否支持 `[tui] status_line_provider`（ccusage 文档提到，与「Codex 不能接管」冲突），看 Codex 官方文档
- 核对 Claude Code 的 `subagentStatusLine` 设置（CCometixLine README 提到，官方文档还没核对）
- 确认 Antigravity 的 settings.json 是否允许写注释（允许的话，普通 JSON 库读写会丢注释）
- 实测 Antigravity 状态栏命令带参数（按 `sh -c` 规则可行，文档没有示例）

## 阻塞

无

## 最近验证

- 2026-11-29 文档阶段，没有代码可验证。接口字段来自官方文档页面（链接见 host-interfaces.md），还没有用真实输入数据核对过
- 2026-11-29 HTML 阅读版：用 macOS 自带 bash 3.2 运行 build.sh 成功，生成 4 份文档；站内链接和锚点检查 0 个失效；用无界面 Chrome 截图确认浅色、深色渲染正常
- 2026-11-29 新增架构文档、补充调研后重新生成 HTML 阅读版，5 份文档，站内链接和锚点检查 0 个失效
- 2026-11-29 架构图：HTML 阅读版里以内嵌图片显示，无界面 Chrome 截图确认浅色、深色模式下文字和箭头都清楚、没有重叠
- 2026-11-29 README 与架构图更新后重新生成 HTML 阅读版，6 份文档，站内链接和锚点检查 0 个失效；项目文件扫描未发现个人路径、邮箱
- 2026-11-29 加入 LICENSE、更新 README 与 CLAUDE.md 后重新生成 HTML 阅读版，6 份文档，站内链接和锚点检查 0 个失效
- 2026-11-29 Rust 工具链：`rustc`、`cargo`、`cargo clippy`、`cargo fmt` 的版本命令都正常输出（rustc 1.100.1、cargo 1.100.1、clippy 0.1.100、rustfmt 1.11.0）
