# PowerShell script to generate app_icon.ico from app_icon.svg
# This script requires ImageMagick to be installed
# Install with: winget install ImageMagick.ImageMagick

$svgPath = "assets\icons\app_icon.svg"
$icoPath = "assets\icons\app_icon.ico"

if (Test-Path $svgPath) {
    Write-Host "Converting SVG to ICO..."
    
    # Check if ImageMagick is available
    $magick = Get-Command magick -ErrorAction SilentlyContinue
    if ($magick) {
        # Convert SVG to ICO with multiple sizes
        magick convert -background transparent "$svgPath" -define icon:auto-resize=256,128,64,48,32,16 "$icoPath"
        Write-Host "Icon created successfully at: $icoPath"
    } else {
        Write-Host "ImageMagick not found. Please install it with: winget install ImageMagick.ImageMagick"
        Write-Host "Or use an online converter to convert $svgPath to $icoPath"
    }
} else {
    Write-Host "SVG file not found at: $svgPath"
}

