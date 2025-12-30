#!/bin/bash
# Bash script to generate app_icon.ico from app_icon.svg
# This script requires ImageMagick to be installed

SVG_PATH="assets/icons/app_icon.svg"
ICO_PATH="assets/icons/app_icon.ico"

if [ -f "$SVG_PATH" ]; then
    echo "Converting SVG to ICO..."
    
    # Check if ImageMagick is available
    if command -v magick &> /dev/null; then
        # Convert SVG to ICO with multiple sizes
        magick convert -background transparent "$SVG_PATH" -define icon:auto-resize=256,128,64,48,32,16 "$ICO_PATH"
        echo "Icon created successfully at: $ICO_PATH"
    else
        echo "ImageMagick not found. Please install it first."
        echo "Or use an online converter to convert $SVG_PATH to $ICO_PATH"
    fi
else
    echo "SVG file not found at: $SVG_PATH"
fi



