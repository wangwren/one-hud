# 各工具的状态栏接口

> 核对日期：2026-11-29。来源是各工具官方文档页面，还没有用真实输入数据核对。文档没写的内容标「未写明」。

## 一、哪些工具允许接管底部栏

底部栏由各工具自己绘制。外部程序要想显示内容，只能靠工具开放这样的接口：用户配一条命令，工具把会话数据以 JSON 格式从标准输入传给它，再把它打印的内容显示在底部。

| 工具 | 能否接管 | 方式 | 核对程度 |
|---|---|---|---|
| Claude Code | 能 | `settings.json` 的 `statusLine` | 已读官方文档 |
| Antigravity CLI | 能 | `~/.gemini/antigravity-cli/settings.json` 的 `statusLine` | 已读官方文档 |
| Codex CLI | 不能 | `config.toml` 里 `[tui] status_line` 只能从内置项中勾选；支持自定义命令的需求还开着（openai/codex #20140、#17827） | 第三方文章与 issue，未读官方文档。另据 ccusage 文档，可能可以通过 `[tui] status_line_provider` 接入，待核对 |
| Kimi Code | 能 | `tui.toml` 的 `status_line` | 仅来自 token-tracker 的说明 |
| Qwen Code | 能 | 设置里 `ui.statusLine` | 仅看到文档标题，字段未核 |
| Cursor CLI | 能 | `statusLine` | 仅看到论坛帖子，字段未核 |
| Gemini CLI | 看起来不能 | 只有内置的 footer 项可选 | 仅来自第三方镜像文档 |

第一版只做前两个。

## 二、配置与运行规则对照

| 项目 | Claude Code | Antigravity CLI |
|---|---|---|
| 配置位置 | `~/.claude/settings.json` 或项目级 settings | `~/.gemini/antigravity-cli/settings.json` |
| 配置项 | `type`（固定 `"command"`）、`command`、`padding`、`refreshInterval`、`hideVimModeIndicator` | `type`（固定 `"command"`）、`command`、`padding`、`enabled`、`stack_with_default` |
| `padding` 含义 | 左右额外留几个空格，默认 0 | 状态栏**上方**空几行，默认 0。两边含义不同 |
| 何时运行 | 会话开始和恢复时；新的助手消息、`/compact` 完成、权限模式切换、vim 模式切换、`command` 改动时；额度到达 `resets_at`、提示缓存到达 `expires_at` 时；设了 `refreshInterval` 就按秒定时运行 | 「代理状态变化时」，没有列具体事件 |
| 频率控制 | 300ms 内连续变化只在停下后跑一次 | 最多每 300ms 跑一次 |
| 新触发时旧进程还在跑 | 取消正在跑的那次 | 未写明 |
| 超时 | 未写明 | 超过 5 秒中止 |
| 失败后果 | 非 0 退出码或输出为空，状态栏显示空白 | 连续失败 30 次，本会话停用脚本，要 `/statusline enable` 恢复 |
| 定时刷新 | `refreshInterval`（秒，最小 1） | 没有 |
| 多行、颜色 | 支持 | 支持 |
| 可点击链接 | 支持（终端链接控制码，iTerm2、Kitty、WezTerm 可用，Terminal.app 不行） | 未写明 |
| 终端宽度 | 环境变量 `COLUMNS`；每行至少留 4 列余量，否则被截成 `…`；emoji 按 2 列算 | 输入字段 `terminal_width`；截断规则未写明 |
| 标准错误输出 | 不显示，`claude --debug` 会记录 | 未写明 |
| Windows | 装了 Git Bash 用 Git Bash，否则用 PowerShell；路径要写正斜杠 | `cmd /c` |
| 其他 | 工作区信任对话框没确认前不运行；`disableAllHooks: true` 会一并关掉状态栏 | `stack_with_default: true` 可以把自定义行放在默认状态栏下面，不替换；也可用 `/statusline <路径>` 直接设置 |

## 三、输入字段对照

| 概念 | Claude Code | Antigravity CLI | 备注 |
|---|---|---|---|
| 工具标识 | 无专门字段 | `product`（值为 `antigravity`） | 安装时把工具名写进命令参数，不靠字段判断 |
| 启动目录 | `cwd`、`workspace.current_dir` | `cwd`、`workspace.current_dir` | 同名 |
| 项目目录 | `workspace.project_dir` | `workspace.project_dir` | 同名 |
| 会话 ID | `session_id` | `session_id`（等于 `conversation_id`） | Antigravity 第一次对话前是空字符串 |
| 会话名 | `session_name`（可选） | `conversation_title`（有标题后才出现） | |
| 会话记录文件 | `transcript_path` | `transcript_path` | Antigravity 说明文件可能还不存在 |
| 工具版本 | `version` | `version` | 同名 |
| 模型 | `model.id`、`model.display_name` | `model.id`、`model.display_name` | Antigravity 选模型前整个 `model` 为 null |
| 推理强度 | `effort.level`（low/medium/high/xhigh/max） | `model.effort`（low 到 max） | 位置不同；模型不支持时两边都不出现 |
| 思考开关、快速模式 | `thinking.enabled`、`fast_mode` | 无 | |
| 上下文窗口大小 | `context_window.context_window_size` | 同名 | Antigravity 未知时为 0 |
| 上下文已用比例 | `context_window.used_percentage`（0–100，可为 null） | 同名 | Antigravity 文档未写明取值范围，真实样本是 0–100，见第六节 |
| 当前上下文的 token 构成 | `context_window.current_usage`：`input_tokens`、`output_tokens`、`cache_creation_input_tokens`、`cache_read_input_tokens` | 同名 | 两边在第一次模型回复前都是 null；Claude 在 `/compact` 后也会暂时为 null 或 0 |
| 会话累计 token | `context_window.total_input_tokens`、`total_output_tokens` | 同名 | |
| 超过 20 万 token | `exceeds_200k_tokens` | 同名 | |
| 费用 | `cost.total_cost_usd` | `cost.total_usd`（含子代理）、`cost.subagent_usd`、`cost.estimated` | 两边都是按标价估算，不是实际账单；Claude 在 `/clear` 后归零 |
| 时长 | `cost.total_duration_ms`、`cost.total_api_duration_ms`（毫秒） | 无 | |
| 代码增删行数 | `cost.total_lines_added`、`total_lines_removed` | 无 | |
| 额度 | `rate_limits.five_hour` / `seven_day` / `spend_limit`：`used_percentage`（0–100）、`resets_at`（秒级时间戳） | `quota.<分组名>`：`remaining_fraction` 或 `remaining_amount`、`reset_time`、`reset_in_seconds`、`disabled` | **方向相反**：Claude 给已用比例，Antigravity 给剩余比例。Antigravity 文档只举了 `gemini-weekly` 一个分组名，真实样本有四组，见第六节 |
| 运行状态 | 无 | `agent_state`：idle / working / tool_use / reviewing / authenticating / initializing / error | |
| 等待用户确认 | 无 | `tool_confirmation_pending` | |
| 子代理 | 无（要读会话记录） | `subagents[]`：`name`、`role`、`status` | |
| 后台任务、排队消息 | 无 | `task_count`、`pending_input_count` | 为 0 时不出现 |
| 当前代理 | `agent.name` | `agent.name` | 默认代理时不出现 |
| 模式 | 无对应字段（`output_style.name` 是输出风格） | `cycle_mode`：accept-edits / auto / plan | |
| vim 模式 | `vim.mode` | `vim.mode` | 同名 |
| 代码仓库 | `workspace.repo`：`host`、`owner`、`name`；`workspace.git_worktree`；`worktree.*` | `vcs.type`：git / jj / hg | **两边都不给当前分支和是否有未提交改动**，需要自己跑 git |
| PR | `pr`：`number`、`url`、`review_state`、`kind` | 无 | |
| 提示缓存 | `prompt_cache.*` | 无 | |
| 账号 | 无 | `email`、`plan_tier` | 邮箱属于个人信息，不进日志 |
| 沙箱 | 无 | `sandbox.enabled` | |

时间单位：Claude 的 `resets_at`、`expires_at` 都是秒级时间戳，时长字段是毫秒。

## 四、对设计的直接影响

1. **额度要统一方向**：统一成「已用比例 + 重置时间」，Antigravity 换算为 `1 - remaining_fraction`
2. **分支要自己查**：两边都只给仓库信息、不给分支，git 调用是每次运行的主要耗时，要控制在超时范围内
3. **Antigravity 没有定时刷新**：用户不操作时不会重跑，「还剩 2 小时」这类倒计时会过时。建议 Antigravity 显示绝对时间（如「周一 08:00 重置」），或者两边统一显示绝对时间
4. **宽度来源不同**：Claude 读环境变量 `COLUMNS`，Antigravity 读输入字段 `terminal_width`
5. **出错后果不同**：Claude 出错只是一次空白，Antigravity 连错 30 次会停用。所以程序内部任何异常都要兜住，至少输出一行最基本的信息
6. **Windows 执行环境不同**：Claude 走 Git Bash 或 PowerShell，Antigravity 走 `cmd`，安装时写进配置的命令要分别生成
7. **两边都会缺字段**：第一次模型回复前、`/compact` 后、选模型前都可能是 null，每个显示块都要能处理「没有数据」

## 五、不同登录方式下的字段差异

> 核对日期：2026-11-29。状态栏本身不依赖登录方式，Claude Code 官方原话：「The status line runs locally and does not consume API tokens.」差别在于工具传进来的字段多少。标「推断」的是根据官方条件推出来的，页面没有直说，要用真实样本确认。

### Claude Code

| 登录或接入方式 | 额度 `rate_limits` | 费用 `cost.total_cost_usd` |
|---|---|---|
| claude.ai Pro / Max / Ultra 订阅 | 有，会话里第一次模型回复后才出现 | 有，但官方说对订阅用户「isn't relevant for billing purposes」 |
| Team / Enterprise | 页面未写明 | 有；席位额度内的用量不按美元计 |
| API key | 推断没有 | 有，按标价估算，和账单相关但不等于账单 |
| Bedrock / Vertex 等云平台 | 推断没有 | 有，估算 |
| Claude apps gateway | 有，另有 `spend_limit`：花费上限用了多少、按日 / 周 / 月重置 | 有，估算 |
| 设了 `ANTHROPIC_BASE_URL` 但仍用 claude.ai 登录 | 页面未写明；官方说此时订阅额度和计费仍然适用 | 页面未写明 |
| 接非 Claude 模型（如 DeepSeek） | 推断没有 | 页面未写明。推断仍按 Claude 标价算，对 DeepSeek 没有参考意义 |

依据原文：

- 额度：`rate_limits`「appears only for claude.ai Pro, Max, and Ultra subscribers, or behind a Claude apps gateway」，且「appears only after the first API response in the session」；`five_hour`、`seven_day`、`spend_limit` 各自都可能缺失，过了重置时间就会被去掉
- 费用：「Estimated session cost in USD, computed client-side at list price unless a `modelPricing` table is in effect. May differ from your actual bill.」
- 上下文用量只按输入算：「calculated from input tokens only: `input_tokens + cache_creation_input_tokens + cache_read_input_tokens`」
- `context_window_size` 怎么确定：页面未写明
- 非 Claude 模型：Anthropic「doesn't support routing Claude Code to non-Claude models through any gateway」，即官方不支持这种用法

### Claude Code 接 DeepSeek

DeepSeek 官方给了配置方法，主要是设 `ANTHROPIC_BASE_URL=https://api.deepseek.com/anthropic`、`ANTHROPIC_AUTH_TOKEN`，并把 `ANTHROPIC_MODEL` 等设成 `deepseek-flash[1m]` 之类的模型名。对状态栏的影响：

- **token 计数可信**：DeepSeek 按 Anthropic 的规则返回用量，「`input_tokens` excludes cache hits, `cache_read_input_tokens` reports cache hits, and `cache_creation_input_tokens` is currently `0`」，所以上面的上下文用量公式照样成立
- **额度**：推断没有
- **模型名、上下文窗口大小、费用**：两边文档都没写 Claude Code 会怎么报，要取真实样本确认。模型名带的 `[1m]` 后缀，DeepSeek 页面没有解释

### Antigravity CLI

| 认证方式 | 说明 | 对状态栏字段的影响 |
|---|---|---|
| 个人 Google 账号（Free / Pro / Ultra） | Pro、Ultra 的额度每 5 小时刷新，Pro 还有周上限；Free 每周刷新 | `quota`、`plan_tier`、`email` 的出现条件页面未写明，推断这种方式下字段最全 |
| Gemini Enterprise / Google Cloud 账号 | 按订阅或按 token 计费 | 页面未写明 |
| Application Default Credentials（gcloud 登录凭据） | 设 `AGY_ADC_AUTH=true` | 页面未写明 |
| Gemini API key | 「the CLI never establishes an account session」 | 推断没有 `email`、`plan_tier`，`quota` 可能也没有 |
| 自定义接口地址 `GOOGLE_GEMINI_BASE_URL` | 只说是「Gemini-compatible endpoint」 | 页面未写明 |

- 费用：「These are estimates based on list prices, not billed amounts (omitted until a cost is reported).」
- `plan_tier` 的取值页面没有列全，示例里只有 `"Pro"`
- 官方套餐页写明不支持自带 key 或自带接口地址来换取更多额度：「no support for ... Bring-your-own-key (BYOK) or bring-your-own-endpoint for additional rate limits」

### 对设计的影响

1. **额度块只在有数据时显示**。API key、云平台、第三方模型的用户看不到额度是正常情况，不是出错
2. **费用的含义随登录方式变化**。对订阅用户来说，它只是「按标价折算值多少钱」，不是实际花费
3. **one-hud 不为第三方模型做修正**。工具给什么就显示什么，不自己维护模型价格表和上下文窗口表，与「不做定价表」一致
4. 订阅、API key、接 DeepSeek 三种情况都要取真实样本核对

## 六、真实样本核对

> 2026-11-30 在作者电脑上临时把两个工具的状态栏改成「先存下输入再交给 one-hud」采集，脱敏后存为 `tests/fixtures/claude/subscriber.json`、`tests/fixtures/antigravity/subscriber.json`。各只有一份，样本里没有出现的情况仍以文档为准。

### Claude Code 2.1.332，订阅用户

- `model.display_name` 是 `Opus 5.5`（官方样例写的是 `Opus`），`effort.level` 是 `xhigh`
- `context_window.used_percentage`、`rate_limits.*.used_percentage` 都是整数；`context_window_size` 是 1000000
- 比官方文档多一个字段 `scratchpad_dir`（会话临时目录的路径），one-hud 不读
- 状态栏命令带参数（`--host=claude`）、前面接管道都能正常运行

### Antigravity CLI 1.5.20，Google AI Pro 订阅

- `quota` 有四组：`gemini-5h`、`gemini-weekly`、`3p-5h`、`3p-weekly`。官方模型页的选模型界面把额度分成「Gemini Models」和「Claude and GPT models」两组，各有「Weekly Limit」和「Five Hour Limit」，和这四组对得上；`3p` 推断是 third-party 的缩写，文档没有直接写分组名（来源：<https://antigravity.google/docs/models/>）
- 还没用过的分组：`remaining_fraction` 为 1，`reset_time` 为 `1970-01-01T00:00:00Z`，`reset_in_seconds` 为 0
- `model.id` 和 `model.display_name` 都是 `Gemini 4 Neon (High)`，模型名里自带推理强度，`model.effort` 是 `high`
- `context_window.used_percentage` 是 0–100 的小数（1.91，与 `remaining_percentage` 98.09 相加为 100）
- 没有 `cost` 字段。文档说「omitted until a cost is reported」，订阅用户会不会出现，待更多样本
- `plan_tier` 是 `Google AI Pro`；有 `email`（个人信息，入库前已替换）；`transcript_path` 在 `~/.gemini/antigravity/brain/<会话 ID>/` 下
- 状态栏命令带参数（`--host=antigravity`）、前面接管道都能正常运行，ROADMAP 里「实测带参数」一项已确认

## 来源

- Claude Code 状态栏文档：<https://code.claude.com/docs/en/statusline>
- Claude Code 费用说明：<https://code.claude.com/docs/en/costs>
- Claude Code 接入网关说明：<https://code.claude.com/docs/en/llm-gateway>
- DeepSeek Anthropic 兼容接口：<https://api-docs.deepseek.com/guides/anthropic_api>
- DeepSeek 接 Claude Code 配置：<https://api-docs.deepseek.com/quick_start/agent_integrations/claude_code/>
- Antigravity 登录方式：<https://antigravity.google/docs/install/>
- Antigravity 套餐：<https://antigravity.google/docs/plans/>
- Antigravity CLI 状态栏文档：<https://antigravity.google/docs/cli/statusline/>
- Antigravity CLI `/statusline` 命令：<https://antigravity.google/docs/cli/commands/statusline/>
- Antigravity 模型与额度分组：<https://antigravity.google/docs/models/>
- Codex 自定义状态栏需求：<https://github.com/openai/codex/issues/20140>
- Codex 状态栏只能选内置项：<https://codex.danielvaughan.com/2026/05/05/codex-cli-tui-customisation-keymaps-themes-status-lines/>
- Qwen Code 状态栏：<https://qwenlm.github.io/qwen-code-docs/en/users/features/status-line/>
- Cursor CLI 论坛帖：<https://forum.cursor.com/t/cursor-cli-custom-statusline-replaces-native-footer-and-cannot-preserve-auto-review-state/166364>
- Gemini CLI 配置文档：<https://geminicli.com/docs/reference/configuration>
