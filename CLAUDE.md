# CLAUDE.md

## 项目定位

one-hud 是给 AI 编程命令行工具用的统一底部状态栏：同一个程序、同一份显示配置，接入多个工具，在输入框下方显示模型、上下文用量、额度、费用等信息。

HUD 意为「平视显示器」，指叠在视野上的信息条。项目计划开源，作者自用，同时供他人安装使用。

## 当前范围（第一版）

- 只支持 **Claude Code** 和 **Antigravity CLI**。两者都有官方状态栏接口，事实见 [docs/research/host-interfaces.md](docs/research/host-interfaces.md)
- Codex CLI 第一版不接入：官方只允许勾选内置项，不支持自定义状态栏命令（ccusage 文档称可通过 `status_line_provider` 接入，待核对）；也不做「每次回答后追加两行文字」这种变通接入
- 只做状态栏：不做用量统计报表，不维护模型定价表（定价要长期跟着各家调价改）
- 只支持 **macOS**。Windows、Linux 第一版不做：作者只有 Mac，无法验证
- 扩大范围（新增工具、新增功能类别）时，先改本文件和 ROADMAP.md，再动代码

## 进入项目先读

1. [ROADMAP.md](ROADMAP.md)：当前阶段、待办、阻塞
2. [docs/design/architecture.md](docs/design/architecture.md)：架构设计，已定方案与待确认项
3. [docs/research/host-interfaces.md](docs/research/host-interfaces.md)：各工具状态栏接口的字段、触发时机、限制
4. [docs/research/reference-projects.md](docs/research/reference-projects.md)：参考项目 claude-hud、token-tracker 的做法与取舍，以及其他状态栏项目简查

## 目录约定

- `docs/research/`：调研结论。每份注明来源链接和核对日期，文档没写的内容标「未写明」或「待确认」，不猜
- `docs/design/`：设计方案。每项标明「已定」或「建议」（建议即还没和作者确认），讨论有结论就更新。`display-preview.sh` 在真实终端里打印显示效果，字符和颜色以它为准，浏览器里的样例只做示意
- `docs/images/`：README 用的截图。用 `scripts/readme-demo.sh` 在真实终端里生成样例后截图，显示有变化时重截
- `docs/` 下新增子目录前，先在本节登记用途
- `scripts/docs-html/`：把项目里的 Markdown 文档生成 HTML 阅读版的脚本、页面模板、样式。作者本地的阅读工具，不入库（已写进 .gitignore）
- `build/docs/`：HTML 阅读版的输出目录。**Markdown 是唯一源文件**，HTML 不手改、不入库（`build/` 已被 .gitignore 排除）
- `src/`：源码。目录结构和模块依赖规则见 [docs/design/architecture.md](docs/design/architecture.md) 第六、七节。新增文件或改依赖方向，先改那里
- `tests/`：集成测试；`tests/fixtures/`：各工具真实输入样本，入库前必须脱敏
- `target/`：Rust 编译产物，不入库
- `install.sh`（根目录）：用户运行的安装脚本，一行命令 `curl … | sh` 下载最新版并运行 `one-hud setup`，重跑即更新。发版时随 Release 一起上传，用户从 Releases 地址下载它（国内直连 `raw.githubusercontent.com` 连不上）
- `CHANGELOG.md`（根目录）：每个版本的变化，发版时 Release 说明从这里取
- `scripts/readme-demo.sh`：用真实的 one-hud 和一个临时 git 仓库打印 README 截图用的状态栏样例，入库
- `scripts/release.sh`：发版脚本，入库，不含任何证书或密码。`build` 编译打包，`publish` 推送并建 GitHub Release
- `dist/`：发版产物，不入库
- 临时文件、参考项目的克隆不放进项目目录

## 红线

- **不静默覆盖用户已有的状态栏配置**：安装前检测，已有配置先备份，提供还原命令
- **对各工具的会话记录只读**。写文件只限 one-hud 自己的配置与缓存目录，以及安装、卸载时改动各工具配置里的状态栏一项
- **渲染路径不联网**。如果以后有联网功能（例如检查更新），必须可关闭，并在 README 写明
- **不调用工具未公开的接口**。字段以官方文档为准，文档有写的字段也按「可能缺失、可能为 null」处理
- **来自会话记录、git、配置文件、工具输入的文字一律视为不可信**，打印前把终端控制字符替换成 `?`，防止目录名、分支名、会话标题里藏的控制码篡改终端（做法见 architecture.md 第十节）
- **状态栏程序任何情况下都正常退出并输出内容**：缺字段就不显示对应部分，不整行报错。原因：Claude Code 遇到非 0 退出码或空输出会让状态栏变空白；Antigravity CLI 连续失败 30 次会在本会话内停用脚本
- **不泄露个人信息**：代码、示例、测试样本、截图、日志里不出现真实邮箱、本机绝对路径、token。Antigravity 会传 `email` 字段，调试输出必须脱敏
- **借用其他开源项目的代码，保留原版权声明**，并在文档里注明出处和对应提交

## 开源约定

- 许可证：MIT，版权人 wangwren（GitHub 用户名），全文见根目录 `LICENSE`
- 文档语言：README 默认中文（`README.md`），另配英文版 `README.en.md`，两份内容保持一致；README 只介绍项目、安装方式和架构。设计、调研文档用中文
- 仓库：github.com/wangwren/one-hud（公开）
- 提交身份：用 GitHub 隐私邮箱 `32296224+wangwren@users.noreply.github.com`、用户名 `wangwren`，设在仓库级 git 配置里。全局配置里是真实邮箱，不能用；新 clone 后要重新设置
- crates.io 包名：`one-hud` 在 2026-11-30 查询时未被占用；crates.io 不能提前占名，第一次发布时才算拿到

## 技术栈

- 语言：**Rust**，stable 版本（2026-11-29 安装时为 1.100.1），edition 2024。选型理由记在 ROADMAP.md 的「已确定的决策」
- 工具链：rustup 安装，只装 minimal 加 rustfmt、clippy
- 依赖原则：标准库能做的不引第三方库；每加一个库都写明理由，并检查维护状态（最近提交时间、issue 响应）
- 已定依赖：serde、serde_json（开 `preserve_order`）、unicode-width、jiff、toml（只开读取功能）。不引命令行解析、终端颜色、正则、超时这几类库。新增依赖先在 architecture.md 第十节登记理由
- 不许因为 panic（程序遇到处理不了的情况主动崩溃）而没有输出：非测试代码禁用 `unwrap`、`expect`，用 clippy 规则拦截；程序最外层接住 panic，输出保底内容，退出码为 0
- 发布构建：`cargo build --release`

## 验证

- 文档阶段：改完文档后检查文内链接和路径是否有效，再运行 `scripts/docs-html/build.sh` 重新生成 HTML 阅读版（依赖 pandoc；这是本地工具，仓库里没有，找不到就跳过）
- 代码阶段：改完代码依次跑通 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`
