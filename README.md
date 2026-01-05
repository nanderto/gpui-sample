# GPUI IDE Sample

A modern, VS Code-inspired IDE application built with [GPUI v0.2.2](https://www.gpui.rs/) in Rust. This project demonstrates building a complex desktop application with resizable panels, persistent state management, multiple themes, and a responsive UI.

![GPUI IDE Sample](assets/images/screenshot.png)

## ✨ Features

### 🎨 Multiple Themes
- **Dark Theme** - Classic VS Code Dark
- **Light Theme** - Clean and bright interface
- **Abys Theme** - Deep ocean-inspired dark blue/purple tones
- **Gruvbox Theme** - Retro warm color scheme

### 🖥️ IDE-Like Interface
- **Menu Bar** - File, Edit, View, Go, Run, Terminal, Help menus
- **Resizable Sidebar** - File tree, search, and settings panels with icon-based navigation
- **Main Content Area** - Tab-based file editing with horizontal tabs
- **Bottom Panel** - Terminal, Problems, and Output views
- **Status Bar** - Application status information
- **Custom Window Controls** - Minimize, maximize/restore, and close buttons

### 🔧 Advanced Features
- **Persistent State** - Window bounds, panel sizes, and theme preferences automatically saved
- **Interactive Dividers** - Drag to resize panels with visual feedback
- **Custom Titlebar** - Client-side window decorations for a seamless experience
- **SVG Icon Support** - Resolution-independent icons via asset loading system
- **Keyboard Shortcuts** - `Ctrl+S` for manual state save
- **Theme Switching** - Real-time theme changes with live UI updates

## 🏗️ Architecture

### Project Structure

```
gpui-sample/
├── src/
│   ├── main.rs              # Application entry point
│   ├── lib.rs               # Module exports and GPUI re-exports
│   ├── app.rs               # Main IDEApplication struct and rendering logic
│   ├── state.rs             # Persistent state management
│   ├── assets.rs            # Asset loading system (SVG, images)
│   ├── ui/                  # Core UI components
│   │   ├── menu_bar.rs      # Top menu bar with window controls
│   │   ├── sidebar.rs       # Left sidebar with vertical tabs
│   │   ├── main_content.rs  # Central editor area
│   │   ├── bottom_panel.rs  # Bottom terminal/output panel
│   │   └── status_bar.rs    # Bottom status bar
│   └── panels/              # Content panels for sidebar
│       ├── file_tree.rs     # File explorer
│       ├── data_panels.rs   # Data visualization panels
│       ├── input_panel.rs   # Input/search panel
│       └── settings_panel.rs # Settings and theme selector
├── assets/
│   ├── icons/               # SVG icons for UI
│   └── images/              # Application images
├── scripts/
│   ├── generate_icon.ps1    # Windows icon generation script
│   └── generate_icon.sh     # Unix icon generation script
├── build.rs                 # Build script for Windows resources
└── Cargo.toml               # Project dependencies
```

### Key Design Patterns

#### Component Pattern
All UI components follow a lifetime-based pattern with references to the main application:

```rust
pub struct ComponentName<'a> {
    app: &'a IDEApplication,
}

impl<'a> ComponentName<'a> {
    pub fn new(app: &'a IDEApplication) -> Self { 
        Self { app } 
    }
    
    pub fn render(&self) -> impl IntoElement {
        // GPUI element tree
    }
}
```

#### State Management
- **Persistent Storage**: JSON files in user config directory via `directories` crate
- **Window Bounds**: Automatically saved/restored including maximized state
- **Panel Dimensions**: Constrained resizing (150-800px width, 80-500px height)
- **Tab Selection**: All panel states persist across sessions
- **Theme Preferences**: Theme selection saved and restored on launch

#### Theme System
Themes are implemented as cached `Arc<ThemeColors>` for efficient sharing without cloning:

```rust
pub fn get_theme_colors(&self) -> Arc<ThemeColors> {
    Arc::clone(&self.cached_theme_colors)
}
```

## 🚀 Getting Started

### Prerequisites

- **Rust** 1.75+ (uses 2024 edition)
- **Windows** (primary target, uses Win32 APIs)
- **PowerShell** (for icon generation on Windows)

### Installation

1. **Clone the repository**
   ```bash
   git clone https://github.com/yourusername/gpui-sample.git
   cd gpui-sample
   ```

2. **Build and run (debug mode)**
   ```bash
   cargo run
   ```

3. **Build release version**
   ```bash
   cargo run --release
   ```

   The release build uses `windows_subsystem = "windows"` to hide the console window.

### First Run

On first launch, the application will:
- Create a config directory at `%APPDATA%\gpui-sample\`
- Generate `app_state.json` with default settings
- Open with the Gruvbox theme (default)
- Display a window at 1200x800 pixels

## 🎯 Usage

### Resizing Panels

- **Left Panel**: Drag the vertical divider to resize (min: 150px, max: 800px)
- **Bottom Panel**: Drag the horizontal divider to resize (min: 80px, max: 500px)
- Visual feedback: Dividers turn blue during drag operations

### Switching Themes

1. Click the settings icon (⚙️) in the menu bar, or
2. Click the settings tab in the left sidebar
3. Select your preferred theme from the radio buttons
4. Theme changes apply immediately

### Keyboard Shortcuts

- `Ctrl+S` - Manually save application state

### Panel Navigation

- **Left Sidebar**: Click icons to switch between File Tree, Home, Search, and Settings
- **Main Content**: Click tabs to switch between open files
- **Bottom Panel**: Click tabs to switch between Terminal, Problems, and Output

## 🔧 Development

### Adding New Themes

1. Add theme variant to `state.rs`:
   ```rust
   pub enum Theme {
       Dark,
       Light,
       Abys,
       Gruvbox,
       YourNewTheme,
   }
   ```

2. Implement theme colors in `app.rs`:
   ```rust
   impl ThemeColors {
       pub fn your_new_theme() -> Self {
           Self {
               background: rgb(0x......),
               // ... other colors
           }
       }
   }
   ```

3. Update theme matching logic in `get_theme_colors_for_theme()`

4. Add radio button in `panels/settings_panel.rs`

### Adding New UI Components

1. Create component file in `ui/` or `panels/`
2. Implement the component pattern with `&'a IDEApplication` reference
3. Export in `mod.rs`
4. Integrate via `IDEApplication::render()` method

### Adding Assets

1. Place SVG icons in `assets/icons/`
2. Place images in `assets/images/`
3. Use in components:
   ```rust
   svg().path("icons/my_icon.svg").size_4()
   img("images/photo.jpg").size(px(200.0))
   ```

### State Persistence

State is saved:
- After drag operations (panel resizing)
- On manual save (`Ctrl+S`)
- Before window close (automatic)

To add new persistent fields:
1. Add fields to state structs in `state.rs`
2. Update `Default` implementations
3. Add update methods
4. Call appropriate save methods

## 📦 Dependencies

```toml
gpui = "0.2.2"           # UI framework
serde = "1.0"            # Serialization
serde_json = "1.0"       # JSON serialization
directories = "5.0"      # Platform-specific directories
tokio = "1"              # Async runtime (for future features)
windows = "0.62"         # Windows API bindings
```

Build dependencies:
```toml
winres = "0.1"           # Windows resource compiler
```

## 🪟 Windows-Specific Features

- **Custom Titlebar**: Client-side window decorations with custom controls
- **Window Subsystem**: Release builds hide the console window
- **Icon Embedding**: Application icon embedded via `build.rs`
- **State Storage**: Uses Windows `%APPDATA%` directory

### Icon Generation

Generate the application icon from SVG:

```powershell
.\scripts\generate_icon.ps1
```

Or manually convert `assets/icons/app_icon.svg` to `assets/icons/app_icon.ico`

## 🎨 Color Reference

### Dark Theme
- Background: `#1e1e1e`
- Panel: `#2d2d30`
- Accent: `#007acc`

### Light Theme
- Background: `#ffffff`
- Panel: `#f3f3f3`
- Accent: `#007acc`

### Abys Theme
- Background: `#0a0e27`
- Panel: `#141b2d`
- Accent: `#5b8def`

### Gruvbox Theme
- Background: `#1d2021`
- Panel: `#32302f`
- Accent: `#83a598`

## 🧪 Testing

Run tests:
```bash
cargo test
```

Check for warnings/errors:
```bash
cargo clippy
```

Format code:
```bash
cargo fmt
```

## 📝 License

This project is open source and available under the [MIT License](LICENSE).

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## 🙏 Acknowledgments

- Built with [GPUI](https://www.gpui.rs/) by Zed Industries
- Inspired by Visual Studio Code's interface design
- Gruvbox theme adapted from the original [Gruvbox](https://github.com/morhetz/gruvbox) color scheme

## 📚 Resources

- [GPUI Documentation](https://www.gpui.rs/)
- [GPUI GitHub Repository](https://github.com/zed-industries/zed)
- [Rust Programming Language](https://www.rust-lang.org/)

## 🐛 Known Issues

- Asset loading requires assets to be in the correct directory structure
- State saving is asynchronous - may not complete if application crashes
- Panel resize constraints are hardcoded (future: make configurable)

## 🗺️ Roadmap

- [ ] File tree with real filesystem navigation
- [ ] Text editor with syntax highlighting
- [ ] Terminal integration with real shell
- [ ] Search functionality
- [ ] Multi-window support
- [ ] Plugin system
- [ ] Cross-platform support (Linux, macOS)

---

**Built with ❤️ using GPUI and Rust**