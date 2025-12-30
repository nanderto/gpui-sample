use std::fs;
use std::path::Path;

fn main() {
    // Only build the icon resource on Windows
    #[cfg(windows)]
    {
        let svg_path = "assets/icons/app_icon.svg";
        let ico_path = "assets/icons/app_icon.ico";
        
        // Check if SVG exists - user can manually convert or use the script
        if Path::new(svg_path).exists() && !Path::new(ico_path).exists() {
            println!("cargo:warning=SVG icon found at {}, but ICO file not found at {}", svg_path, ico_path);
            println!("cargo:warning=To generate the ICO file, run: .\\scripts\\generate_icon.ps1");
            println!("cargo:warning=Or use an online SVG to ICO converter.");
            println!("cargo:warning=Build will continue without icon.");
        }
        
        // Set icon if it exists
        if Path::new(ico_path).exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon(ico_path);
            res.compile().unwrap();
            println!("cargo:warning=Application icon embedded successfully");
        } else if !Path::new(svg_path).exists() {
            println!("cargo:warning=SVG icon file not found at {}. Build will continue without icon.", svg_path);
        }
    }
}
