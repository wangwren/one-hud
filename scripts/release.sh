#!/bin/bash
# one-hud 发版脚本，作者在自己的 Mac 上运行。不含任何证书或密码。
#
#   scripts/release.sh build     检查 → 测试 → 编译两种芯片 → 合成一个程序 → 临时签名 → 打包到 dist/
#   scripts/release.sh publish   列出要做的事，确认后：推送 main → 打 tag 并推送 → 建 GitHub Release 并上传
#                                （压缩包、校验文件、install.sh；用户从 Releases 地址下载 install.sh）
#
# 流程说明见 docs/design/architecture.md 第八节。版本号取自 Cargo.toml，Release 说明取自 CHANGELOG.md。
# 用 macOS 自带的 bash 3.2 也能运行。变量后面紧跟中文时要写成 ${变量}，否则 bash 3.2 会把中文当成变量名的一部分。

set -euo pipefail

cd "$(dirname "$0")/.."

ASSET="one-hud-macos.tar.gz"
DIST="dist"
TARGETS="aarch64-apple-darwin x86_64-apple-darwin"

die() {
  echo "release: $*" >&2
  exit 1
}

version() {
  sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1
}

# CHANGELOG.md 里某个版本的段落（不含标题行）
notes() {
  awk -v head="## v$1" 'index($0, head) == 1 { found = 1; next } found && /^## / { exit } found { print }' CHANGELOG.md
}

check() {
  [ "$(git rev-parse --abbrev-ref HEAD)" = "main" ] || die "不在 main 分支"
  [ -z "$(git status --porcelain)" ] || die "有未提交的改动"
  local v
  v=$(version)
  [ -n "$v" ] || die "Cargo.toml 里读不到版本号"
  git fetch --quiet --tags origin || die "拉取远端 tag 失败"
  if git rev-parse --quiet --verify "refs/tags/v$v" >/dev/null; then
    die "tag v$v 已经存在，先改 Cargo.toml 的版本号"
  fi
  [ -n "$(notes "$v" | tr -d '[:space:]')" ] || die "CHANGELOG.md 里没有 v$v 的段落"
}

build() {
  check
  local v archs
  v=$(version)
  cargo fmt --check
  cargo clippy --all-targets -- -D warnings
  cargo test
  rm -rf "$DIST"
  mkdir -p "$DIST"
  for target in $TARGETS; do
    cargo build --release --target "$target"
  done
  lipo -create -output "$DIST/one-hud" \
    target/aarch64-apple-darwin/release/one-hud \
    target/x86_64-apple-darwin/release/one-hud
  archs=$(lipo -archs "$DIST/one-hud")
  for arch in arm64 x86_64; do
    case " $archs " in
      *" $arch "*) ;;
      *) die "合成后的程序缺少 $arch 版本，现有：$archs" ;;
    esac
  done
  # 临时签名，不需要开发者账号；Apple 芯片要求程序至少带这个签名才能运行。
  # 以后加苹果认证：在这里换成 Developer ID 证书签名（--options runtime --timestamp），
  # 再打成 zip 用 xcrun notarytool submit --wait 提交，要点见 architecture.md 第八节。
  codesign --force --sign - "$DIST/one-hud"
  codesign --verify --strict "$DIST/one-hud"
  [ "$("$DIST/one-hud" --version)" = "one-hud $v" ] || die "程序报的版本号不是 $v"
  tar -czf "$DIST/$ASSET" -C "$DIST" one-hud
  (cd "$DIST" && shasum -a 256 "$ASSET" >"$ASSET.sha256")
  git rev-parse HEAD >"$DIST/COMMIT"
  echo
  echo "打包完成：${DIST}/${ASSET}（芯片：${archs}）"
  echo "校验值：$(cut -d' ' -f1 "$DIST/$ASSET.sha256")"
}

publish() {
  check
  local v answer
  v=$(version)
  [ -f "$DIST/$ASSET" ] && [ -f "$DIST/$ASSET.sha256" ] || die "dist/ 里没有打包好的文件，先运行 build"
  [ "$(cat "$DIST/COMMIT" 2>/dev/null)" = "$(git rev-parse HEAD)" ] ||
    die "dist/ 里的程序不是用当前提交打包的，重新运行 build"
  echo "将要："
  echo "  1. git push origin main"
  echo "  2. 打 tag v$v 并推送"
  echo "  3. 建 GitHub Release v${v}，上传 ${ASSET}、${ASSET}.sha256、install.sh"
  echo "Release 说明（取自 CHANGELOG.md）："
  notes "$v"
  printf '确认公开发布？输入 yes 继续：'
  read -r answer
  [ "$answer" = "yes" ] || die "已取消，什么都没做"
  git push origin main
  git tag -a "v$v" -m "v$v"
  git push origin "v$v"
  notes "$v" >"$DIST/notes.md"
  gh release create "v$v" "$DIST/$ASSET" "$DIST/$ASSET.sha256" install.sh \
    --title "v$v" --notes-file "$DIST/notes.md"
}

case "${1:-}" in
  build) build ;;
  publish) publish ;;
  *)
    echo "用法：scripts/release.sh build | publish" >&2
    exit 1
    ;;
esac
