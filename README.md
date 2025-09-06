# Sulphur AI

An open-source, AI-powered terminal assistant that revolutionizes the command-line experience by integrating artificial intelligence directly into your workflow.

![Sulphur AI Logo](assets/logo.png)

## ✨ Features

- **🤖 AI Command Generation**: Transform natural language requests into precise shell commands
- **📖 Command Explanation**: Get clear, educational explanations of any command
- **🛡️ Security First**: Built-in safety checks and confirmation prompts for dangerous operations
- **🔄 Workflow Builder**: Create, save, and execute custom command sequences
- **📚 Session Management**: Organize your work with visual command blocks and session history
- **🎨 Modern Interface**: Beautiful, responsive UI with dark/light themes
- **🔧 Model Agnostic**: Support for OpenAI, Anthropic Claude, and local AI models
- **🔐 Privacy Focused**: Optional local-only operation with secure credential storage
- **🌍 Cross-Platform**: Native support for Windows, macOS, and Linux

## 🚀 Quick Start

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) (v16 or later)
- [Tauri Prerequisites](https://tauri.app/v1/guides/getting-started/prerequisites)

### Installation

1. **Clone the repository**
   ```bash
   git clone https://github.com/mrsaurabh009/SulphurAI.git
   cd SulphurAI
   ```

2. **Install dependencies**
   ```bash
   cargo install tauri-cli
   npm install
   ```

3. **Set up your AI API key**
   - For OpenAI: Get your API key from [OpenAI Platform](https://platform.openai.com/api-keys)
   - For Anthropic: Get your API key from [Anthropic Console](https://console.anthropic.com/)
   - Launch the app and go to Settings to configure your provider and API key

4. **Run in development mode**
   ```bash
   cargo tauri dev
   ```

5. **Build for production**
   ```bash
   cargo tauri build
   ```

## 💡 Usage Examples

### AI Command Generation

Simply type your request in natural language:

```
// find all Python files larger than 1MB in the current directory
→ find . -name "*.py" -size +1M

// create a backup of my home directory
→ tar -czf ~/backup-$(date +%Y%m%d).tar.gz ~

// show me the top 10 processes using the most memory
→ ps aux --sort=-%mem | head -10
```

### Command Explanation

Select any command and get a detailed explanation:

```bash
grep -r "error" /var/log/ | cut -d':' -f1 | uniq | head -n5
```

**Explanation:**
1. `grep -r "error" /var/log/` - Recursively search for "error" in log files
2. `cut -d':' -f1` - Extract just the filename from each result
3. `uniq` - Remove duplicate filenames
4. `head -n5` - Show only the first 5 unique files

### Workflow Creation

Create reusable command sequences:

```yaml
name: "Deploy to Production"
description: "Build and deploy application"
commands:
  - "npm run build"
  - "npm run test"
  - "docker build -t myapp:latest ."
  - "docker push myapp:latest"
  - "kubectl apply -f deployment.yaml"
```

## 🔧 Configuration

Sulphur AI stores its configuration in a platform-specific location:

- **Windows**: `%APPDATA%\samratindustries\sulphur-ai\config.toml`
- **macOS**: `~/Library/Application Support/com.samratindustries.sulphur-ai/config.toml`
- **Linux**: `~/.config/sulphur-ai/config.toml`

### Example Configuration

```toml
[ai]
provider = "openai"
model = "gpt-4"
max_tokens = 500
temperature = 0.1

[ui]
theme = "dark"
font_family = "JetBrains Mono"
font_size = 14

[security]
require_confirmation_for_dangerous_commands = true
auto_backup_before_destructive_operations = true
secure_api_key_storage = true

[shell]
history_size = 1000
enable_auto_completion = true
```

## 🛡️ Security Features

- **Dangerous Command Detection**: Automatically identifies potentially harmful operations
- **Confirmation Prompts**: Requires explicit confirmation for destructive commands
- **Secure Credential Storage**: API keys stored using OS-native keyring services
- **Command Validation**: Input sanitization and injection prevention
- **Audit Logging**: Optional logging of all executed commands

## 🤝 Contributing

We welcome contributions! Please see our [Contributing Guide](CONTRIBUTING.md) for details.

### Development Setup

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Make your changes and add tests
4. Run tests: `cargo test`
5. Run linters: `cargo clippy`
6. Format code: `cargo fmt`
7. Commit your changes: `git commit -m 'Add amazing feature'`
8. Push to your branch: `git push origin feature/amazing-feature`
9. Open a Pull Request

### Code Style

- Follow Rust's official style guidelines
- Use meaningful variable and function names
- Add documentation for public APIs
- Include tests for new functionality
- Keep commits atomic and well-described

## 📋 Roadmap

### Phase 1: Foundation (Completed)
- [x] Core terminal emulation
- [x] AI command generation
- [x] Command explanation
- [x] Basic security features
- [x] Session management

### Phase 2: Enhanced Features (In Progress)
- [ ] Workflow builder UI
- [ ] Plugin system
- [ ] Multiple AI provider support
- [ ] Advanced security policies
- [ ] Command history search

### Phase 3: Advanced Features (Planned)
- [ ] Collaborative features
- [ ] Cloud sync
- [ ] Advanced workflows with conditionals
- [ ] Integration with popular tools
- [ ] Mobile companion app

## 📊 Supported AI Providers

| Provider | Status | Models Supported |
|----------|--------|-----------------|
| OpenAI | ✅ Ready | GPT-3.5, GPT-4, GPT-4 Turbo |
| Anthropic Claude | ✅ Ready | Claude-3 Haiku, Claude-3 Sonnet |
| Local APIs | ✅ Ready | Any OpenAI-compatible API |
| Hugging Face | 🔄 Planned | Open-source models |
| Azure OpenAI | 🔄 Planned | GPT models via Azure |

## 🆘 Support

- **Documentation**: [docs.sulphur-ai.com](https://docs.sulphur-ai.com)
- **Issues**: [GitHub Issues](https://github.com/mrsaurabh009/SulphurAI/issues)
- **Discussions**: [GitHub Discussions](https://github.com/mrsaurabh009/SulphurAI/discussions)
- **Email**: support@samratindustries.com

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Inspired by [Warp Terminal](https://warp.ai) - thank you for showing what's possible
- Built with [Tauri](https://tauri.app/) for the cross-platform framework
- Uses [Portable PTY](https://github.com/wez/portable-pty) for terminal functionality
- Icons from [Heroicons](https://heroicons.com/)

## 📈 Stats

![GitHub stars](https://img.shields.io/github/stars/mrsaurabh009/SulphurAI?style=social)
![GitHub forks](https://img.shields.io/github/forks/mrsaurabh009/SulphurAI?style=social)
![GitHub issues](https://img.shields.io/github/issues/mrsaurabh009/SulphurAI)
![GitHub license](https://img.shields.io/github/license/mrsaurabh009/SulphurAI)

---

<p align="center">
  Made with ❤️ by <a href="https://samratindustries.com">Samrat Industries and Technologies</a>
</p>
