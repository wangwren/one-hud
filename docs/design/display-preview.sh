#!/bin/bash
# one-hud 状态栏显示效果预览（方案 B 定稿，规格见 docs/design/display.md）。
# 浏览器里的样例换了字体，只能示意；字符和颜色的实际效果以在真实终端里运行本脚本为准：
#   bash docs/design/display-preview.sh
# 只往终端打印几行带颜色的文字，不读写任何文件。
R=$'\033[0m'; DIM=$'\033[2m'; BOLD=$'\033[1m'
AMBER=$'\033[38;5;136m'; SLATE=$'\033[38;5;67m'; ADD=$'\033[38;5;65m'; DEL=$'\033[38;5;131m'
OK=$'\033[38;5;30m'; WARN=$'\033[38;5;166m'; CRIT=$'\033[38;5;160m'
FULL='■'; EMPTY='□'

color_of() { if (( $1 >= 90 )); then printf '%s' "$CRIT"; elif (( $1 >= 70 )); then printf '%s' "$WARN"; else printf '%s' "$OK"; fi; }
# bar 百分比 [替代百分比的文字]
bar() {
  local pct=$1 text=${2:-$1%} n=10 k i c
  k=$(( (pct * n + 50) / 100 )); c=$(color_of "$pct")
  printf '%s' "$c"; for ((i = 0; i < k; i++)); do printf '%s' "$FULL"; done
  printf '%s%s' "$R" "$DIM"; for ((i = k; i < n; i++)); do printf '%s' "$EMPTY"; done
  printf '%s %s%s%s' "$R" "$c" "$text" "$R"
}
pct() { printf '%s%s%%%s' "$(color_of "$1")" "$1" "$R"; }
sep() { printf ' %s│%s ' "$DIM" "$R"; }
dim() { printf '%s%s%s' "$DIM" "$1" "$R"; }
model() { printf '%s%s%s %s%s%s' "$AMBER" "$1" "$R" "$DIM" "$2" "$R"; }
repo() { # 分支 增 删
  printf '%sone-hud%s %s%s%s' "$BOLD" "$R" "$SLATE" "$1" "$R"
  [ -n "$2" ] && printf ' %s%s%s' "$ADD" "$2" "$R"
  [ -n "$3" ] && printf ' %s%s%s' "$DEL" "$3" "$R"
  return 0
}
left_zh() { printf ' '; if [ "$2" = bright ]; then printf '(%s)' "$1"; else dim "($1)"; fi; }
left_en() { if [ "$2" = bright ]; then printf '(%s)' "$1"; else dim "($1)"; fi; }
title() { printf '\n%s%s%s\n' "$BOLD" "$1" "$R"; }
lang() { printf '  %s%s%s\n' "$DIM" "$1" "$R"; }

title "1. Claude 订阅用户，平时"
lang "中文"
printf '  '; model "Opus 5.5" high; sep; repo "main*" +12 -3; sep; dim "◔ 1h 33m"; sep; dim "费用 ~\$1.24"; sep; dim "现在 14:32"; echo
printf '  '; dim "上下文"; printf ' '; bar 45; sep; dim "5小时"; printf ' '; bar 25; printf ' '; dim "19:00 重置"; left_zh "2h 15m"; sep; dim "7天"; printf ' '; bar 61; printf ' '; dim "周一 08:00 重置"; echo
lang "English"
printf '  '; model "Opus 5.5" high; sep; repo "main*" +12 -3; sep; dim "◔ 1h 33m"; sep; dim "Cost ~\$1.24"; sep; dim "Now 14:32"; echo
printf '  '; dim "Context"; printf ' '; bar 45; sep; dim "5h"; printf ' '; bar 25; printf ' '; dim "resets 19:00"; printf ' '; left_en "2h 15m"; sep; dim "7d"; printf ' '; bar 61; printf ' '; dim "resets Mon 08:00"; echo

title "2. Claude 订阅用户，快满了：上下文 92%、5 小时额度用完、7 天 78%；改动上千行"
lang "中文"
printf '  '; model "Opus 5.5" high; sep; repo "main*" +1.2k -340; sep; dim "◔ 3h 05m"; sep; dim "费用 ~\$16.80"; sep; dim "现在 17:46"; echo
printf '  '; dim "上下文"; printf ' '; bar 92; sep; dim "5小时"; printf ' '; bar 100 "已用完"; printf ' '; dim "19:00 重置"; left_zh "42m" bright; sep; dim "7天"; printf ' '; bar 78; printf ' '; dim "周一 08:00 重置"; echo
lang "English"
printf '  '; model "Opus 5.5" high; sep; repo "main*" +1.2k -340; sep; dim "◔ 3h 05m"; sep; dim "Cost ~\$16.80"; sep; dim "Now 17:46"; echo
printf '  '; dim "Context"; printf ' '; bar 92; sep; dim "5h"; printf ' '; bar 100 "used up"; printf ' '; dim "resets 19:00"; printf ' '; left_en "42m" bright; sep; dim "7d"; printf ' '; bar 78; printf ' '; dim "resets Mon 08:00"; echo

title "3. Claude 用 API key 或接 DeepSeek：没有额度数据，第二行只剩上下文"
lang "中文"
printf '  '; model "Opus 5.5" high; sep; repo "main*" +12 -3; sep; dim "◔ 1h 33m"; sep; dim "费用 ~\$1.24"; sep; dim "现在 14:32"; echo
printf '  '; dim "上下文"; printf ' '; bar 45; echo
lang "English"
printf '  '; model "Opus 5.5" high; sep; repo "main*" +12 -3; sep; dim "◔ 1h 33m"; sep; dim "Cost ~\$1.24"; sep; dim "Now 14:32"; echo
printf '  '; dim "Context"; printf ' '; bar 45; echo

title "4. Antigravity：官方不给用时，这一块不显示"
lang "中文"
printf '  '; model "Gemini Pro" high; sep; repo "main*" +12 -3; sep; dim "费用 ~\$0.80"; sep; dim "现在 14:32"; echo
printf '  '; dim "上下文"; printf ' '; bar 30; sep; dim "5小时"; printf ' '; bar 40; printf ' '; dim "21:00 重置"; left_zh "4h 10m"; sep; dim "每周"; printf ' '; bar 22; printf ' '; dim "周一 08:00 重置"; echo
lang "English"
printf '  '; model "Gemini Pro" high; sep; repo "main*" +12 -3; sep; dim "Cost ~\$0.80"; sep; dim "Now 14:32"; echo
printf '  '; dim "Context"; printf ' '; bar 30; sep; dim "5h"; printf ' '; bar 40; printf ' '; dim "resets 21:00"; printf ' '; left_en "4h 10m"; sep; dim "Weekly"; printf ' '; bar 22; printf ' '; dim "resets Mon 08:00"; echo

title "5. 会话刚开始：还没有上下文数据，也还没有改动"
lang "中文"
printf '  '; model "Opus 5.5" high; sep; repo "main"; sep; dim "◔ 0m"; sep; dim "现在 09:05"; echo
printf '  '; dim "5小时"; printf ' '; bar 3; printf ' '; dim "13:00 重置"; left_zh "3h 55m"; sep; dim "7天"; printf ' '; bar 40; printf ' '; dim "周一 08:00 重置"; echo
lang "English"
printf '  '; model "Opus 5.5" high; sep; repo "main"; sep; dim "◔ 0m"; sep; dim "Now 09:05"; echo
printf '  '; dim "5h"; printf ' '; bar 3; printf ' '; dim "resets 13:00"; printf ' '; left_en "3h 55m"; sep; dim "7d"; printf ' '; bar 40; printf ' '; dim "resets Mon 08:00"; echo

title "6. 终端只有 60 列宽：去掉重置时刻和进度条，5 小时额度的倒计时保留；再丢当前时间、增删行、用时"
lang "中文"
printf '  '; model "Opus 5.5" high; sep; repo "main*"; sep; dim "费用 ~\$1.24"; echo
printf '  '; dim "上下文"; printf ' '; pct 45; sep; dim "5小时"; printf ' '; pct 25; printf ' '; dim "(2h 15m)"; sep; dim "7天"; printf ' '; pct 61; echo
lang "English"
printf '  '; model "Opus 5.5" high; sep; repo "main*"; sep; dim "Cost ~\$1.24"; echo
printf '  '; dim "Context"; printf ' '; pct 45; sep; dim "5h"; printf ' '; pct 25; printf ' '; dim "(2h 15m)"; sep; dim "7d"; printf ' '; pct 61; echo
echo
