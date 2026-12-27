# TUI Suite

Terminal apps in Rust, built with [ratatui](https://ratatui.rs), and the shared crates behind some of them.

**Status: an early collection, not finished products.** Of the 154 apps, 36 do their main job, 15 do part of it, and 99 are screens filled with made-up example data. The [status table](#status-of-the-apps) says which is which. There are no releases; you run the apps from source.

## Try one

You need [Rust](https://rustup.rs) and a C compiler (on macOS: `xcode-select --install`).

```sh
git clone https://github.com/GeorgeQLe/gtui-suite.git
cd gtui-suite
cargo run -p csv-viewer -- your-file.csv
```

In csv-viewer, `/` searches, `f` filters the current column, `s` then Enter sorts by it, `?` shows all keys and `q` quits. In most apps `q` or `Esc` quits.

Run a single app with `cargo run -p <name>`. Building everything at once (`cargo build`) takes a long time and several gigabytes of disk space.

## Status of the apps

This comes from reading the code of every app. It does not mean that each one was tested by hand.

### Working (36)

| App | What it does |
| --- | --- |
| `api-tester` | HTTP API testing with collections and environments |
| `ascii-table` | ASCII/Unicode character table |
| `base64-tool` | Base64 encode/decode utility |
| `cheatsheet-browser` | Search and browse command cheat sheets |
| `clipboard-manager` | Clipboard history manager with search and categories |
| `color-converter` | Color format converter (hex, rgb, hsl) |
| `config-editor` | Configuration file editor with syntax highlighting |
| `countdown-timer` | Multiple countdown timers |
| `csv-viewer` | CSV/TSV viewer with sorting, filtering and search |
| `diff-tool` | File and directory diff with side-by-side view |
| `disk-analyzer` | Disk usage of a folder, with size bars |
| `docker-manager` | Docker/Podman container and image management |
| `epoch-converter` | Unix timestamp converter |
| `file-manager` | Dual-pane file manager with preview support |
| `git-client` | Git client: stage, commit, branches, stash and log. Pull and push only work for remotes that need no login. |
| `habit-tracker` | Track daily habits with streaks, quantitative goals, and correlation analysis |
| `hex-editor` | Binary file hex editor with search and editing |
| `json-explorer` | JSON viewer and editor with tree navigation |
| `kanban-standalone` | Local Kanban board with columns and cards |
| `log-viewer` | Multi-file log viewer with structured parsing |
| `note-manager-backlinks` | Bi-directional linked note manager (Roam/Obsidian style) |
| `note-manager-daily` | Daily notes journal with calendar navigation |
| `note-manager-folder` | Folder-based hierarchical note manager |
| `note-manager-zettelkasten` | Zettelkasten note-taking system with atomic notes and connections |
| `permissions-auditor-consumer` | Finds risky file permissions in your home folder |
| `personal-wiki` | Personal wiki with pages, categories, and revision history |
| `pomodoro-timer` | Pomodoro technique timer with statistics |
| `port-scanner-local` | Local network port scanner for device discovery |
| `queue-monitor-rabbitmq` | RabbitMQ queues, exchanges and messages through its management API |
| `regex-tester` | Regular expression tester with match highlighting |
| `stopwatch` | Multi-lap stopwatch |
| `task-manager` | Tasks and projects |
| `text-stats` | Text file statistics analyzer |
| `time-tracker` | Track time with projects, Pomodoro technique, and analytics |
| `typing-test` | Typing speed test |
| `unit-converter` | Unit conversion calculator |

### Partly working (15)

| App | What works, and what does not |
| --- | --- |
| `backup-manager` | Stores backup profiles and history. **It does not run backups yet.** |
| `db-client` | Runs queries on SQLite files. PostgreSQL and MySQL are not available yet. |
| `flashcard-trainer` | Decks and spaced repetition study. Existing cards cannot be browsed yet. |
| `hash-calculator` | MD5, SHA and CRC32 of typed text. |
| `jwt-debugger` | Decodes a token. It does not verify the signature. |
| `log-anomaly-detector` | Finds unusual lines in log files. Export is not available yet. |
| `network-monitor` | Lists network connections, on Linux only. The list is empty elsewhere. |
| `password-generator` | Random passwords and PINs. The passphrases use a very short word list, so do not rely on them. |
| `process-monitor` | Processes with cgroups and namespaces, on Linux only. Shows example data elsewhere. |
| `server-dashboard-ssh` | Keeps a list of servers. It does not connect to them or collect metrics yet. |
| `service-manager` | systemd services, on Linux only. Shows example data elsewhere. |
| `ssh-hub` | Stores SSH profiles, snippets and port forwards. It does not open connections yet. |
| `task-scheduler` | Stores tasks and schedules. **It does not run the commands yet.** |
| `uuid-generator` | UUID v4 and v7, ULID and NanoID. |
| `world-clock` | Clocks with fixed offsets from UTC. Daylight saving time is not applied. |

Only `clipboard-manager` and `json-explorer` put text on the system clipboard. In other apps a message such as "Copied" does not mean that anything was copied.

### Example data only (99)

These show how such an app could look. They do not read or change anything on your computer or a server, apart from their own settings file, and everything on screen is invented.

`acl-editor`, `alert-manager`, `attr-editor`, `bandwidth-monitor`, `battery-monitor`, `blame-viewer`, `bookmark-manager`, `bootloader-config`, `branch-manager`, `cargo-workspace-manager`, `changelog-generator`, `chat-client`, `ci-dashboard`, `cli-wizard-generator`, `commit-browser`, `complexity-analyzer`, `compose-manager`, `conflict-resolver`, `connection-tracker`, `container-logs`, `cpu-profiler`, `cron-manager`, `dead-code-finder`, `dependency-graph`, `dns-explorer`, `dns-manager`, `email-client`, `env-diff`, `fan-control`, `fd-inspector`, `firewall-manager`, `fstab-editor`, `git-stash-manager`, `git-worktree-manager`, `github-actions`, `gitlab-pipelines`, `gpu-monitor`, `grafana-browser`, `helm-browser`, `history-browser`, `hostname-manager`, `http-inspector`, `image-browser`, `inode-inspector`, `jenkins-dashboard`, `k8s-dashboard`, `kanban-integrated`, `latency-tester`, `license-checker`, `link-manager`, `locale-manager`, `man-browser`, `markdown-editor`, `memory-profiler`, `metrics-viewer`, `mount-manager`, `mtr-viewer`, `oom-monitor`, `outdated-deps`, `packet-analyzer`, `patch-creator`, `permissions-auditor-enterprise`, `pod-shell`, `podcast-player`, `port-scanner-full`, `port-scanner-passive`, `prometheus-browser`, `queue-monitor-kafka`, `queue-monitor-redis`, `quota-manager`, `rdp-manager`, `reflog-explorer`, `registry-browser`, `route-viewer`, `rss-reader`, `s3-browser`, `scp-browser`, `sensor-dashboard`, `server-dashboard-agent`, `sftp-client`, `snippet-manager`, `socket-stats`, `sqlite-browser`, `ssh-tunnel-manager`, `ssl-checker`, `submodule-manager`, `swap-manager`, `systemd-journal`, `terraform-state`, `timezone-selector`, `todo-scanner`, `trash-manager`, `user-manager`, `version-bumper`, `vnc-manager`, `wake-on-lan`, `whois-browser`, `wifi-manager`, `zombie-hunter`.

### Window managers (4)

`tui-shell-floating`, `tui-shell-fullscreen`, `tui-shell-tabbed` and `tui-shell-tiled` arrange placeholder windows. They cannot run the other apps yet.

## Shared crates

| Crate | What it is for |
| --- | --- |
| `tui-widgets` | Tables, trees, forms and a command palette |
| `tui-theme` | Color themes, including high contrast ones |
| `tui-keybinds` | Configurable keyboard shortcuts |
| `tui-shell` | Running several apps in one terminal |
| `tui-testing` | Snapshot and input tests for terminal screens |
| `tui-plugins` | Lua, WebAssembly and native plugins |

Few apps use them so far; most use ratatui directly.

## Development

```sh
cargo check -p <name>
cargo test -p <name>
```

Each app has a `SPEC.md` that describes its goal, which is often more than the app does today. `CLAUDE.md` describes the structure and conventions.
