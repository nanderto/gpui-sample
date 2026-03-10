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

## Phase 0: Add UI Test Infrastructure

**Goal:** Establish a test harness so every subsequent migration step can be verified.

### Step 0.1: Add test dependencies to Cargo.toml

Add dev-dependencies for testing. GPUI provides `TestAppContext` and `VisualTestContext`
via the `test-support` feature.

```toml
[dev-dependencies]
gpui = { version = "0.2.2", features = ["test-support"] }
```

> **Note:** Check if gpui 0.2.2 (the crates.io release) exposes `test-support`. If not,
> we may need to vendor gpui from the Zed repo or use a path dependency. This is the
> first thing to verify.

### Step 0.2: Create test utility module

Create `src/test_helpers.rs` (or `tests/common/mod.rs`) with helpers:

```rust
#[cfg(test)]
pub mod test_helpers {
    use gpui::TestAppContext;

    /// Initialize a minimal test app context with our asset source
    pub fn init_test(cx: &mut TestAppContext) {
        // Register any global state, actions, themes needed by tests
    }
}
```

### Step 0.3: Write smoke tests for the current monolithic app

Before refactoring anything, capture the current behavior:

**File: `src/app.rs` (add test module at bottom)**

| Test | What it verifies |
|------|-----------------|
| `test_app_creates_with_defaults` | IDEApplication initializes with default state (4 themes, 3 default tabs, panel widths) |
| `test_theme_switching` | Calling `set_theme()` updates `cached_theme_colors` correctly for all 4 themes |
| `test_left_panel_drag_constraints` | Panel width stays within 150..800 during drag |
| `test_bottom_panel_drag_constraints` | Panel height stays within 80..500 during drag |
| `test_tab_selection` | Changing `selected_left_tab` renders the correct panel |
| `test_app_renders_without_panic` | The full `render()` method executes without panicking |

**File: `src/state.rs` (add test module at bottom)**

| Test | What it verifies |
|------|-----------------|
| `test_state_default` | AppState::default() returns expected values |
| `test_state_serialization_roundtrip` | Serialize → Deserialize produces identical state |
| `test_state_save_and_load` | Save to temp file, load back, verify equality |

### Step 0.4: Write render tests for each UI component

Even though components currently borrow `&IDEApplication`, we can test their render
output by constructing a temporary `IDEApplication` in tests:

| Component | Test file | Tests |
|-----------|-----------|-------|
| MenuBar | `src/ui/menu_bar.rs` | Renders 7 menu items; renders window controls |
| Sidebar | `src/ui/sidebar.rs` | Renders 4 tab icons; shows correct panel for each tab index |
| MainContent | `src/ui/main_content.rs` | Renders tab bar with open tabs; active tab highlighted |
| BottomPanel | `src/ui/bottom_panel.rs` | Renders 3 tabs; shows correct content per tab |
| StatusBar | `src/ui/status_bar.rs` | Renders file info, cursor position, encoding |

### Step 0.5: Verify all tests pass

```bash
cargo test
```

Establish this as the baseline. All subsequent steps must keep tests green.

---

## Phase 1: Extract Theme into a Global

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
| **0** | Test infrastructure | ~15 tests | Low — additive only |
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

1. **Start with Phase 0** — Getting tests working before any refactoring is critical.
   If GPUI 0.2.2 on crates.io doesn't expose test utilities, we'll need to either
   use a path dependency to the Zed repo's gpui crate or write lightweight test
   helpers ourselves.

2. **One phase at a time** — Each phase should be a separate commit (or PR). Never
   leave the app in a broken state between phases.

3. **Keep the app running** — After each phase, `cargo run` should still produce
   a working IDE window. Tests verify this programmatically.

4. **Entity lifetimes** — The key mental shift: components go from `struct Foo<'a>`
   (borrowing parent) to `struct Foo` (owning state). Communication switches from
   direct field access to events and subscriptions.

5. **GPUI version** — The sample uses gpui 0.2.2 from crates.io. Zed uses gpui from
   its workspace. Some APIs may differ. Document any gaps encountered.
