# GPUI-Sample: Component-Based Architecture Migration Plan

## Current State vs Target State

### Current Architecture (Monolithic)

The gpui-sample application uses a **monolithic, lifetime-based pattern** where all UI
components borrow from a single `IDEApplication` struct:

```
IDEApplication (single Entity, all state)
├── MenuBar<'a>      ── borrows &IDEApplication
├── Sidebar<'a>      ── borrows &IDEApplication
├── MainContent<'a>  ── borrows &IDEApplication
├── BottomPanel<'a>  ── borrows &IDEApplication
└── StatusBar<'a>    ── borrows &IDEApplication
```

**Problems with this approach:**
- All state lives in one struct (`IDEApplication`) — no encapsulation
- Components cannot own state or emit events independently
- No way to subscribe to changes in a specific component
- Lifetime parameters (`'a`) prevent components from being stored as entities
- Impossible to test components in isolation
- Drag state, tab selection, panel widths — all mixed in one place
- Adding features means growing `IDEApplication` indefinitely

### Target Architecture (Component-Based, Zed-Style)

Each UI region becomes an independent `Entity<T>` implementing the `Render` trait,
owning its own state, and communicating via events and subscriptions:

```
Workspace (Entity<Workspace>, implements Render)
├── MenuBar        (Entity<MenuBar>,       implements Render)
├── Sidebar        (Entity<Sidebar>,       implements Render + EventEmitter)
│   ├── FileTree   (Entity<FileTree>,      implements Render + Panel)
│   ├── DataPanel  (Entity<DataPanel>,     implements Render + Panel)
│   ├── InputPanel (Entity<InputPanel>,    implements Render + Panel)
│   └── Settings   (Entity<SettingsPanel>, implements Render + Panel)
├── EditorArea     (Entity<EditorArea>,    implements Render + EventEmitter)
│   └── TabBar     (Entity<TabBar>,        implements Render + EventEmitter)
├── BottomDock     (Entity<BottomDock>,    implements Render + EventEmitter)
│   ├── Terminal   (Entity<TerminalPanel>, implements Render + Panel)
│   ├── Problems   (Entity<ProblemsPanel>, implements Render + Panel)
│   └── Output     (Entity<OutputPanel>,   implements Render + Panel)
└── StatusBar      (Entity<StatusBar>,     implements Render)
```

**Key differences:**
| Aspect | Current | Target |
|--------|---------|--------|
| State ownership | Single struct | Per-component Entity |
| Component type | `struct Foo<'a>` with borrowed ref | `struct Foo` with own state, `impl Render` |
| Communication | Direct field access on parent | Events (`EventEmitter`), Actions, Subscriptions |
| Testability | Cannot test in isolation | Each component testable independently |
| Extensibility | Modify IDEApplication | Add new Entity + register |

---

## GitHub Pull Request Workflow

Each phase is implemented on its own branch, reviewed via PR, and merged to `main`
before the next phase begins. **No phase may start until the previous phase's PR is
approved and merged.**

### Branch naming convention

```
fix/phase-<N>-<short-description>
```

Examples:
- `fix/phase-1-theme-global`
- `fix/phase-2-statusbar-entity`
- `fix/phase-9-workspace-entity`

### Workflow for each phase

```
1. git checkout main && git pull
2. git checkout -b fix/phase-<N>-<description>
3. Implement the phase (code + tests)
4. cargo test --lib                          # All tests must pass
5. cargo clippy -- -D warnings               # No warnings
6. cargo fmt -- --check                      # Formatting clean
7. git add <changed files>
8. git commit -m "<descriptive message>"
9. git push -u origin fix/phase-<N>-<description>
10. gh pr create --title "Phase <N>: <Title>" --body "..."
11. WAIT for PR approval and CI to pass
12. Merge PR (squash or merge commit)
13. Proceed to next phase
```

### PR template

Each PR body should include:

```markdown
## Phase <N>: <Title>

### Summary
- <what was done>

### Tests
- <N> new tests added
- All existing tests pass (`cargo test --lib`)

### Checklist
- [ ] CI passes (check, test, fmt, clippy)
- [ ] `cargo run` still produces a working window
- [ ] ARCHITECTURE_MIGRATION_PLAN.md updated with completion status
- [ ] No regressions in existing functionality
```

### Phase-to-branch mapping

| Phase | Branch | PR Title |
|-------|--------|----------|
| 0 | `fix/phase-0-test-infrastructure` | Phase 0: Add test infrastructure ✅ |
| 1 | `fix/phase-1-theme-global` | Phase 1: Extract theme into a global |
| 2 | `fix/phase-2-statusbar-entity` | Phase 2: Convert StatusBar to an entity |
| 3 | `fix/phase-3-menubar-entity` | Phase 3: Convert MenuBar to an entity |
| 4 | `fix/phase-4-panel-trait` | Phase 4: Define the Panel trait |
| 5 | `fix/phase-5-sidebar-panels` | Phase 5: Convert sidebar panels to entities |
| 6 | `fix/phase-6-sidebar-dock` | Phase 6: Create Sidebar dock entity |
| 7 | `fix/phase-7-bottom-dock` | Phase 7: Create BottomDock entity |
| 8 | `fix/phase-8-editor-area` | Phase 8: Create EditorArea entity |
| 9 | `fix/phase-9-workspace-entity` | Phase 9: Create Workspace entity |
| 10 | `fix/phase-10-action-system` | Phase 10: Add action system |
| 11 | `fix/phase-11-persistence-refactor` | Phase 11: Refactor state persistence |

### Gate rules

- **CI must pass** — All 4 jobs (check, test, fmt, clippy) green before merge.
- **PR approval required** — At least one approval before merge.
- **No skipping phases** — Each phase builds on the previous. Merging out of order
  will break the incremental migration.
- **Plan updated** — Each PR must update `ARCHITECTURE_MIGRATION_PLAN.md` to mark
  the phase as completed with actual test counts and any findings.

---

## Phase 0: Add UI Test Infrastructure ✅ COMPLETED

> **Branch:** `main` (committed directly) + `fix/add-ci-workflow` (PR #1)

**Goal:** Establish a test harness so every subsequent migration step can be verified.

**Status:** Completed. 22 unit tests passing. CI workflow added via PR #1.

### Step 0.1: Add test dependencies to Cargo.toml ✅

Added `tempfile = "3"` as dev-dependency.

> **Finding:** GPUI 0.2.2's `test-support` feature unconditionally enables `wayland` +
> `x11` (Linux-only crates), so `#[gpui::test]` / `TestAppContext` cannot be used on
> Windows. Unit tests work fine without it. Render-level tests are deferred until gpui
> makes `test-support` platform-aware or we switch to a path dependency.

### Step 0.2: Create test utility module ✅

Added `IDEApplication::new_for_test()` constructor in `app.rs` (behind `#[cfg(test)]`)
that uses `AppState::default()` instead of loading from disk, ensuring deterministic tests.

> **Deferred:** A standalone `test_helpers.rs` module is not needed yet since
> `TestAppContext` is unavailable on Windows. Will be created when render-level
> tests become possible.

### Step 0.3: Write smoke tests for the current monolithic app ✅

**File: `src/app.rs`** — 15 tests implemented:

| Test | What it verifies |
|------|-----------------|
| `test_app_creates_with_defaults` | IDEApplication initializes with default state |
| `test_theme_switching_updates_colors` | `set_theme()` updates colors for all 4 themes |
| `test_theme_colors_are_distinct` | Each theme has a unique background color |
| `test_theme_colors_arc_sharing` | Same Arc returned without theme change |
| `test_theme_switch_creates_new_arc` | New Arc created after theme change |
| `test_left_panel_drag_basic` | Start → move → stop drag cycle |
| `test_left_panel_min_constraint` | Width clamped at 150px minimum |
| `test_left_panel_max_constraint` | Width clamped at 800px maximum |
| `test_left_panel_no_update_when_not_dragging` | Guard against accidental updates |
| `test_bottom_panel_drag_basic` | Bottom panel drag cycle |
| `test_bottom_panel_min_constraint` | Height clamped at 80px minimum |
| `test_bottom_panel_max_constraint` | Height clamped at 500px maximum |
| `test_bottom_panel_no_update_when_not_dragging` | Guard against accidental updates |
| `test_update_app_state_syncs` | IDEApplication fields sync to AppState |
| `test_window_bounds_getter` | Window bounds returned correctly |

**File: `src/state.rs`** — 7 tests implemented:

| Test | What it verifies |
|------|-----------------|
| `test_state_defaults` | AppState::default() returns expected values |
| `test_state_serialization_roundtrip` | Serialize → Deserialize produces identical state |
| `test_state_serialization_with_modifications` | Roundtrip after mutations |
| `test_state_save_and_load_file` | Save to temp file, load back, verify equality |
| `test_update_window_bounds` | Window bounds mutation works |
| `test_update_panel_state` | Panel state mutation works |
| `test_all_themes_cycle` | All 4 themes can be set and retrieved |

Added `PartialEq` derives to `WindowBounds`, `PanelState`, `TabState`, `AppState`
and `Hash` to `Theme` to support test assertions.

### Step 0.4: Write render tests for each UI component — DEFERRED

Render-level tests for individual UI components (MenuBar, Sidebar, MainContent,
BottomPanel, StatusBar) require `TestAppContext` / `VisualTestContext` which are
blocked by the `test-support` platform issue (see Step 0.1).

These tests will be added when:
- gpui releases a Windows-compatible `test-support` feature, OR
- we switch to a path dependency on the Zed repo's gpui crate

### Step 0.5: Verify all tests pass ✅

```bash
cargo test --lib    # 22 tests pass
cargo build         # Normal build succeeds
```

**Additional:** GitHub Actions CI workflow added (`.github/workflows/ci.yml`)
running check, test, format, and clippy on `windows-latest`. PR #1.

---

## Phase 1: Extract Theme into a Global

> **Branch:** `fix/phase-1-theme-global` | **Depends on:** Phase 0 ✅

**Goal:** Decouple theme from `IDEApplication` so any component can access it.

### Step 1.1: Create `src/theme.rs`

```rust
use gpui::Global;

#[derive(Clone)]
pub struct ThemeState {
    pub current: Theme,
    pub colors: Arc<ThemeColors>,
}

impl Global for ThemeState {}
```

### Step 1.2: Register theme as global in app initialization

```rust
// In main.rs or app initialization
cx.set_global(ThemeState {
    current: Theme::default(),
    colors: Arc::new(ThemeColors::dark()),
});
```

### Step 1.3: Update components to read theme from global

Replace `app.cached_theme_colors.clone()` with `cx.global::<ThemeState>().colors.clone()`.

### Step 1.4: Add tests

- `test_theme_global_accessible` — Theme is accessible from global context
- `test_theme_global_updates` — Changing theme global updates colors

---

## Phase 2: Convert StatusBar to an Entity

> **Branch:** `fix/phase-2-statusbar-entity` | **Depends on:** Phase 1

**Goal:** Convert the simplest component first to establish the pattern.

StatusBar is the best candidate because it has no interactive state — it only reads
information and renders.

### Step 2.1: Rewrite StatusBar as an Entity

```rust
pub struct StatusBar {
    current_file: String,
    cursor_line: usize,
    cursor_col: usize,
    encoding: String,
    language: String,
}

impl Render for StatusBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<ThemeState>();
        // ... same render logic but reading from self instead of app
    }
}
```

### Step 2.2: Create StatusBar entity in Workspace

```rust
let status_bar: Entity<StatusBar> = cx.new(|_| StatusBar::default());
```

### Step 2.3: Update render to use entity

```rust
// In workspace render:
status_bar.clone().into_any_element()
```

### Step 2.4: Add isolated tests

```rust
#[gpui::test]
fn test_status_bar_renders(cx: &mut TestAppContext) {
    let status_bar = cx.new(|_| StatusBar {
        current_file: "test.rs".into(),
        cursor_line: 10,
        cursor_col: 5,
        ..Default::default()
    });
    // Verify render doesn't panic
    // Verify state is readable
}
```

### Step 2.5: Verify all existing tests still pass

---

## Phase 3: Convert MenuBar to an Entity

> **Branch:** `fix/phase-3-menubar-entity` | **Depends on:** Phase 2

**Goal:** Extract menu bar with its window control actions.

### Step 3.1: Define MenuBar actions

```rust
actions!(menu_bar, [Minimize, Maximize, CloseWindow, OpenSettings]);
```

### Step 3.2: Rewrite MenuBar as Entity with EventEmitter

```rust
pub enum MenuBarEvent {
    OpenSettings,
}

pub struct MenuBar;

impl EventEmitter<MenuBarEvent> for MenuBar {}

impl Render for MenuBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Render menu items and window controls
        // On settings click: cx.emit(MenuBarEvent::OpenSettings)
    }
}
```

### Step 3.3: Subscribe in Workspace

```rust
cx.subscribe(&menu_bar, |workspace, _, event, cx| {
    match event {
        MenuBarEvent::OpenSettings => {
            workspace.sidebar.update(cx, |sb, cx| sb.select_tab(3, cx));
        }
    }
});
```

### Step 3.4: Add tests

- `test_menu_bar_emits_settings_event` — Clicking settings emits OpenSettings
- `test_menu_bar_renders_all_items` — All 7 menu items present

---

## Phase 4: Define the Panel Trait

> **Branch:** `fix/phase-4-panel-trait` | **Depends on:** Phase 3

**Goal:** Create a common trait for sidebar and bottom dock panels, following Zed's pattern.

### Step 4.1: Create `src/panel.rs`

```rust
pub enum DockPosition {
    Left,
    Bottom,
    Right,
}

pub enum PanelEvent {
    Activated,
    Closed,
    ZoomIn,
    ZoomOut,
}

pub trait Panel: Render + EventEmitter<PanelEvent> {
    fn persistent_name(&self) -> &'static str;
    fn position(&self) -> DockPosition;
    fn title(&self) -> String;
    fn icon(&self) -> &'static str; // SVG icon path
    fn is_visible(&self) -> bool;
    fn set_visible(&mut self, visible: bool);
}
```

### Step 4.2: Add tests for panel trait compliance

Create a test helper that verifies any Panel implementation satisfies the contract.

---

## Phase 5: Convert Sidebar Panels to Entities

> **Branch:** `fix/phase-5-sidebar-panels` | **Depends on:** Phase 4

**Goal:** Each sidebar panel becomes an independent Entity implementing Panel.

### Step 5.1: Convert FileTree

```rust
pub struct FileTree {
    selected_tab: usize, // Explorer vs Connections
    visible: bool,
}

impl EventEmitter<PanelEvent> for FileTree {}
impl Panel for FileTree { ... }
impl Render for FileTree { ... }
```

### Step 5.2: Convert DataPanels, InputPanel, SettingsPanel

Same pattern for each. SettingsPanel emits a `ThemeChanged` event instead of
directly mutating `IDEApplication`.

### Step 5.3: Add per-panel tests

| Panel | Tests |
|-------|-------|
| FileTree | Renders explorer tab; renders connections tab; switches tabs |
| DataPanels | Renders 3 sections with items |
| InputPanel | Renders form fields |
| SettingsPanel | Renders 4 theme options; emits theme change event |

---

## Phase 6: Create Sidebar (Left Dock) Entity

> **Branch:** `fix/phase-6-sidebar-dock` | **Depends on:** Phase 5

**Goal:** Sidebar becomes an Entity that holds panel entities and manages tab selection.

### Step 6.1: Create Sidebar entity

```rust
pub struct Sidebar {
    panels: Vec<AnyView>,  // Type-erased panel views
    active_index: usize,
    width: f32,
}

pub enum SidebarEvent {
    WidthChanged(f32),
    PanelActivated(usize),
}

impl EventEmitter<SidebarEvent> for Sidebar {}
impl Render for Sidebar { ... }
```

### Step 6.2: Move drag logic into Sidebar

The left divider drag state (`is_dragging_left_divider`, `drag_start_x`,
`left_panel_width`) moves from IDEApplication into Sidebar.

### Step 6.3: Add tests

- `test_sidebar_tab_switching` — Selecting tabs activates correct panel
- `test_sidebar_resize` — Drag constraints enforced (150..800)
- `test_sidebar_width_event` — Width change emits SidebarEvent::WidthChanged

---

## Phase 7: Create BottomDock Entity

> **Branch:** `fix/phase-7-bottom-dock` | **Depends on:** Phase 6

**Goal:** Same pattern as Sidebar but for the bottom panel area.

### Step 7.1: Create BottomDock entity

```rust
pub struct BottomDock {
    panels: Vec<AnyView>,
    active_index: usize,
    height: f32,
}

pub enum BottomDockEvent {
    HeightChanged(f32),
    PanelActivated(usize),
}
```

### Step 7.2: Convert Terminal, Problems, Output to panel entities

### Step 7.3: Move bottom drag logic into BottomDock

### Step 7.4: Add tests

- `test_bottom_dock_tab_switching`
- `test_bottom_dock_resize`
- `test_bottom_dock_height_constraints` (80..500)

---

## Phase 8: Create EditorArea Entity

> **Branch:** `fix/phase-8-editor-area` | **Depends on:** Phase 7

**Goal:** Extract the main content area into its own entity with tab management.

### Step 8.1: Create EditorArea entity

```rust
pub struct EditorArea {
    tabs: Vec<TabState>,
    active_tab: usize,
}

pub enum EditorAreaEvent {
    TabActivated(usize),
    TabClosed(usize),
    TabOpened(TabState),
}

impl EventEmitter<EditorAreaEvent> for EditorArea {}
impl Render for EditorArea { ... }
```

### Step 8.2: Move tab state out of IDEApplication

### Step 8.3: Add tests

- `test_editor_tab_activation`
- `test_editor_tab_close`
- `test_editor_tab_open`
- `test_editor_renders_active_content`

---

## Phase 9: Create Workspace Entity (Replace IDEApplication)

> **Branch:** `fix/phase-9-workspace-entity` | **Depends on:** Phase 8

**Goal:** Replace the monolithic `IDEApplication` with a `Workspace` that composes entities.

### Step 9.1: Create Workspace

```rust
pub struct Workspace {
    menu_bar: Entity<MenuBar>,
    sidebar: Entity<Sidebar>,
    editor_area: Entity<EditorArea>,
    bottom_dock: Entity<BottomDock>,
    status_bar: Entity<StatusBar>,
    app_state: AppState,
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.menu_bar.clone())
            .child(
                div().flex().flex_1()
                    .child(self.sidebar.clone())
                    .child(self.editor_area.clone())
            )
            .child(self.bottom_dock.clone())
            .child(self.status_bar.clone())
    }
}
```

### Step 9.2: Wire subscriptions

```rust
// In Workspace::new():
cx.subscribe(&menu_bar, Self::handle_menu_bar_event);
cx.subscribe(&sidebar, Self::handle_sidebar_event);
cx.subscribe(&editor_area, Self::handle_editor_event);
cx.subscribe(&bottom_dock, Self::handle_bottom_dock_event);
```

### Step 9.3: Delete IDEApplication

Remove `app.rs` and all lifetime-based component code.

### Step 9.4: Update main.rs

```rust
window.new_view(|cx| Workspace::new(cx))
```

### Step 9.5: Comprehensive tests

- `test_workspace_initializes_all_components`
- `test_workspace_persists_state_on_change`
- `test_workspace_restores_state`
- `test_settings_change_propagates` — Settings panel → theme global → all components re-render
- `test_menu_settings_activates_sidebar` — MenuBar settings → Sidebar tab 3

---

## Phase 10: Add Action System

> **Branch:** `fix/phase-10-action-system` | **Depends on:** Phase 9

**Goal:** Define keyboard-driven actions following Zed's pattern.

### Step 10.1: Define core actions

```rust
actions!(workspace, [Save, ToggleSidebar, ToggleBottomDock, FocusEditor]);
actions!(editor, [CloseTab, NextTab, PreviousTab]);
actions!(sidebar, [ToggleFileTree, ToggleSettings]);
```

### Step 10.2: Register action handlers on Workspace

```rust
impl Workspace {
    fn register_actions(cx: &mut Context<Self>) {
        cx.on_action(|this, _: &Save, cx| this.save(cx));
        cx.on_action(|this, _: &ToggleSidebar, cx| this.toggle_sidebar(cx));
        // ...
    }
}
```

### Step 10.3: Add tests

- `test_save_action_triggers_state_persist`
- `test_toggle_sidebar_action`
- `test_keyboard_tab_navigation`

---

## Phase 11: State Persistence Refactor

> **Branch:** `fix/phase-11-persistence-refactor` | **Depends on:** Phase 10

**Goal:** Each component serializes its own state; Workspace coordinates persistence.

### Step 11.1: Add serialization trait

```rust
pub trait PersistentComponent {
    fn serialize_state(&self) -> serde_json::Value;
    fn restore_state(&mut self, state: serde_json::Value);
}
```

### Step 11.2: Implement for each component

### Step 11.3: Workspace orchestrates save/load

```rust
impl Workspace {
    fn save_state(&self, cx: &mut Context<Self>) {
        let state = json!({
            "sidebar": self.sidebar.read(cx).serialize_state(),
            "editor": self.editor_area.read(cx).serialize_state(),
            "bottom_dock": self.bottom_dock.read(cx).serialize_state(),
            "theme": cx.global::<ThemeState>().current,
        });
        // Write to disk
    }
}
```

### Step 11.4: Add tests

- `test_full_state_roundtrip` — Save all → reload → verify identical
- `test_component_state_isolation` — Each component's state independent

---

## Migration Checklist

| Phase | Description | Tests Required | Risk |
|-------|-------------|----------------|------|
| **0** | Test infrastructure | 22 tests ✅ | Low — additive only |
| **1** | Theme global | ~3 tests | Low — isolated change |
| **2** | StatusBar entity | ~3 tests | Low — simplest component |
| **3** | MenuBar entity | ~3 tests | Low — minimal state |
| **4** | Panel trait | ~2 tests | Low — trait definition only |
| **5** | Sidebar panels | ~8 tests | Medium — 4 components |
| **6** | Sidebar dock | ~4 tests | Medium — drag logic moves |
| **7** | BottomDock | ~4 tests | Medium — drag logic moves |
| **8** | EditorArea | ~4 tests | Medium — tab state moves |
| **9** | Workspace | ~5 tests | **High** — replaces IDEApplication |
| **10** | Actions | ~3 tests | Low — additive |
| **11** | Persistence refactor | ~3 tests | Medium — serialization changes |

**Total: ~57 tests across 12 phases**

---

## File Structure After Migration

```
src/
├── main.rs                    # Entry point
├── lib.rs                     # Module declarations
├── workspace.rs               # Workspace entity (replaces app.rs)
├── theme.rs                   # ThemeState global + ThemeColors
├── panel.rs                   # Panel trait + DockPosition
├── state.rs                   # AppState persistence (simplified)
├── assets.rs                  # Asset loading (unchanged)
├── actions.rs                 # All action definitions
├── components/
│   ├── mod.rs
│   ├── menu_bar.rs            # Entity<MenuBar>
│   ├── sidebar.rs             # Entity<Sidebar> (left dock)
│   ├── editor_area.rs         # Entity<EditorArea>
│   ├── bottom_dock.rs         # Entity<BottomDock>
│   ├── status_bar.rs          # Entity<StatusBar>
│   └── tab_bar.rs             # Shared tab bar component
├── panels/
│   ├── mod.rs
│   ├── file_tree.rs           # Entity<FileTree> impl Panel
│   ├── data_panel.rs          # Entity<DataPanel> impl Panel
│   ├── input_panel.rs         # Entity<InputPanel> impl Panel
│   ├── settings_panel.rs      # Entity<SettingsPanel> impl Panel
│   ├── terminal_panel.rs      # Entity<TerminalPanel> impl Panel
│   ├── problems_panel.rs      # Entity<ProblemsPanel> impl Panel
│   └── output_panel.rs        # Entity<OutputPanel> impl Panel
└── test_helpers.rs            # Shared test utilities (cfg(test))
```

---

## Implementation Notes

1. **Phase 0 is complete** — 22 unit tests cover state, themes, and drag logic.
   GPUI 0.2.2's `test-support` feature is Linux-only (forces `wayland` + `x11`),
   so render-level tests using `TestAppContext` are not yet available on Windows.
   CI workflow runs on `windows-latest` via GitHub Actions.

2. **One phase at a time** — Each phase should be a separate commit (or PR). Never
   leave the app in a broken state between phases.

3. **Keep the app running** — After each phase, `cargo run` should still produce
   a working IDE window. Tests verify this programmatically.

4. **Entity lifetimes** — The key mental shift: components go from `struct Foo<'a>`
   (borrowing parent) to `struct Foo` (owning state). Communication switches from
   direct field access to events and subscriptions.

5. **GPUI version** — The sample uses gpui 0.2.2 from crates.io. Zed uses gpui from
   its workspace. Known gap: `test-support` feature in 0.2.2 unconditionally enables
   `wayland`/`x11`, making `TestAppContext` unusable on Windows. Also, linking the
   full test binary can OOM on Windows; use `cargo test --lib` instead of `cargo test`.
