# Application Icon

This directory contains the application icon for GPUI Sample.

## Files

- `app_icon.svg` - Source SVG icon file
- `app_icon.ico` - Windows ICO file (needs to be generated)

## Generating the ICO File

To create the Windows `.ico` file from the SVG:

### Option 1: Using ImageMagick (Recommended)

**Windows (PowerShell):**
```powershell
.\scripts\generate_icon.ps1
```

**Linux/macOS:**
```bash
chmod +x scripts/generate_icon.sh
./scripts/generate_icon.sh
```

**Manual ImageMagick command:**
```bash
magick convert -background transparent assets/icons/app_icon.svg -define icon:auto-resize=256,128,64,48,32,16 assets/icons/app_icon.ico
```

### Option 2: Online Converter

1. Open `app_icon.svg` in a browser or image viewer
2. Use an online SVG to ICO converter (e.g., https://convertio.co/svg-ico/)
3. Download the converted `.ico` file
4. Save it as `app_icon.ico` in this directory

### Option 3: Using Inkscape

```bash
inkscape assets/icons/app_icon.svg --export-type=ico --export-filename=assets/icons/app_icon.ico
```

## Icon Design

The icon features:
- A stylized "GS" for GPUI Sample
- Code brackets (`[` and `]`) representing scripting/code
- Uses the Abys theme color (#5b8def) for consistency
- Dark background matching the application theme

## Build Integration

The icon is automatically embedded into the Windows executable via `build.rs` when the `.ico` file exists.



