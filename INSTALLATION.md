# 📋 Installation Guide - Sulphur AI

This guide will walk you through setting up Sulphur AI on your system, from installing prerequisites to running your first AI-powered terminal session.

## 🚀 Quick Start (For Experienced Developers)

```bash
# 1. Install prerequisites (Rust, Node.js, Git)
# 2. Clone and setup
git clone https://github.com/mrsaurabh009/SulphurAI.git
cd SulphurAI
npm install

# 3. Configure AI provider (OpenAI/Claude)
# 4. Run development server
cargo tauri dev
```

## 📋 Prerequisites

### Required Software

| Software | Minimum Version | Purpose | Installation Link |
|----------|-----------------|---------|------------------|
| **Rust** | 1.70+ | Backend development | [rustup.rs](https://rustup.rs/) |
| **Node.js** | 16.0+ | Frontend build tools | [nodejs.org](https://nodejs.org/) |
| **Git** | 2.0+ | Version control | [git-scm.com](https://git-scm.com/) |

### Platform-Specific Requirements

#### Windows
- **Visual Studio Build Tools**: Required for native compilation
  - Download: [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
  - Or install: `winget install Microsoft.VisualStudio.2022.BuildTools`
- **WebView2**: Usually pre-installed on Windows 10/11
  - If missing: [Microsoft Edge WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)

#### macOS
- **Xcode Command Line Tools**: Required for native compilation
  ```bash
  xcode-select --install
  ```

#### Linux (Ubuntu/Debian)
```bash
sudo apt update
sudo apt install -y \
    build-essential \
    curl \
    wget \
    libssl-dev \
    libgtk-3-dev \
    libwebkit2gtk-4.0-dev \
    libappindicator3-dev \
    librsvg2-dev \
    patchelf
```

#### Linux (Fedora/RHEL)
```bash
sudo dnf update
sudo dnf install -y \
    gcc \
    gcc-c++ \
    make \
    curl \
    wget \
    openssl-devel \
    gtk3-devel \
    webkit2gtk3-devel \
    libappindicator-gtk3-devel \
    librsvg2-devel
```

#### Linux (Arch)
```bash
sudo pacman -Syu
sudo pacman -S \
    base-devel \
    curl \
    wget \
    openssl \
    gtk3 \
    webkit2gtk \
    libappindicator-gtk3 \
    librsvg
```

## 🔧 Step-by-Step Installation

### Step 1: Install Rust

#### Windows/macOS/Linux
```bash
# Install Rust using rustup (recommended)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Restart your terminal or run:
source $HOME/.cargo/env

# Verify installation
rustc --version
cargo --version
```

#### Alternative: Using Package Manager
```bash
# Windows (Chocolatey)
choco install rust

# macOS (Homebrew)
brew install rust

# Linux (Snap)
sudo snap install rustup --classic
```

### Step 2: Install Node.js

#### Method 1: Official Installer
- Visit [nodejs.org](https://nodejs.org/)
- Download LTS version for your platform
- Follow installation wizard

#### Method 2: Package Manager
```bash
# Windows (Chocolatey)
choco install nodejs

# macOS (Homebrew)
brew install node

# Linux (Ubuntu/Debian)
curl -fsSL https://deb.nodesource.com/setup_lts.x | sudo -E bash -
sudo apt-get install -y nodejs

# Verify installation
node --version
npm --version
```

### Step 3: Install Git

#### Windows
- Download from [git-scm.com](https://git-scm.com/)
- Or use: `winget install Git.Git`

#### macOS
```bash
# Usually pre-installed, or install via Homebrew
brew install git
```

#### Linux
```bash
# Ubuntu/Debian
sudo apt install git

# Fedora
sudo dnf install git

# Arch
sudo pacman -S git
```

### Step 4: Clone and Setup Project

```bash
# Clone the repository
git clone https://github.com/mrsaurabh009/SulphurAI.git
cd SulphurAI

# Install Node.js dependencies
npm install

# Install Tauri CLI
cargo install tauri-cli

# Verify Tauri installation
cargo tauri --version
```

### Step 5: Configure AI Provider

Sulphur AI supports multiple AI providers. Choose one:

#### Option A: OpenAI
1. Get API key from [OpenAI Platform](https://platform.openai.com/api-keys)
2. Launch Sulphur AI: `cargo tauri dev`
3. Go to Settings → AI Provider → OpenAI
4. Enter your API key and select model (e.g., `gpt-4`)

#### Option B: Anthropic Claude
1. Get API key from [Anthropic Console](https://console.anthropic.com/)
2. Launch Sulphur AI: `cargo tauri dev`
3. Go to Settings → AI Provider → Anthropic
4. Enter your API key and select model (e.g., `claude-3-sonnet-20240229`)

#### Option C: Local AI (Advanced)
1. Set up a local AI server (e.g., Ollama, LocalAI)
2. Ensure it's running on a local port
3. Go to Settings → AI Provider → Local API
4. Enter your local API URL (e.g., `http://localhost:11434`)

### Step 6: First Run

```bash
# Development mode (with hot reload)
cargo tauri dev

# Or use the build script
./scripts/build.sh --mode dev         # Linux/macOS
.\scripts\build.ps1 -Mode dev         # Windows
```

The application should launch with the Sulphur AI interface!

## 🛠️ Development Setup

### Using Build Scripts

#### Windows (PowerShell)
```powershell
# Development with clean build
.\scripts\build.ps1 -Mode dev -Clean

# Production build
.\scripts\build.ps1 -Mode prod

# Help
.\scripts\build.ps1 -Help
```

#### Linux/macOS (Bash)
```bash
# Make script executable
chmod +x scripts/build.sh

# Development with clean build
./scripts/build.sh --mode dev --clean

# Production build
./scripts/build.sh --mode prod

# Help
./scripts/build.sh --help
```

### Manual Development Workflow

```bash
# 1. Install/update dependencies
npm install
cargo update

# 2. Run tests
cargo test
npm test

# 3. Check code quality
cargo clippy
cargo fmt --check

# 4. Start development server
cargo tauri dev
```

## 📦 Building for Production

### Generate Release Builds

```bash
# Using build script (recommended)
./scripts/build.sh --mode prod

# Manual build
cargo tauri build
```

### Build Artifacts

After successful build, find your installers in:

- **Windows**: `src-tauri/target/release/bundle/msi/`
- **macOS**: `src-tauri/target/release/bundle/dmg/`
- **Linux**: `src-tauri/target/release/bundle/deb/` or `src-tauri/target/release/bundle/appimage/`

## 🔧 Configuration

### Configuration File Locations

- **Windows**: `%APPDATA%\mrsaurabh009\sulphur-ai\config.toml`
- **macOS**: `~/Library/Application Support/com.mrsaurabh009.sulphur-ai/config.toml`
- **Linux**: `~/.config/sulphur-ai/config.toml`

### Example Configuration

```toml
[ai]
provider = "openai"
model = "gpt-4"
api_key = "***STORED_IN_KEYRING***"
max_tokens = 500
temperature = 0.1
timeout_seconds = 30

[ui]
theme = "dark"
font_family = "JetBrains Mono"
font_size = 14
window_width = 1200
window_height = 800
show_line_numbers = true
enable_syntax_highlighting = true

[security]
require_confirmation_for_dangerous_commands = true
auto_backup_before_destructive_operations = true
log_all_commands = true
secure_api_key_storage = true

[shell]
default_shell = ""
working_directory = ""
history_size = 1000
enable_auto_completion = true
```

## 🚨 Troubleshooting

### Common Issues

#### 1. Rust/Cargo Not Found
```bash
# Add Rust to PATH manually
export PATH="$HOME/.cargo/bin:$PATH"

# Or restart terminal after Rust installation
```

#### 2. Node.js Permission Issues (Linux/macOS)
```bash
# Fix npm permissions
mkdir ~/.npm-global
npm config set prefix '~/.npm-global'
export PATH=~/.npm-global/bin:$PATH
```

#### 3. Build Fails on Linux
```bash
# Install missing dependencies
sudo apt install -y pkg-config libssl-dev

# Or for Fedora
sudo dnf install pkgconfig openssl-devel
```

#### 4. WebView2 Missing (Windows)
- Download and install [Microsoft Edge WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)

#### 5. Tauri CLI Installation Fails
```bash
# Alternative installation methods
cargo install --locked tauri-cli

# Or install specific version
cargo install tauri-cli --version 1.5.0
```

### Debug Mode

Run with debug information:

```bash
# Set debug environment variable
export RUST_LOG=debug
cargo tauri dev

# Windows PowerShell
$env:RUST_LOG="debug"
cargo tauri dev
```

### Getting Help

If you encounter issues:

1. **Check Prerequisites**: Ensure all required software is installed
2. **Update Dependencies**: Run `cargo update` and `npm update`
3. **Clear Cache**: Delete `target/` and `node_modules/` directories, then reinstall
4. **Check Logs**: Look for error messages in the terminal output
5. **Platform-Specific**: Check platform-specific requirements above
6. **Community Support**: 
   - [GitHub Issues](https://github.com/mrsaurabh009/SulphurAI/issues)
   - [GitHub Discussions](https://github.com/mrsaurabh009/SulphurAI/discussions)

## ✅ Verification

After installation, verify everything works:

```bash
# 1. Check installations
rustc --version
node --version
cargo tauri --version

# 2. Run tests
cargo test

# 3. Start application
cargo tauri dev

# 4. Test basic functionality:
#    - Type: // list all files in current directory
#    - Check if AI generates: ls -la or dir
#    - Execute the command
```

## 🎉 Next Steps

Once installed:

1. **Configure AI Provider**: Add your API key in Settings
2. **Try Examples**: Use the natural language interface
3. **Create Workflows**: Save commonly used command sequences
4. **Explore Features**: Command explanations, safety confirmations
5. **Customize**: Adjust themes, fonts, and security settings

**Welcome to Sulphur AI! 🚀**

---

For more detailed documentation, visit the [main README](README.md) or check out [CONTRIBUTING.md](CONTRIBUTING.md) if you want to contribute to the project.
