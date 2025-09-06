# Contributing to Sulphur AI

We love your input! We want to make contributing to Sulphur AI as easy and transparent as possible, whether it's:

- Reporting a bug
- Discussing the current state of the code
- Submitting a fix
- Proposing new features
- Becoming a maintainer

## Development Process

We use GitHub to host code, to track issues and feature requests, as well as accept pull requests.

### Pull Requests

Pull requests are the best way to propose changes to the codebase. We actively welcome your pull requests:

1. Fork the repo and create your branch from `main`.
2. If you've added code that should be tested, add tests.
3. If you've changed APIs, update the documentation.
4. Ensure the test suite passes.
5. Make sure your code lints.
6. Issue that pull request!

## Development Setup

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) (v16 or later)
- [Tauri Prerequisites](https://tauri.app/v1/guides/getting-started/prerequisites)
- Git

### Local Development

1. **Clone your fork**
   ```bash
   git clone https://github.com/YOUR_USERNAME/SulphurAI.git
   cd SulphurAI
   ```

2. **Install dependencies**
   ```bash
   cargo install tauri-cli
   npm install
   ```

3. **Run the development server**
   ```bash
   cargo tauri dev
   ```

4. **Run tests**
   ```bash
   cargo test
   cargo test --features integration-tests
   ```

5. **Check code formatting**
   ```bash
   cargo fmt --check
   cargo clippy -- -D warnings
   ```

### Project Structure

```
sulphur-ai/
├── src/
│   ├── core/           # Core Rust modules
│   │   ├── ai.rs       # AI integration
│   │   ├── shell.rs    # Shell execution
│   │   ├── workflow.rs # Workflow management
│   │   ├── config.rs   # Configuration
│   │   └── security.rs # Security validation
│   ├── commands.rs     # Tauri command handlers
│   ├── main.rs         # Application entry point
│   ├── index.html      # Frontend HTML
│   ├── styles.css      # Frontend styles
│   └── app.js          # Frontend JavaScript
├── src-tauri/          # Tauri configuration
├── tests/              # Test files
├── docs/               # Documentation
└── scripts/            # Build and utility scripts
```

## Coding Style

### Rust Code Style

We follow the official Rust style guidelines:

- Use `cargo fmt` to format your code
- Use `cargo clippy` to catch common mistakes
- Follow naming conventions:
  - `snake_case` for functions and variables
  - `PascalCase` for types and structs
  - `SCREAMING_SNAKE_CASE` for constants

### Frontend Code Style

- Use 2 spaces for indentation in HTML/CSS/JS
- Use meaningful variable and function names
- Comment complex logic
- Follow modern JavaScript best practices

### Documentation

- Add docstrings to all public functions
- Use `///` for Rust documentation
- Include examples in documentation when helpful
- Keep README and docs up to date

## Testing

### Unit Tests

Write unit tests for new functionality:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_validation() {
        let executor = ShellExecutor::new();
        assert!(executor.validate_command("ls -la").is_ok());
        assert!(executor.validate_command("").is_err());
    }
}
```

### Integration Tests

Add integration tests for complex workflows:

```rust
#[tokio::test]
async fn test_ai_command_generation() {
    let config = AIConfig::default();
    let client = AIClient::new(&config);
    
    let result = client.generate_command("list files", None).await;
    assert!(result.is_ok());
}
```

### Frontend Tests

Test UI functionality:

```javascript
// Example test structure (to be implemented)
describe('Command execution', () => {
    test('should execute simple commands', async () => {
        // Test implementation
    });
});
```

## Commit Message Convention

We follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

```
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
```

### Types

- `feat`: A new feature
- `fix`: A bug fix
- `docs`: Documentation only changes
- `style`: Changes that do not affect the meaning of the code
- `refactor`: A code change that neither fixes a bug nor adds a feature
- `perf`: A code change that improves performance
- `test`: Adding missing tests or correcting existing tests
- `chore`: Changes to the build process or auxiliary tools

### Examples

```
feat(ai): add support for Anthropic Claude API
fix(security): prevent command injection in shell executor
docs(readme): update installation instructions
test(core): add unit tests for workflow execution
```

## Issue Reporting

### Bug Reports

Use the bug report template and include:

- A clear and descriptive title
- Steps to reproduce the issue
- Expected vs actual behavior
- Screenshots if applicable
- Environment details (OS, version, etc.)

### Feature Requests

Use the feature request template and include:

- A clear description of the problem you're solving
- Your proposed solution
- Alternative solutions considered
- Additional context

## Security Issues

Please do not open GitHub issues for security vulnerabilities. Instead:

1. Email us at security@samratindustries.com
2. Include a detailed description of the vulnerability
3. Provide steps to reproduce if possible
4. We'll acknowledge receipt within 24 hours
5. We'll provide a timeline for resolution

## Code of Conduct

### Our Pledge

We pledge to make participation in our project a harassment-free experience for everyone, regardless of age, body size, disability, ethnicity, gender identity and expression, level of experience, nationality, personal appearance, race, religion, or sexual identity and orientation.

### Our Standards

Examples of behavior that contributes to creating a positive environment:

- Using welcoming and inclusive language
- Being respectful of differing viewpoints and experiences
- Gracefully accepting constructive criticism
- Focusing on what is best for the community
- Showing empathy towards other community members

### Enforcement

Project maintainers are responsible for clarifying standards of acceptable behavior and will take appropriate corrective action in response to unacceptable behavior.

## Getting Help

- Check existing [GitHub Issues](https://github.com/mrsaurabh009/SulphurAI/issues)
- Join our [GitHub Discussions](https://github.com/mrsaurabh009/SulphurAI/discussions)
- Read the documentation
- Email us at support@samratindustries.com

## Recognition

Contributors will be recognized in:

- The project README
- Release notes for significant contributions
- A dedicated CONTRIBUTORS.md file
- Special contributor badges

## License

By contributing, you agree that your contributions will be licensed under the MIT License.

## Questions?

Don't hesitate to reach out if you have questions about contributing. We're here to help!

---

Thank you for contributing to Sulphur AI! 🚀
