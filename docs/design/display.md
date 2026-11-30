# 状态栏显示设计

> 状态：已定，2026-11-30。默认显示用方案 B（两行）。**字符和颜色的实际效果以真实终端为准**：在终端里运行 `bash docs/design/display-preview.sh`，打印的就是下面六种情况。本页样例在浏览器里画，字体和终端不同，只能示意；2026-11-30 就出现过浏览器里正常、Ghostty 里压字的情况。

## 一、定稿：方案 B

### 每一块放什么

| 行 | 块 | 中文 | 英文 | 数据来源 | Claude | Antigravity |
|---|---|---|---|---|---|---|
| 1 | 模型与推理强度 | `Opus 5.5 high` | 同左 | 官方 JSON | 有 | 有 |
| 1 | 项目与分支 | `one-hud main*` | 同左 | 官方 JSON 给目录，git 给分支 | 有 | 有 |
| 1 | 增删行 | `+12 -3` | 同左 | git | 有 | 有 |
| 1 | 用时 | `◔ 1h 33m` | 同左 | 官方 JSON | 有 | 无，官方不给 |
| 1 | 费用 | `费用 ~$1.24` | `Cost ~$1.24` | 官方 JSON | 有 | 有 |
| 1 | 当前时间 | `现在 14:32` | `Now 14:32` | 本机时间 | 有 | 有 |
| 2 | 上下文 | `上下文 ■■■■■□□□□□ 45%` | `Context …` | 官方 JSON | 有 | 有 |
| 2 | 5 小时额度 | `5小时 ■■■□□□□□□□ 25% 19:00 重置 (2h 15m)` | `5h … resets 19:00 (2h 15m)` | 官方 JSON | 订阅用户有 | 有（分组 `gemini-5h`，用第三方模型时是 `3p-5h`） |
| 2 | 7 天 / 每周额度 | `7天 ■■■■■■□□□□ 61% 周一 08:00 重置` | `7d …`、`Weekly …` | 官方 JSON | 订阅用户有 | 有（分组 `gemini-weekly`，用第三方模型时是 `3p-weekly`） |

费用是工具按标价估算的整个会话费用（含输入、输出、缓存），不是实际扣费，所以带 `~`。

### 六种情况

<pre class="term"><span class="term-label">1. Claude 订阅用户，平时</span><span class="term-lang">中文</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12</span> <span class="o-del">-3</span> <span class="o-dim">│</span> <span class="o-dim">◔ 1h 33m</span> <span class="o-dim">│</span> <span class="o-dim">费用 ~$1.24</span> <span class="o-dim">│</span> <span class="o-dim">现在 14:32</span>
<span class="o-dim">上下文</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">45%</span> <span class="o-dim">│</span> <span class="o-dim">5小时</span> <span class="o-ok">■■</span><span class="o-dim">□□□□□□□□</span> <span class="o-ok">25%</span> <span class="o-dim">19:00 重置</span> <span class="o-dim">(2h 15m)</span> <span class="o-dim">│</span> <span class="o-dim">7天</span> <span class="o-ok">■■■■■■</span><span class="o-dim">□□□□</span> <span class="o-ok">61%</span> <span class="o-dim">周一 08:00 重置</span>
<span class="term-lang">English</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12</span> <span class="o-del">-3</span> <span class="o-dim">│</span> <span class="o-dim">◔ 1h 33m</span> <span class="o-dim">│</span> <span class="o-dim">Cost ~$1.24</span> <span class="o-dim">│</span> <span class="o-dim">Now 14:32</span>
<span class="o-dim">Context</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">45%</span> <span class="o-dim">│</span> <span class="o-dim">5h</span> <span class="o-ok">■■</span><span class="o-dim">□□□□□□□□</span> <span class="o-ok">25%</span> <span class="o-dim">resets 19:00</span> <span class="o-dim">(2h 15m)</span> <span class="o-dim">│</span> <span class="o-dim">7d</span> <span class="o-ok">■■■■■■</span><span class="o-dim">□□□□</span> <span class="o-ok">61%</span> <span class="o-dim">resets Mon 08:00</span></pre>

<pre class="term"><span class="term-label">2. 快满了：上下文 92%，5 小时额度用完（倒计时调亮），7 天 78%；改动上千行</span><span class="term-lang">中文</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+1.2k</span> <span class="o-del">-340</span> <span class="o-dim">│</span> <span class="o-dim">◔ 3h 05m</span> <span class="o-dim">│</span> <span class="o-dim">费用 ~$16.80</span> <span class="o-dim">│</span> <span class="o-dim">现在 17:46</span>
<span class="o-dim">上下文</span> <span class="o-crit">■■■■■■■■■</span><span class="o-dim">□</span> <span class="o-crit">92%</span> <span class="o-dim">│</span> <span class="o-dim">5小时</span> <span class="o-crit">■■■■■■■■■■</span><span class="o-dim"></span> <span class="o-crit">已用完</span> <span class="o-dim">19:00 重置</span> (42m) <span class="o-dim">│</span> <span class="o-dim">7天</span> <span class="o-warn">■■■■■■■■</span><span class="o-dim">□□</span> <span class="o-warn">78%</span> <span class="o-dim">周一 08:00 重置</span>
<span class="term-lang">English</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+1.2k</span> <span class="o-del">-340</span> <span class="o-dim">│</span> <span class="o-dim">◔ 3h 05m</span> <span class="o-dim">│</span> <span class="o-dim">Cost ~$16.80</span> <span class="o-dim">│</span> <span class="o-dim">Now 17:46</span>
<span class="o-dim">Context</span> <span class="o-crit">■■■■■■■■■</span><span class="o-dim">□</span> <span class="o-crit">92%</span> <span class="o-dim">│</span> <span class="o-dim">5h</span> <span class="o-crit">■■■■■■■■■■</span><span class="o-dim"></span> <span class="o-crit">used up</span> <span class="o-dim">resets 19:00</span> (42m) <span class="o-dim">│</span> <span class="o-dim">7d</span> <span class="o-warn">■■■■■■■■</span><span class="o-dim">□□</span> <span class="o-warn">78%</span> <span class="o-dim">resets Mon 08:00</span></pre>

<pre class="term"><span class="term-label">3. Claude 用 API key 或接 DeepSeek：没有额度数据，第二行只剩上下文</span><span class="term-lang">中文</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12</span> <span class="o-del">-3</span> <span class="o-dim">│</span> <span class="o-dim">◔ 1h 33m</span> <span class="o-dim">│</span> <span class="o-dim">费用 ~$1.24</span> <span class="o-dim">│</span> <span class="o-dim">现在 14:32</span>
<span class="o-dim">上下文</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">45%</span>
<span class="term-lang">English</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12</span> <span class="o-del">-3</span> <span class="o-dim">│</span> <span class="o-dim">◔ 1h 33m</span> <span class="o-dim">│</span> <span class="o-dim">Cost ~$1.24</span> <span class="o-dim">│</span> <span class="o-dim">Now 14:32</span>
<span class="o-dim">Context</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">45%</span></pre>

<pre class="term"><span class="term-label">4. Antigravity：官方不给用时，这一块不显示</span><span class="term-lang">中文</span><span class="o-amber">Gemini Pro</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12</span> <span class="o-del">-3</span> <span class="o-dim">│</span> <span class="o-dim">费用 ~$0.80</span> <span class="o-dim">│</span> <span class="o-dim">现在 14:32</span>
<span class="o-dim">上下文</span> <span class="o-ok">■■■</span><span class="o-dim">□□□□□□□</span> <span class="o-ok">30%</span> <span class="o-dim">│</span> <span class="o-dim">5小时</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">40%</span> <span class="o-dim">21:00 重置</span> <span class="o-dim">(4h 10m)</span> <span class="o-dim">│</span> <span class="o-dim">每周</span> <span class="o-ok">■■</span><span class="o-dim">□□□□□□□□</span> <span class="o-ok">22%</span> <span class="o-dim">周一 08:00 重置</span>
<span class="term-lang">English</span><span class="o-amber">Gemini Pro</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12</span> <span class="o-del">-3</span> <span class="o-dim">│</span> <span class="o-dim">Cost ~$0.80</span> <span class="o-dim">│</span> <span class="o-dim">Now 14:32</span>
<span class="o-dim">Context</span> <span class="o-ok">■■■</span><span class="o-dim">□□□□□□□</span> <span class="o-ok">30%</span> <span class="o-dim">│</span> <span class="o-dim">5h</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">40%</span> <span class="o-dim">resets 21:00</span> <span class="o-dim">(4h 10m)</span> <span class="o-dim">│</span> <span class="o-dim">Weekly</span> <span class="o-ok">■■</span><span class="o-dim">□□□□□□□□</span> <span class="o-ok">22%</span> <span class="o-dim">resets Mon 08:00</span></pre>

<pre class="term"><span class="term-label">5. 会话刚开始：还没有上下文数据，也还没有改动</span><span class="term-lang">中文</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main</span> <span class="o-dim">│</span> <span class="o-dim">◔ 0m</span> <span class="o-dim">│</span> <span class="o-dim">现在 09:05</span>
<span class="o-dim">5小时</span> <span class="o-ok"></span><span class="o-dim">□□□□□□□□□□</span> <span class="o-ok">3%</span> <span class="o-dim">13:00 重置</span> <span class="o-dim">(3h 55m)</span> <span class="o-dim">│</span> <span class="o-dim">7天</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">40%</span> <span class="o-dim">周一 08:00 重置</span>
<span class="term-lang">English</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main</span> <span class="o-dim">│</span> <span class="o-dim">◔ 0m</span> <span class="o-dim">│</span> <span class="o-dim">Now 09:05</span>
<span class="o-dim">5h</span> <span class="o-ok"></span><span class="o-dim">□□□□□□□□□□</span> <span class="o-ok">3%</span> <span class="o-dim">resets 13:00</span> <span class="o-dim">(3h 55m)</span> <span class="o-dim">│</span> <span class="o-dim">7d</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">40%</span> <span class="o-dim">resets Mon 08:00</span></pre>

<pre class="term"><span class="term-label">6. 终端只有 60 列宽</span><span class="term-lang">中文</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-dim">│</span> <span class="o-dim">费用 ~$1.24</span>
<span class="o-dim">上下文</span> <span class="o-ok">45%</span> <span class="o-dim">│</span> <span class="o-dim">5小时</span> <span class="o-ok">25%</span> <span class="o-dim">(2h 15m)</span> <span class="o-dim">│</span> <span class="o-dim">7天</span> <span class="o-ok">61%</span>
<span class="term-lang">English</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-dim">│</span> <span class="o-dim">Cost ~$1.24</span>
<span class="o-dim">Context</span> <span class="o-ok">45%</span> <span class="o-dim">│</span> <span class="o-dim">5h</span> <span class="o-ok">25%</span> <span class="o-dim">(2h 15m)</span> <span class="o-dim">│</span> <span class="o-dim">7d</span> <span class="o-ok">61%</span></pre>

### 显示规则

- **没数据的块不显示**：比如 API 用户没有额度、Antigravity 没有用时、会话刚开始没有上下文。增删行为 0 的一边不显示，费用为 0 不显示
- **进度条**：`■□` 共 10 格，表示已用比例；用到 70% 变橙、90% 变红，百分比数字同色
- **百分比**：四舍五入取整；没到 100 时最多显示 `99%`，免得没用完却显示 100；额度到 100 显示「已用完 / used up」
- **Antigravity 额度分组**：Gemini 模型和第三方模型（Claude、GPT）各有一组额度，只显示当前模型对应的那组，第二行和 Claude 一样是「上下文 │ 5小时 │ 每周」。`gemini-5h` / `3p-5h` 显示为「5小时 / 5h」并带倒计时，`gemini-weekly` / `3p-weekly` 显示为「每周 / Weekly」。这两组以外不认识的分组照原名显示、不加倒计时。规则见 architecture.md 第十节
- **Antigravity 模型名**：工具给的模型名自带推理强度，如 `Gemini 4 Neon (High)`，去掉末尾括号，写成 `Gemini 4 Neon high`，和 Claude 的 `Opus 5.5 xhigh` 一致
- **重置时间**：今天之内只显示时间，不是今天加星期几，已经过去的不显示。时区先看终端的 `TZ` 环境变量，没设再用系统设置；读取失败时显示 UTC 时间并标明 `UTC`
- **5 小时额度倒计时**：括号里只放时长，如 `(2h 15m)`；不到 1 小时显示 `(45m)`，不到 1 分钟按 1 分钟算。平时调暗，额度用完时调亮。7 天和每周额度不显示倒计时。Claude、Antigravity 都显示
- **刷新**：不设定时刷新，两个工具都只在有交互时刷新（新消息、状态变化等）。所以用时、当前时间、倒计时显示的是上次刷新时的值，不操作时会停住，README 要写明。Claude 官方说明额度到了重置时刻会主动刷新一次
- **大数字**：1000 以下原样；1000 到 9999 保留一位小数加 `k`；1 万到 99 万取整加 `k`；100 万以上一位小数加 `M`；末尾的 `.0` 去掉（2000 写 `2k`，1200 写 `1.2k`）；四舍五入后进位到下一档的按下一档写（9960 写 `10k`，999600 写 `1M`）；每个数最多 4 个字符。增删行、token 数都用这套规则，见下方样例
- **英文**：标签写完整的词，不用 `ctx`、`wk` 这种要靠猜的缩写；保留全世界通用的 `h`、`m`、`k`、`M`、星期 `Mon`、`$`，额度窗口写 `5h`、`7d`。每一块开头的标签首字母大写（`Context`、`Cost`、`Now`、`Weekly`），块中间的小词小写（`resets`）
- **语言**：中文、英文两套。安装时让用户选一次，默认按系统语言（`LANG` 环境变量）猜，之后可在配置里改
- **终端变窄时**按顺序降级，两行各自处理，哪一行放不下才动哪一行：① 去掉 7 天 / 每周额度的重置时刻；② 去掉 5 小时额度的固定时刻，保留倒计时；③ 进度条换成纯数字；④ 按这个顺序丢块：当前时间 → 增删行 → 用时 → 费用（API 用户最关心它，所以靠后）→ 7 天 / 每周额度 → 5 小时额度 → 项目与分支；模型和上下文不丢；⑤ 只剩模型、上下文还放不下，才按块折行。终端宽度未知时不降级
- **宽度**：平时第一行约 77 列，第二行约 107 列，终端 120 列以上能完整显示

<pre class="term"><span class="term-label">增删行在不同规模下（数字不分中英文）</span><span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12</span> <span class="o-del">-3</span>          <span class="o-dim">小改动：原样显示</span>
<span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+328</span> <span class="o-del">-96</span>        <span class="o-dim">几百行：原样显示</span>
<span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+1.2k</span> <span class="o-del">-340</span>      <span class="o-dim">上千行：保留一位小数，加 k</span>
<span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12k</span> <span class="o-del">-9.8k</span>      <span class="o-dim">上万行：取整，加 k</span>
<span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+1.3M</span> <span class="o-del">-2k</span>       <span class="o-dim">上百万行：加 M</span>
<span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-del">-45</span>             <span class="o-dim">只有删除：为 0 的一边不显示</span>
<span class="o-strong">one-hud</span> <span class="o-slate">main*</span>                 <span class="o-dim">只新建了文件还没 git add：只显示 *</span>
<span class="o-strong">one-hud</span> <span class="o-slate">main</span>                  <span class="o-dim">没有改动</span></pre>

增删行用 `git diff-index --numstat HEAD` 统计工作区相对上次提交的变化（不用 `git diff`，它会改写 `.git/index`，见 architecture.md 第十节）：二进制文件不计行数；新建了还没 `git add` 的文件不在统计里，这时只靠分支后的 `*` 表示有改动。

## 二、配色与字符

### 思路：颜色只表达两件事，信息分明暗两层

两个参考项目都是**按类别上色**：claude-hud 模型青色、项目黄色、git 紫色、上下文绿色、额度蓝色；token-tracker 一行一种柔和亮色。one-hud 的颜色只表达两件事：

1. **主色琥珀**：只用在模型名上，像仪表盘的读数，是 one-hud 的辨识色
2. **紧急程度**：进度条和百分比的颜色只表示用量，正常青绿、注意橙色、告急红色，不管它是上下文还是额度

信息分两层：**亮的**是模型、项目、分支、增删行、进度条和百分比；**暗的**是用时、费用、当前时间、重置时刻、标签、分隔符、进度条的空格子。暗的这层用终端自带的「暗淡」样式，在终端自己的文字色上调暗，深色、浅色终端都能自动适配。

### 色板

终端可能是深色底也可能是浅色底，状态栏程序无法知道，所以彩色都选**中等亮度**，在两种底色上对比度都超过 3（越高越清楚，3 是彩色文字能看清的常用下限）。用 256 色编号，macOS 自带的「终端」App 也能正确显示。用户设了环境变量 `NO_COLOR` 时完全不输出颜色，这是命令行工具的通行约定。

| 用途 | 颜色 | 256 色编号 | 深底对比度 | 浅底对比度 |
|---|---|---|---|---|
| 模型名（主色琥珀） | <span class="sw" style="background:#af8700"></span>`#af8700` | 136 | 4.94 | 3.34 |
| 分支 | <span class="sw" style="background:#5f87af"></span>`#5f87af` | 67 | 4.38 | 3.77 |
| 用量正常 | <span class="sw" style="background:#008787"></span>`#008787` | 30 | 3.78 | 4.36 |
| 用量注意（70% 起） | <span class="sw" style="background:#d75f00"></span>`#d75f00` | 166 | 4.34 | 3.80 |
| 用量告急（90% 起） | <span class="sw" style="background:#d70000"></span>`#d70000` | 160 | 3.06 | 5.40 |
| 增加的行 | <span class="sw" style="background:#5f875f"></span>`#5f875f` | 65 | 4.02 | 4.10 |
| 删除的行 | <span class="sw" style="background:#af5f5f"></span>`#af5f5f` | 131 | 3.63 | 4.54 |
| 项目名 | 终端文字色，加粗 | — | — | — |
| 暗的一层 | 终端文字色，暗淡样式 | — | 随终端 | 随终端 |

对比度按深底 `#1d1f23`、浅底 `#ffffff` 计算。亮一些的颜色在白底上会看不清，比如 179 号琥珀 `#d7af5f` 在白底上只有 2.06。

<pre class="term"><span class="term-label">深色终端</span><span class="term-lang">中文</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12</span> <span class="o-del">-3</span> <span class="o-dim">│</span> <span class="o-dim">◔ 1h 33m</span> <span class="o-dim">│</span> <span class="o-dim">费用 ~$1.24</span> <span class="o-dim">│</span> <span class="o-dim">现在 14:32</span>
<span class="o-dim">上下文</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">45%</span> <span class="o-dim">│</span> <span class="o-dim">5小时</span> <span class="o-ok">■■</span><span class="o-dim">□□□□□□□□</span> <span class="o-ok">25%</span> <span class="o-dim">19:00 重置</span> <span class="o-dim">(2h 15m)</span> <span class="o-dim">│</span> <span class="o-dim">7天</span> <span class="o-ok">■■■■■■</span><span class="o-dim">□□□□</span> <span class="o-ok">61%</span> <span class="o-dim">周一 08:00 重置</span>
<span class="term-lang">English</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12</span> <span class="o-del">-3</span> <span class="o-dim">│</span> <span class="o-dim">◔ 1h 33m</span> <span class="o-dim">│</span> <span class="o-dim">Cost ~$1.24</span> <span class="o-dim">│</span> <span class="o-dim">Now 14:32</span>
<span class="o-dim">Context</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">45%</span> <span class="o-dim">│</span> <span class="o-dim">5h</span> <span class="o-ok">■■</span><span class="o-dim">□□□□□□□□</span> <span class="o-ok">25%</span> <span class="o-dim">resets 19:00</span> <span class="o-dim">(2h 15m)</span> <span class="o-dim">│</span> <span class="o-dim">7d</span> <span class="o-ok">■■■■■■</span><span class="o-dim">□□□□</span> <span class="o-ok">61%</span> <span class="o-dim">resets Mon 08:00</span></pre>

<pre class="term term-light"><span class="term-label">浅色终端</span><span class="term-lang">中文</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12</span> <span class="o-del">-3</span> <span class="o-dim">│</span> <span class="o-dim">◔ 1h 33m</span> <span class="o-dim">│</span> <span class="o-dim">费用 ~$1.24</span> <span class="o-dim">│</span> <span class="o-dim">现在 14:32</span>
<span class="o-dim">上下文</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">45%</span> <span class="o-dim">│</span> <span class="o-dim">5小时</span> <span class="o-ok">■■</span><span class="o-dim">□□□□□□□□</span> <span class="o-ok">25%</span> <span class="o-dim">19:00 重置</span> <span class="o-dim">(2h 15m)</span> <span class="o-dim">│</span> <span class="o-dim">7天</span> <span class="o-ok">■■■■■■</span><span class="o-dim">□□□□</span> <span class="o-ok">61%</span> <span class="o-dim">周一 08:00 重置</span>
<span class="term-lang">English</span><span class="o-amber">Opus 5.5</span> <span class="o-dim">high</span> <span class="o-dim">│</span> <span class="o-strong">one-hud</span> <span class="o-slate">main*</span> <span class="o-add">+12</span> <span class="o-del">-3</span> <span class="o-dim">│</span> <span class="o-dim">◔ 1h 33m</span> <span class="o-dim">│</span> <span class="o-dim">Cost ~$1.24</span> <span class="o-dim">│</span> <span class="o-dim">Now 14:32</span>
<span class="o-dim">Context</span> <span class="o-ok">■■■■</span><span class="o-dim">□□□□□□</span> <span class="o-ok">45%</span> <span class="o-dim">│</span> <span class="o-dim">5h</span> <span class="o-ok">■■</span><span class="o-dim">□□□□□□□□</span> <span class="o-ok">25%</span> <span class="o-dim">resets 19:00</span> <span class="o-dim">(2h 15m)</span> <span class="o-dim">│</span> <span class="o-dim">7d</span> <span class="o-ok">■■■■■■</span><span class="o-dim">□□□□</span> <span class="o-ok">61%</span> <span class="o-dim">resets Mon 08:00</span></pre>

### 字符：字体里普遍有、三个终端实测一致

选字符看两条：**字体里普遍有这个字**（缺字形时终端会借别的字体来画，可能画宽、压住旁边的字），以及**在 Ghostty、iTerm2、「终端」App 里实测一致**。2026-11-30 在作者电脑上实测，Ghostty 用默认字体 JetBrains Mono：

| 用途 | 采用 | Ghostty | iTerm2 | 「终端」App | 没采用的候选 |
|---|---|---|---|---|---|
| 进度条 | `■□` | 正常 | 正常 | 正常 | `▰▱` 在 Ghostty 里压字；`━─` 太细，满和空分不清；`█░` 是 claude-hud 在用的 |
| 分隔符 | `│` | 正常 | 正常 | 正常 | `❘` 在 JetBrains Mono 里没有字形 |
| 用时图标 | `◔` | 正常 | 正常 | 正常 | `⏱️` 是否要补空格，各终端结论相反，没法两头都对；`◷` 在 JetBrains Mono 里没有字形 |
| 约等于 | `~` | — | — | — | `≈` 在部分中文终端里会显示成两格宽 |

`■□│` 在 Unicode 里属于「宽度不确定」的一类：如果用户把终端设成「宽度不确定的字符按两格算」，会错位。这种设置很少见，claude-hud 等同类项目也都用这类字符，接受这个风险。

## 三、参考：两个项目能显示什么

### 数据从哪来

能显示什么，取决于数据来源。第一版已经定了只用前两种：

| 来源 | 说明 | 第一版 |
|---|---|---|
| 官方 JSON | 工具每次刷新时传进来的数据 | 能做 |
| git | one-hud 自己运行 git 查 | 能做 |
| 会话记录 | 读工具写在本地的对话流水账 | 不做，已定第一版不读 |
| 工具配置文件 | 读 Claude 的 `CLAUDE.md`、`settings.json`、`.mcp.json` 等 | 不做 |
| 自己记账 | 两次刷新之间保存数据，比如每天累计费用、输出速度 | 不做，第一版程序不留状态 |
| 系统命令 | 比如查内存占用 | 不做，跟写代码无关 |

### claude-hud

> 依据：提交 `936d537` 的 `src/config.ts`（全部显示开关）和 `tests/golden/expected.txt`（测试里存的真实输出）。

<pre class="term"><span class="term-label">claude-hud 默认</span><span class="t-cyan">[Opus 5.5]</span> <span class="t-dim">│</span> <span class="t-yellow">my-project</span> <span class="t-magenta">git:(</span><span class="t-cyan">main*</span><span class="t-magenta">)</span>
<span class="t-dim">Context</span> <span class="t-green">████</span><span class="t-dim">░░░░░░</span> <span class="t-green">45%</span> <span class="t-dim">│</span> <span class="t-dim">Usage</span> <span class="t-blue">██</span><span class="t-dim">░░░░░░░░</span> <span class="t-blue">25%</span> (resets in 1h 30m)</pre>

<pre class="term"><span class="term-label">claude-hud 全部打开（节选）</span><span class="t-cyan">[Opus 5.5 ◑ high]</span> <span class="t-dim">│</span> <span class="t-yellow">my-project</span> <span class="t-magenta">git:(</span><span class="t-cyan">main* [+2]</span><span class="t-magenta">)</span> ⎇ feat-auth <span class="t-dim">│</span> auth-fix <span class="t-dim">│</span> CC v2.1.286 <span class="t-dim">│</span> ⏱️  1h 0m <span class="t-dim">│</span> Cost $1.23 | Today $3.20
<span class="t-dim">Context</span> <span class="t-green">████</span><span class="t-dim">░░░░░░</span> <span class="t-green">45%</span> <span class="t-dim">│</span> <span class="t-dim">Usage</span> <span class="t-blue">██</span><span class="t-dim">░░░░░░░░</span> <span class="t-blue">25%</span> (resets in 1h 30m) | <span class="t-dim">Weekly</span> <span class="t-pink">████████</span><span class="t-dim">░░</span> <span class="t-pink">85%</span> (resets in 1d)
<span class="t-dim">Cache ⏱ until 12:04 PM</span> │ <span class="t-dim">Cache hit 91.0%</span>
<span class="t-dim">2 CLAUDE.md | 1 rules | 2 MCPs | 1 hooks</span>
<span class="t-orange">◐</span> Edit: <span class="t-dim">.../auth.test.ts</span> | <span class="t-green">✓</span> Read <span class="t-dim">×1</span> | <span class="t-green">✓</span> Grep <span class="t-dim">×1</span> | <span class="t-green">✓</span> Bash <span class="t-dim">×1</span> | <span class="t-dim">+1 more</span>
<span class="t-orange">◐</span> <span class="t-magenta">general-purpose</span>: Run the full test suite <span class="t-dim">(5m 0s)</span>
<span class="t-yellow">▸</span> Fix authentication bug <span class="t-dim">(1/3)</span>
<span class="t-dim">Started: 2026-10-01 11:00 │ Last reply: 1m ago</span>
<span class="t-dim">Tokens 262k (in: 6k, out: 2k, cache: 254k)</span>
<span class="t-dim">Compactions: 1</span></pre>

| 显示项 | 样例 | 数据来源 | 第一版 |
|---|---|---|---|
| 模型 | `[Opus 5.5]` | 官方 JSON | 能做 |
| 推理强度 | `◑ high` | 官方 JSON | 能做 |
| 接入方标签 | `Bedrock`、`Vertex` | 按环境变量和模型名推断（未细查） | 待定 |
| 项目目录 | `my-project` | 官方 JSON | 能做 |
| 附加目录 | `+shared-lib` | 官方 JSON | 能做 |
| git 分支与改动标记 | `git:(main*)` | git | 能做 |
| git 文件统计、领先落后、worktree | `!1 ?1`、`⎇ feat-auth` | git | 能做 |
| 上下文进度条 | `█████░░░░░ 45%`，也能显示成 `90k/200k` 或剩余比例 | 官方 JSON | 能做 |
| 当前上下文 token 构成 | `(in: 12k, cache: 172k)`，上下文快满时才出现 | 官方 JSON | 能做 |
| 5 小时 / 7 天额度 | `Usage ███░░ 25% (resets in 1h 30m)` | 官方 JSON | 能做 |
| 额度用完提示 | `⚠ Limit reached` | 官方 JSON | 能做 |
| 费用 | `Cost $1.23` | 官方 JSON | 能做 |
| 今日 / 本周累计费用 | `Today $3.20`、`Week $18.50` | 自己记账 | 不做 |
| 会话时长 | `⏱️ 1h 0m` | 官方 JSON | 能做 |
| 会话名 | `auth-fix` | 官方 JSON | 能做 |
| 工具版本 | `CC v2.1.286` | 官方 JSON | 能做 |
| 输出风格 | `style: Explanatory` | 官方 JSON | 能做 |
| 提示缓存到期时间、命中率 | `Cache ⏱ until 12:04 PM`、`Cache hit 91.0%` | 官方 JSON | 能做 |
| 输出速度 | tokens/s | 自己记账 | 不做 |
| 内存占用 | | 系统命令 | 不做 |
| 配置计数 | `2 CLAUDE.md │ 1 rules │ 2 MCPs │ 1 hooks` | 工具配置文件 | 不做 |
| 登录账号 | 邮箱或用户名 | 读 `~/.claude.json` | 不做，涉及个人信息 |
| 正在执行的工具 | `◐ Edit: auth.ts │ ✓ Read ×3` | 会话记录 | 不做 |
| 子代理 | `◐ general-purpose: Run the full test suite (5m 0s)` | 会话记录 | 不做 |
| 待办进度 | `▸ Fix authentication bug (1/3)` | 会话记录 | 不做 |
| 技能、MCP 状态 | `✓ Skills (1)`、`✓ MCPs (1): github` | 会话记录 | 不做 |
| 会话累计 token（含缓存拆分） | `Tokens 262k (in: 6k, out: 2k, cache: 254k)` | 会话记录 | 不做。官方 JSON 有累计输入、输出两个数，能做不带缓存的简化版 |
| 压缩次数、开始时间、上次回复 | `Compactions: 1`、`Last reply: 1m ago` | 会话记录 | 不做 |
| 自定义文字 | 用户在配置里写的一行字 | 配置 | 待定 |

其他能力：两种排版（按类分行，或者全挤一行）；显示项顺序、哪几项并成一行都能调；有中文界面；颜色和进度条字符能改；终端窄了自动折行。

### token-tracker

> 依据：提交 `990ef70` 的 README 和 `templates/claude_statusline.py`。

<pre class="term"><span class="term-label">token-tracker（Claude Code，四行）</span><span class="t-green">[token-tracker]</span><span class="t-dim">(</span><span class="t-magenta">main</span><span class="t-dim">)</span> <span class="t-dim">│</span> <span class="t-pink">Total: 54.0M</span> <span class="t-dim">│</span> <span class="t-pink">Cost: $54.07</span> <span class="t-dim">│</span> <span class="t-pink">Code:</span> <span class="t-green">+336</span> <span class="t-red">-105</span>
<span class="t-pink">Limit: 5h:</span><span class="t-green">█</span><span class="t-dim">░░░░░</span> <span class="t-pink">21%</span> <span class="t-dim">(2h12m)</span> <span class="t-dim">│</span> <span class="t-pink">7d:</span><span class="t-green">███</span><span class="t-dim">░░░</span> <span class="t-pink">44%</span> <span class="t-dim">(3d21h)</span> <span class="t-dim">│</span> <span class="t-pink">1.0M Ctx:</span><span class="t-yellow">███</span><span class="t-dim">░░░</span> <span class="t-pink">58%</span>
<span class="t-orange">Tokens: in 582k, out 934, cache 581k</span> <span class="t-dim">│</span> <span class="t-orange">Out TPS: 60 tokens/s</span>
<span class="t-blue">Model: Opus 4.8/xhigh/nofast</span> <span class="t-dim">│</span> <span class="t-blue">Duration: 3h41m</span> <span class="t-dim">│</span> <span class="t-blue">Remote: github</span></pre>

| 行 | 显示项 | 样例 | 数据来源 | 第一版 |
|---|---|---|---|---|
| 1 | 项目、分支、工作区相对上次提交的增删行 | `[token-tracker](main +12 -3)` | git | 能做 |
| 1 | 会话累计 token | `Total: 54.0M` | 会话记录 | 不做 |
| 1 | 费用 | `Cost: $54.07` | 官方 JSON | 能做 |
| 1 | 本会话 Claude 改的代码行数 | `Code: +336 -105` | 官方 JSON | 能做 |
| 2 | 5 小时 / 7 天额度，带倒计时 | `5h: ██░ 21% (2h12m)` | 官方 JSON | 能做 |
| 2 | 上下文窗口大小与已用比例 | `1.0M Ctx: ███░ 58%` | 官方 JSON | 能做 |
| 3 | 当前上下文 token 构成 | `Tokens: in 582k, out 934, cache 581k` | 官方 JSON | 能做 |
| 3 | 输出速度 | `Out TPS: 60 tokens/s` | 自己记账：用两次刷新间的 API 耗时差算，存在 `tt-status.json` | 不做 |
| 4 | 模型 / 推理强度 / 快速模式 | `Model: Opus 4.8/xhigh/nofast` | 官方 JSON | 能做 |
| 4 | 会话时长 | `Duration: 3h41m` | 官方 JSON | 能做 |
| 4 | 仓库托管方 | `Remote: github` | 官方 JSON 或 git（未细查） | 能做 |

其他能力：终端窄了先去掉倒计时，再把进度条换成纯数字；API 用户没有额度，第二行只剩上下文；6 套配色主题；Kimi 是单行，Codex 是回答后追加两行纯文本。

### 两个项目的差别

- **都把「我在哪、用什么」放第一行**，进度条集中放一行
- **claude-hud 默认克制**：两行、四类信息，其余三十多项靠开关打开；**token-tracker 默认就是四行**，信息密
- **token-tracker 每项前面都有标签**（`Total:`、`Cost:`），好认但占宽度；claude-hud 只给进度条加标签
- **都用倒计时显示重置时间**；one-hud 显示具体时刻，5 小时额度另加倒计时


## 四、没采用的做法

- **方案 A 克制（两行）**：只有模型、项目与分支、上下文、额度。看不到费用和用时，API 用户第二行只剩上下文，太空
- **方案 C 全面（四行）**：学 token-tracker 按类分四行，多了会话名、仓库托管方、当前上下文构成、会话累计 token、提示缓存到期等。占四行，对话区被压缩，大部分信息平时不看
- **油量表**（`E ■■■□□ F 剩 55%`，显示剩余）：跟大家看「已用」的习惯相反，不够直观
- **阶梯格**（`▁▂▃▄▅`）、**指针式**（`E ━━◆━━ F`）：用到的字符在中文终端里宽度不确定
- **只显示重置时刻、不显示倒计时**：作者希望 5 小时额度能直接看到还剩多久，改为加倒计时
- **Claude 每 10 秒定时刷新**（`refreshInterval`）：能让用时、当前时间、倒计时保持准确，但两个工具行为会不一致；作者选择都只在交互时刷新
