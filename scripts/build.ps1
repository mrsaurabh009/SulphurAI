# Sulphur AI Build Script
# This script handles building the application for development and production

param(
    [string]$Mode = "dev",
    [switch]$Clean,
    [switch]$Help
)

if ($Help) {
    Write-Host "Sulphur AI Build Script"
    Write-Host ""
    Write-Host "Usage: .\build.ps1 [-Mode <dev|prod>] [-Clean] [-Help]"
    Write-Host ""
    Write-Host "Parameters:"
    Write-Host "  -Mode    Build mode (dev or prod). Default: dev"
    Write-Host "  -Clean   Clean build directories before building"
    Write-Host "  -Help    Show this help message"
    Write-Host ""
    Write-Host "Examples:"
    Write-Host "  .\build.ps1                    # Development build"
    Write-Host "  .\build.ps1 -Mode prod         # Production build"
    Write-Host "  .\build.ps1 -Mode dev -Clean   # Clean development build"
    exit 0
}

Write-Host "🚀 Sulphur AI Build Script" -ForegroundColor Cyan
Write-Host "Mode: $Mode" -ForegroundColor Green

# Change to project root directory
$ProjectRoot = Split-Path -Parent $PSScriptRoot
Set-Location $ProjectRoot

# Clean build directories if requested
if ($Clean) {
    Write-Host "🧹 Cleaning build directories..." -ForegroundColor Yellow
    
    if (Test-Path "target") {
        Remove-Item -Recurse -Force "target"
        Write-Host "   Removed: target/" -ForegroundColor Gray
    }
    
    if (Test-Path "src-tauri/target") {
        Remove-Item -Recurse -Force "src-tauri/target"
        Write-Host "   Removed: src-tauri/target/" -ForegroundColor Gray
    }
    
    if (Test-Path "dist") {
        Remove-Item -Recurse -Force "dist"
        Write-Host "   Removed: dist/" -ForegroundColor Gray
    }
    
    if (Test-Path "node_modules") {
        Remove-Item -Recurse -Force "node_modules"
        Write-Host "   Removed: node_modules/" -ForegroundColor Gray
    }
}

# Check prerequisites
Write-Host "🔍 Checking prerequisites..." -ForegroundColor Yellow

# Check if Rust is installed
try {
    $rustVersion = cargo --version
    Write-Host "   ✅ Rust: $rustVersion" -ForegroundColor Green
} catch {
    Write-Host "   ❌ Rust not found. Please install Rust from https://rustup.rs/" -ForegroundColor Red
    exit 1
}

# Check if Node.js is installed
try {
    $nodeVersion = node --version
    Write-Host "   ✅ Node.js: $nodeVersion" -ForegroundColor Green
} catch {
    Write-Host "   ❌ Node.js not found. Please install Node.js from https://nodejs.org/" -ForegroundColor Red
    exit 1
}

# Check if Tauri CLI is installed
try {
    $tauriVersion = cargo tauri --version
    Write-Host "   ✅ Tauri CLI: $tauriVersion" -ForegroundColor Green
} catch {
    Write-Host "   ⚠️  Tauri CLI not found. Installing..." -ForegroundColor Yellow
    cargo install tauri-cli
}

# Install npm dependencies
if (-not (Test-Path "node_modules") -or $Clean) {
    Write-Host "📦 Installing npm dependencies..." -ForegroundColor Yellow
    npm install
    if ($LASTEXITCODE -ne 0) {
        Write-Host "❌ Failed to install npm dependencies" -ForegroundColor Red
        exit 1
    }
}

# Build based on mode
if ($Mode -eq "dev") {
    Write-Host "🔨 Starting development build..." -ForegroundColor Yellow
    Write-Host "   This will start the development server with hot reload" -ForegroundColor Gray
    Write-Host "   Press Ctrl+C to stop the development server" -ForegroundColor Gray
    Write-Host ""
    
    cargo tauri dev
} elseif ($Mode -eq "prod") {
    Write-Host "🔨 Starting production build..." -ForegroundColor Yellow
    Write-Host "   This may take several minutes..." -ForegroundColor Gray
    
    # Run tests first
    Write-Host "🧪 Running tests..." -ForegroundColor Yellow
    cargo test
    if ($LASTEXITCODE -ne 0) {
        Write-Host "❌ Tests failed. Aborting build." -ForegroundColor Red
        exit 1
    }
    
    # Build for production
    cargo tauri build
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✅ Production build completed successfully!" -ForegroundColor Green
        Write-Host "📁 Build artifacts are in:" -ForegroundColor Cyan
        Write-Host "   - src-tauri/target/release/bundle/" -ForegroundColor Gray
    } else {
        Write-Host "❌ Production build failed" -ForegroundColor Red
        exit 1
    }
} else {
    Write-Host "❌ Invalid mode: $Mode. Use 'dev' or 'prod'" -ForegroundColor Red
    exit 1
}

Write-Host "✨ Build script completed!" -ForegroundColor Green
