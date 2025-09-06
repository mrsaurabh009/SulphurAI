use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use directories::ProjectDirs;
use anyhow::{Result, anyhow};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub ai: AIConfig,
    pub ui: UIConfig,
    pub security: SecurityConfig,
    pub shell: ShellConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AIConfig {
    pub provider: String, // "openai", "anthropic", or URL for local
    pub model: String,
    pub api_key: Option<String>,
    pub max_tokens: u32,
    pub temperature: f32,
    pub timeout_seconds: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UIConfig {
    pub theme: String, // "dark", "light", "auto"
    pub font_family: String,
    pub font_size: u16,
    pub window_width: u32,
    pub window_height: u32,
    pub show_line_numbers: bool,
    pub enable_syntax_highlighting: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SecurityConfig {
    pub require_confirmation_for_dangerous_commands: bool,
    pub auto_backup_before_destructive_operations: bool,
    pub log_all_commands: bool,
    pub secure_api_key_storage: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ShellConfig {
    pub default_shell: Option<String>,
    pub working_directory: Option<PathBuf>,
    pub environment_variables: std::collections::HashMap<String, String>,
    pub history_size: usize,
    pub enable_auto_completion: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            ai: AIConfig {
                provider: "openai".to_string(),
                model: "gpt-4".to_string(),
                api_key: None,
                max_tokens: 500,
                temperature: 0.1,
                timeout_seconds: 30,
            },
            ui: UIConfig {
                theme: "dark".to_string(),
                font_family: "JetBrains Mono".to_string(),
                font_size: 14,
                window_width: 1200,
                window_height: 800,
                show_line_numbers: true,
                enable_syntax_highlighting: true,
            },
            security: SecurityConfig {
                require_confirmation_for_dangerous_commands: true,
                auto_backup_before_destructive_operations: true,
                log_all_commands: true,
                secure_api_key_storage: true,
            },
            shell: ShellConfig {
                default_shell: None,
                working_directory: None,
                environment_variables: std::collections::HashMap::new(),
                history_size: 1000,
                enable_auto_completion: true,
            },
        }
    }
}

impl Config {
    pub fn load() -> Result<Config> {
        let config_path = Self::get_config_path()?;
        
        if config_path.exists() {
            let config_str = std::fs::read_to_string(&config_path)?;
            let config: Config = toml::from_str(&config_str)
                .or_else(|_| serde_json::from_str(&config_str))
                .map_err(|e| anyhow!("Failed to parse configuration: {}", e))?;
            Ok(config)
        } else {
            // Create default config and save it
            let default_config = Config::default();
            default_config.save()?;
            Ok(default_config)
        }
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::get_config_path()?;
        
        // Ensure config directory exists
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let config_str = toml::to_string_pretty(self)?;
        std::fs::write(&config_path, config_str)?;
        
        Ok(())
    }

    pub fn get_config_path() -> Result<PathBuf> {
        if let Some(proj_dirs) = ProjectDirs::from("com", "samratindustries", "sulphur-ai") {
            Ok(proj_dirs.config_dir().join("config.toml"))
        } else {
            Err(anyhow!("Unable to determine config directory"))
        }
    }

    pub fn set_api_key(&mut self, api_key: String) -> Result<()> {
        if self.security.secure_api_key_storage {
            // Store in system keyring
            let keyring = keyring::Entry::new("sulphur-ai", "api-key")?;
            keyring.set_password(&api_key)?;
            self.ai.api_key = Some("***STORED_IN_KEYRING***".to_string());
        } else {
            self.ai.api_key = Some(api_key);
        }
        self.save()?;
        Ok(())
    }

    pub fn get_api_key(&self) -> Result<Option<String>> {
        if self.security.secure_api_key_storage {
            let keyring = keyring::Entry::new("sulphur-ai", "api-key")?;
            match keyring.get_password() {
                Ok(password) => Ok(Some(password)),
                Err(keyring::Error::NoEntry) => Ok(None),
                Err(e) => Err(anyhow!("Failed to retrieve API key from keyring: {}", e)),
            }
        } else {
            Ok(self.ai.api_key.clone())
        }
    }
}
