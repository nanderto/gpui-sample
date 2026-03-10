# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Test Commands

```bash
cargo build                    # Debug build
cargo build --release          # Release build (hides console on Windows)
cargo run                      # Debug build + run
cargo test --lib               # Run all 22 unit tests (use --lib to avoid linker OOM)
cargo test --lib app::tests    # Run only app tests (15 tests)
cargo test --lib state::tests  # Run only state tests (7 tests)
cargo test --lib test_name     # Run a single test by name
cargo clippy -- -D warnings    # Lint
cargo fmt -- --check           # Check formatting
```

**Important:** Always use `cargo test --lib` instead of `cargo test`. The full test binary
links the entire GPUI framework which can OOM the linker on Windows.

## Architecture

This is a GPUI v0.2.2 desktop application (Windows) with a VS Code-inspired layout.

**Current pattern (monolithic):** A single `IDEApplication` struct owns all state.
UI components are lifetime-based structs (`struct Foo<'a>`) that borrow `&IDEApplication`
and return element trees via `render()`. This is being migrated to a component-based
architecture — see `ARCHITECTURE_MIGRATION_PLAN.md`.

### Key files

- `src/app.rs` — `IDEApplication` struct, `ThemeColors`, drag logic, `Render` impl.
  Contains `new_for_test()` constructor (behind `#[cfg(test)]`) for deterministic tests.
- `src/state.rs` — `AppState`, `PanelState`, `TabState`, `Theme` enums. Serializes
  to `%APPDATA%\gpui-sample\app_state.json`. All structs derive `PartialEq` for tests.
- `src/ui/` — Layout components: `MenuBar`, `Sidebar`, `MainContent`, `BottomPanel`, `StatusBar`
- `src/panels/` — Sidebar content: `FileTree`, `DataPanels`, `InputPanel`, `SettingsPanel`
- `src/assets.rs` — Loads SVGs/images from `assets/` directory
- `src/main.rs` — Entry point, window creation with saved bounds

### Layout constants

- Menu bar: 30px, Status bar: 22px, Tab bars: 35px, Sidebar icon column: 72px
- Left panel width: 150–800px (draggable), Bottom panel height: 80–500px (draggable)

### Theme system

4 themes (Dark, Light, Abys, Gruvbox) defined as `ThemeColors` structs with 13 color
properties. Cached as `Arc<ThemeColors>` for sharing. Default is Gruvbox.
To add a theme: add variant to `Theme` enum, implement `ThemeColors::new_theme()`,
update `get_theme_colors_for_theme()` match, add radio button in `settings_panel.rs`.

### GPUI patterns used

- Elements: `div()`, `svg()`, `img()` with fluent builder (`.flex()`, `.bg()`, `.w()`, etc.)
- Events: `on_mouse_down`, `on_mouse_move`, `on_mouse_up`, `on_key_down` via `cx.listener()`
- Window controls: `WindowControlArea::Drag`, `::Min`, `::Max`, `::Close`
- Custom titlebar: `WindowDecorations::Client` with `titlebar: None`

### Migration workflow

The architecture is being migrated in phases (see `ARCHITECTURE_MIGRATION_PLAN.md`).
Each phase follows a strict PR workflow:

1. Branch from `main` as `fix/phase-<N>-<description>`
2. Implement, ensure `cargo test --lib` + `cargo clippy -- -D warnings` + `cargo fmt -- --check` pass
3. Commit, push, create PR with phase summary and test counts
4. **Wait for PR approval and CI before starting the next phase**
5. Update `ARCHITECTURE_MIGRATION_PLAN.md` with completion status in the PR

Phases are sequential — each depends on the previous being merged.

### Platform considerations

- Windows-only currently (`windows` crate v0.62 for Win32 APIs)
- `build.rs` embeds app icon via `winres`
- Release builds hide console via `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`
- GPUI 0.2.2's `test-support` feature is broken on Windows (forces Linux-only `wayland`/`x11`),
  so `#[gpui::test]` and `TestAppContext` are unavailable. Tests use plain `#[test]` only.
