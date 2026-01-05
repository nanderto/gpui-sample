# Copilot Instructions for GPUI IDE Application

## Project Overview
This is a custom IDE application built with **GPUI v0.2.2** (https://www.gpui.rs/) in Rust. The application mimics VS Code's layout with resizable panels, persistent state, and tab-based navigation.

## Architecture

### Core Structure
- **`src/main.rs`**: Entry point that initializes GPUI application and window with saved bounds
- **`src/lib.rs`**: Module exports and GPUI re-exports for convenience 
- **`src/app.rs`**: Main `IDEApplication` struct containing all application state and rendering logic
- **`src/state.rs`**: Persistent state management with JSON serialization to user config directory
- **`src/ui/`**: Core UI components (MenuBar, StatusBar, Sidebar, MainContent, BottomPanel)  
- **`src/panels/`**: Content panels for sidebar tabs (FileTree, DataPanels, InputPanel)

### Key Patterns

#### GPUI Component Pattern
All UI components follow this structure:
```rust
pub struct ComponentName<'a> {
    app: &'a IDEApplication,  // Reference to main app state
}

impl<'a> ComponentName<'a> {
    pub fn new(app: &'a IDEApplication) -> Self { Self { app } }
    pub fn render(&self) -> impl IntoElement { /* GPUI element tree */ }
}
```

#### State Management
- **Persistent State**: Uses `serde` + JSON files in user config directory via `directories` crate
- **Window Bounds**: Automatically saved/restored including maximized state
- **Panel Dimensions**: Left panel width and bottom panel height are persistent and constrained (150-800px, 80-500px)
- **Tab Selection**: All panel tab states persist across sessions

#### Interactive Dividers
Resizable panels use custom drag handlers:
- **Left Divider**: 4px wide, changes cursor to `col-resize`, constrains sidebar width
- **Bottom Divider**: 4px tall, changes cursor to `row-resize`, constrains bottom panel height
- **Drag State**: Tracked in app with `is_dragging_*` booleans and drag start coordinates
- **Visual Feedback**: Dividers highlight blue (`rgb(0x007acc)`) during drag operations

#### Color Scheme (VS Code Dark)
- **Background**: `rgb(0x1e1e1e)` (main), `rgb(0x2d2d30)` (panels), `rgb(0x252526)` (tabs)
- **Borders**: `rgb(0x3e3e42)`
- **Active Elements**: `rgb(0x007acc)` (blue accent)
- **Text**: `rgb(0xffffff)` (active), `rgb(0xcccccc)` (normal), `rgb(0x999999)` (inactive)

### Critical Development Workflows

#### Building and Running
```bash
cargo run               # Debug build with console
cargo run --release     # Release build (windows subsystem, no console)
```

#### Adding New UI Components
1. Create component in appropriate module (`ui/` or `panels/`)
2. Follow the lifetime-based component pattern with `&'a IDEApplication`
3. Export in `mod.rs` files
4. Integrate via `IDEApplication::render()` method

#### Adding Persistent State
1. Add fields to relevant state structs in `state.rs`
2. Update `Default` implementations
3. Add update methods following `update_*` pattern
4. Call `app.save_state(window)` after state changes

#### GPUI Event Handling
- **Mouse Events**: Use `on_mouse_down`, `on_mouse_move`, `on_mouse_up` with `cx.listener()`
- **Keyboard**: Use `on_key_down` - existing handler for `Ctrl+S` manual state save
- **Element Properties**: Chain methods like `.bg()`, `.hover()`, `.flex()`, `.w()`, etc.

## Windows-Specific Considerations
- Uses `windows` crate for platform integration (Win32 APIs)
- Window subsystem attribute hides console in release builds
- State files saved to Windows user config directory via `directories` crate

## Asset Management (SVG, Images, etc.)

### Recommended Structure
Create an `assets/` directory in your project root:
```
assets/
  icons/
    *.svg
  images/
    *.png, *.jpg, *.gif
  fonts/
    *.ttf, *.otf
```

### Asset Loading Implementation
GPUI uses the `AssetSource` trait for loading assets. Create an asset loader:
```rust
struct Assets {
    base: PathBuf,
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        fs::read(self.base.join(path))
            .map(|data| Some(std::borrow::Cow::Owned(data)))
            .map_err(|e| e.into())
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        fs::read_dir(self.base.join(path))
            .map(|entries| entries.filter_map(|entry| 
                entry.ok()?.file_name().into_string().ok().map(SharedString::from)
            ).collect())
            .map_err(|e| e.into())
    }
}
```

### Using Assets in Application
Configure assets in `main.rs`:
```rust
Application::new()
    .with_assets(Assets { base: PathBuf::from("assets") })
    .run(|cx: &mut App| { /* app setup */ });
```

### Displaying SVGs and Images
Use `svg()` and `img()` elements:
```rust
svg().path("icons/my_icon.svg").size_8().text_color(rgb(0x007acc))
img("images/photo.jpg").size(px(200.0))
```

## Testing and Debugging
- Use `println!` for development debugging (appears in debug builds)
- State operations log to console for troubleshooting
- Manual state save available via `Ctrl+S` for testing persistence

When modifying this codebase, maintain the existing patterns for component structure, state management, and GPUI integration. All new panels should integrate with the tab system and follow the established styling conventions.