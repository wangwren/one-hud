# one-hud

A unified status line for AI coding CLIs: one program for both Claude Code and Antigravity CLI, showing the model, context, rate limits, cost and git branch below your input.

[![Release](https://img.shields.io/github/v/release/wangwren/one-hud)](https://github.com/wangwren/one-hud/releases/latest)
[![License](https://img.shields.io/github/license/wangwren/one-hud)](LICENSE)
![Platform](https://img.shields.io/badge/platform-macOS-lightgrey)
![Rust](https://img.shields.io/badge/made%20with-Rust-orange)

[简体中文](README.md) | English

![one-hud in Claude Code](docs/images/claude-en.png)

## Highlights

- **One program, several tools**: Claude Code and Antigravity CLI share the same status line and look
- **Everything in two lines**: model, project and branch, session time, cost and current time on the first; context and rate limits on the second
- **Rate limits at a glance**: 5-hour and 7-day (or weekly) limits with progress bars and reset times, plus a countdown for the 5-hour limit; orange from 70%, red from 90%
- **Adapts to narrow terminals**: drops less important details in a fixed order instead of wrapping into a mess
- **Chinese and English display**
- **Safe to install and remove**: only the status line entry of each tool's settings is changed, the original is backed up first and restored on uninstall

## What You See

| Line | Example | Meaning |
|---|---|---|
| 1 | `Opus 5.5 high` | Model and effort level |
| | `my-project main* +12 -3` | Project and git branch; `*` means uncommitted changes, followed by lines added and removed |
| | `◔ 1h 33m` | Session time |
| | `Cost ~$1.24` | Estimated session cost at list price |
| | `Now 05:21` | Current time |
| 2 | `Context ■■■■■□□□□□ 45%` | Context used |
| | `5h ■■■□□□□□□□ 25% resets 07:36 (2h 15m)` | 5-hour limit: used, reset time, time left |
| | `7d ■■■■■■□□□□ 61% resets Fri 05:21` | 7-day limit (weekly limit in Antigravity) |

Parts without data are not shown.

Near the limit, bars turn orange from 70% and red from 90%, and show "used up" when exhausted:

![one-hud near the limit](docs/images/claude-limit-en.png)

In Antigravity CLI:

![one-hud in Antigravity CLI](docs/images/antigravity-en.png)

## Install

```sh
curl -fsSL https://github.com/wangwren/one-hud/releases/latest/download/install.sh | sh
```

The installer lists the tools found on your Mac; press Enter to set them all up. The status line appears in a new session or after your next message.

- **Update**: run the same command again
- **Uninstall**: `one-hud uninstall`
- **Change the language**: edit `~/.config/one-hud/config.toml`, `language = "en"` or `"zh"`

Runs on macOS (Apple silicon and Intel).

<details>
<summary>Build from source</summary>

Requires [Rust](https://rustup.rs):

```sh
git clone https://github.com/wangwren/one-hud.git
cd one-hud
cargo install --path .
one-hud setup
```

</details>

## Supported Tools

| Tool | Status |
|---|---|
| Claude Code | Supported |
| Antigravity CLI | Supported |
| Codex CLI | Not yet |

## Architecture

![one-hud architecture](docs/design/architecture.svg)

- Each time a tool refreshes its status line it starts one-hud and passes the session data (JSON) on standard input
- `hosts/` has one file per tool that turns its data into a common `Snapshot`
- `render/` only sees the snapshot and never knows which tool is calling, so supporting a new tool means adding one file under `hosts/` without touching the display code
- `install/` handles install and uninstall: it finds the installed tools, backs up their settings, and changes only the status line entry

The diagram labels are in Chinese; see [docs/design/architecture.md](docs/design/architecture.md) for the full design (in Chinese).

## License

[MIT](LICENSE)
