#!/bin/bash
# 打印 README 截图用的状态栏样例：用真实的 one-hud 程序、一个临时 git 仓库和一份样例会话数据，
# 在终端里显示 Claude Code、Antigravity CLI 的状态栏。在 Ghostty 等真实终端里运行，然后截图。
#
# 样例有三种：claude（平时）、claude-limit（额度快满：变橙、变红、已用完）、antigravity。
#
#   scripts/readme-demo.sh                  打印全部样例的中英文，每种前面有标题
#   scripts/readme-demo.sh claude zh        只打印一种，不带标题，方便清屏后直接截图
#
# 程序默认用 target/release/one-hud（没有就先 cargo build --release），也可以用 ONE_HUD_BIN 指定。
# 不读写你的任何配置：语言用临时目录里的配置文件指定，结束后临时目录会删掉。

set -euo pipefail

cd "$(dirname "$0")/.."
BIN="${ONE_HUD_BIN:-target/release/one-hud}"
[ -x "$BIN" ] || cargo build --release --quiet

TMP=$(mktemp -d "${TMPDIR:-/tmp}/one-hud-demo.XXXXXX")
trap 'rm -rf "$TMP"' EXIT

# 样例仓库：叫 my-project，在 main 分支上增加 12 行、删除 3 行
REPO="$TMP/my-project"
mkdir -p "$REPO"
git_() {
  GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 \
    git -C "$REPO" -c user.name=demo -c user.email=demo@example.com "$@" >/dev/null
}
git_ init -b main
for i in 1 2 3 4 5 6 7 8 9 10; do echo "line $i"; done >"$REPO/app.txt"
git_ add -A
git_ commit -m init
{
  for i in 4 5 6 7 8 9 10; do echo "line $i"; done
  for i in 1 2 3 4 5 6 7 8 9 10 11 12; do echo "new $i"; done
} >"$REPO/app.txt"

NOW=$(date +%s)
# 直接问终端要宽度。不能用 $(tput cols)：输出被 $(…) 接走时 tput 量不到终端，会退回默认的 80 列
COLUMNS=$(stty size </dev/tty 2>/dev/null | awk '{print $2}')
COLUMNS=${COLUMNS:-120}
# 窗口太窄时程序会按规则省掉重置时刻等内容，截出来的不是完整的样子
if [ "$COLUMNS" -lt 120 ]; then
  printf '\033[33m窗口只有 %s 列，会省掉部分内容。截图前请拉宽到 120 列以上（或在 Ghostty 里按 Cmd - 调小字号）\033[0m\n' "$COLUMNS" >&2
fi

claude_json() {
  cat <<EOF
{
  "cwd": "$REPO",
  "model": { "id": "claude-opus-5-5", "display_name": "Opus 5.5" },
  "effort": { "level": "high" },
  "workspace": { "current_dir": "$REPO", "project_dir": "$REPO" },
  "cost": { "total_cost_usd": 1.24, "total_duration_ms": 5610000 },
  "context_window": { "context_window_size": 200000, "used_percentage": 45 },
  "rate_limits": {
    "five_hour": { "used_percentage": 25, "resets_at": $((NOW + 2 * 3600 + 15 * 60)) },
    "seven_day": { "used_percentage": 61, "resets_at": $((NOW + 4 * 86400)) }
  }
}
EOF
}

# 额度快满：上下文 92%（红），5 小时额度用完（红，倒计时调亮），7 天额度 78%（橙）
claude_limit_json() {
  cat <<EOF
{
  "cwd": "$REPO",
  "model": { "id": "claude-opus-5-5", "display_name": "Opus 5.5" },
  "effort": { "level": "high" },
  "workspace": { "current_dir": "$REPO", "project_dir": "$REPO" },
  "cost": { "total_cost_usd": 16.8, "total_duration_ms": 11130000 },
  "context_window": { "context_window_size": 200000, "used_percentage": 92 },
  "rate_limits": {
    "five_hour": { "used_percentage": 100, "resets_at": $((NOW + 42 * 60)) },
    "seven_day": { "used_percentage": 78, "resets_at": $((NOW + 3 * 86400)) }
  }
}
EOF
}

antigravity_json() {
  cat <<EOF
{
  "cwd": "$REPO",
  "model": { "id": "Gemini 4 Neon (High)", "display_name": "Gemini 4 Neon (High)", "effort": "high" },
  "workspace": { "current_dir": "$REPO", "project_dir": "$REPO" },
  "context_window": { "context_window_size": 1048576, "used_percentage": 30 },
  "quota": {
    "gemini-5h": { "remaining_fraction": 0.6, "reset_in_seconds": $((3 * 3600 + 10 * 60)) },
    "gemini-weekly": { "remaining_fraction": 0.78, "reset_in_seconds": $((5 * 86400)) }
  },
  "terminal_width": $COLUMNS,
  "cost": { "total_usd": 0.8 }
}
EOF
}

# show <claude|claude-limit|antigravity> <zh|en>
show() {
  local config="$TMP/config-$2" json="${1//-/_}_json" host="${1%%-*}"
  mkdir -p "$config/one-hud"
  echo "language = \"$2\"" >"$config/one-hud/config.toml"
  "$json" | XDG_CONFIG_HOME="$config" COLUMNS="$COLUMNS" "$BIN" --host="$host"
}

if [ $# -eq 2 ]; then
  show "$1" "$2"
  exit 0
fi
for sample in claude claude-limit antigravity; do
  for lang in zh en; do
    printf '\n\033[2m── %s · %s ──\033[0m\n' "$sample" "$lang"
    show "$sample" "$lang"
  done
done
echo
