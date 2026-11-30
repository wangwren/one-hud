#!/bin/sh
# one-hud 安装脚本：下载最新版放到 ~/.local/bin/one-hud，然后运行 one-hud setup。
# 重跑就是更新：新版覆盖同一个位置，各工具的配置不用动。
#
#   curl -fsSL https://github.com/wangwren/one-hud/releases/latest/download/install.sh | sh
#
# 可选环境变量：
#   ONE_HUD_VERSION=v0.1.0       安装指定版本（默认最新版）
#   ONE_HUD_DOWNLOAD_BASE=<地址>  换下载地址，测试用，支持 file://
#
# 只用 macOS 自带的 sh、curl、tar、shasum。不会修改你的 shell 配置文件。

set -eu

REPO="wangwren/one-hud"
ASSET="one-hud-macos.tar.gz"

say() {
  printf '%s\n' "$1"
}

fail() {
  printf 'one-hud: %s\n' "$1" >&2
  exit 1
}

# 下载 $1 存到 $2。10 秒连不上就放弃，最多重试 2 次，不会一直卡着
fetch() {
  curl -fsSL --connect-timeout 10 --retry 2 "$1" -o "$2" ||
    fail "下载失败，可能连不上 GitHub。如果你在用代理，先在这个终端里设置 https_proxy 再重试 / Download failed, GitHub may be unreachable. If you use a proxy, set https_proxy in this terminal and retry"
}

# 整个脚本放在一个函数里，最后一行才调用：用 curl | sh 运行时，下载中断也不会只执行半截
main() {
  [ "$(uname -s)" = "Darwin" ] || fail "目前只支持 macOS / Only macOS is supported for now"
  [ -n "${HOME:-}" ] || fail "环境变量 HOME 没有设置 / HOME is not set"
  bin_dir="$HOME/.local/bin"
  shown="~/.local/bin"

  if [ -n "${ONE_HUD_DOWNLOAD_BASE:-}" ]; then
    base="$ONE_HUD_DOWNLOAD_BASE"
  elif [ -n "${ONE_HUD_VERSION:-}" ]; then
    base="https://github.com/$REPO/releases/download/$ONE_HUD_VERSION"
  else
    base="https://github.com/$REPO/releases/latest/download"
  fi

  tmp=$(mktemp -d "${TMPDIR:-/tmp}/one-hud.XXXXXX")
  trap 'rm -rf "$tmp"' EXIT
  trap 'exit 1' INT TERM

  say "下载 / Downloading: $base/$ASSET"
  fetch "$base/$ASSET" "$tmp/$ASSET"
  fetch "$base/$ASSET.sha256" "$tmp/$ASSET.sha256"
  (cd "$tmp" && shasum -a 256 -c "$ASSET.sha256" >/dev/null 2>&1) ||
    fail "校验不通过，已停止安装 / Checksum mismatch, installation stopped"

  tar -xzf "$tmp/$ASSET" -C "$tmp" || fail "解压失败 / Failed to extract"
  [ -f "$tmp/one-hud" ] || fail "压缩包里没有 one-hud / one-hud is missing from the archive"
  chmod 755 "$tmp/one-hud"
  mkdir -p "$bin_dir"
  mv -f "$tmp/one-hud" "$bin_dir/one-hud"
  say "已安装 / Installed: $shown/one-hud ($("$bin_dir/one-hud" --version))"
  say ""

  # 用 curl | sh 运行时，标准输入是脚本本身，要把提问接到终端上；拿不到终端就不提问
  if (exec </dev/tty) 2>/dev/null; then
    "$bin_dir/one-hud" setup </dev/tty
  else
    "$bin_dir/one-hud" setup </dev/null
  fi

  case ":${PATH:-}:" in
    *":$bin_dir:"*) ;;
    *)
      say ""
      say "$shown 不在 PATH 里。想在终端里直接输入 one-hud，把下面这行加进 ~/.zshrc："
      say "$shown is not in your PATH. To run one-hud directly, add this line to ~/.zshrc:"
      say "  export PATH=\"\$HOME/.local/bin:\$PATH\""
      ;;
  esac
}

main "$@"
