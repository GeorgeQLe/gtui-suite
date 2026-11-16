# Spec interview log

Moved from CLAUDE.md on 2026-11-16. Historical record; counts and implementation status below are as of the interviews, not current. Current workspace members are in `Cargo.toml`.

## Spec Interview Progress

Detailed specs are being developed through interviews. To resume, ask Claude to "continue the spec interviews".

### Completed Specs (Fully Detailed)

| Crate | Status | Key Decisions |
|-------|--------|---------------|
| **tui-widgets** | Done | Internal state management, Ratatui StatefulWidget trait, full animation system (on-demand tick), rich cell widgets with inline editing, Excel-style multi-select, callback props for events |
| **tui-theme** | Done | Multiple color palettes (24-bit/256/16), layered overrides with inheritance, state-level widget styles, hot reload, compiled Rust presets |
| **tui-keybinds** | Done | Leader key pattern (configurable), full macro recording to TOML, error on conflict, expression+context conditions, full vim/emacs presets |
| **tui-shell** | Done | Hybrid app launch (in-process/subprocess), Unix domain sockets IPC, sandboxed buffers, full session restore, multi-workspace support, binary split tiling |
| **tui-testing** | Done | Structured buffer snapshots, custom implementation, multi-runtime harnesses, checkpoint assertions, configurable timing, structured diffs |
| **tui-plugins** | Done | Multi-backend (Lua/WASM/Native), Lua via mlua primary, unified Plugin trait, sandboxed execution, phase 2 WASM support |

### Completed App Specs

All 49 apps have complete SPEC.md files. Implementation status varies by tier.

| Tier | Spec Status | Implementation | Apps |
|------|-------------|----------------|------|
| **Tier 1** (4) | Done | **Implemented** | habit-tracker, flashcard-trainer, time-tracker, cheatsheet-browser |
| **Tier 2** (10) | Done | **Implemented** | task-manager, note-manager-*, personal-wiki, config-editor, task-scheduler, service-manager, process-monitor |
| **Tier 3** (10) | Done | Pending | log-viewer, ssh-hub, backup-manager, server-dashboard-*, network-monitor, docker-manager, file-manager, diff-tool |
| **Tier 4** (9) | Done | Pending | hex-editor, csv-viewer, kanban-standalone, git-client, api-tester, ci-dashboard, k8s-dashboard, db-client, metrics-viewer |
| **Tier 5** (11) | Done | Pending | queue-monitor-*, chat-client, email-client, log-anomaly-detector, port-scanner-*, permissions-auditor-* |
| **Shell variants** (4) | Done | Pending | tui-shell-tiled, tui-shell-floating, tui-shell-tabbed, tui-shell-fullscreen |

### Key Architecture Decisions Made

#### tui-widgets
- **State**: Widgets own internal state (selection, scroll, etc.)
- **Focus**: Visual order Tab navigation, arrows/jk within widgets
- **Animation**: Full system with extended easing (bounce, elastic, cubic-bezier)
- **DataTable**: Virtual scroll, rich cells, inline edit, TSV clipboard default
- **TreeView**: Nerd Fonts, indent cap at 8 levels, breadcrumb mode toggle
- **FormBuilder**: Builder pattern API, cross-field validation, debounced async validation
- **CommandPalette**: Pure nucleo fuzzy matching, SQLite recents, multi-step wizard for params
- **Accessibility**: Screen reader hints + sound cues + text announcements (all three)

#### tui-theme
- **Colors**: Theme author provides 24-bit, 256, and 16-color palettes
- **Inheritance**: Themes can extend other themes, layered user overrides
- **Styles**: State-level granularity (widget.component.state)
- **Detection**: Auto-detect terminal Unicode/color support
- **Hot reload**: File watcher for theme development
- **Presets**: Compiled as Rust structs for performance
- **Accessibility**: Pre-made HC themes + contrast filter for user themes

#### tui-keybinds
- **Sequences**: Leader key default, user can select vim chords or emacs style
- **Macros**: Built-in recording, TOML file persistence, shareable
- **Conflicts**: Error on conflict, require explicit unbind
- **Conditions**: Simple context enum + boolean expression syntax
- **Groups**: Named action groups with preset configurations (vim/arrows navigation)
- **Presets**: Full vim, emacs, default keymaps shipped
- **Display**: Symbolic (Unicode) with text fallback, configurable

#### tui-shell
- **App Launch**: Hybrid - apps declare preference (in-process plugin or subprocess)
- **IPC**: Unix domain sockets with JSON messages
- **Input Routing**: Focused app owns input, shell captures via prefix key
- **Buffers**: Sandboxed buffer per app, shell composites
- **Sessions**: Full session restore by default, per-app/user configurable
- **Workspaces**: Multi-workspace (apps can be visible in multiple)
- **Crash Handling**: Crash dialog with restart option
- **Tiling**: Binary split (i3/sway style)
- **Floating**: Focus-follows-mouse for z-order
- **Launcher**: Both CommandPalette integration AND dedicated launcher

#### tui-testing
- **Snapshots**: Structured buffer format (cells with styles), custom implementation
- **Diffs**: Structured cell-by-cell diff with position and style changes
- **Runtimes**: Multi-runtime (TokioTestHarness, AsyncStdTestHarness, SmolTestHarness)
- **Frames**: Checkpoint assertions - explicit assert_frame() during tests
- **Timing**: Configurable - default ignores delays, opt-in for real timing
- **Fixtures**: Both deterministic AND random generators
- **Generators**: Fixed defaults with configurable builders
