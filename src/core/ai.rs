use serde::{Deserialize, Serialize};
use reqwest::Client;
use anyhow::{Result, anyhow};
use crate::core::config::AIConfig;

#[derive(Debug, Clone)]
pub enum AIProvider {
    OpenAI,
    Anthropic,
    Local(String), // URL for local API
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AIRequest {
    pub model: String,
    pub messages: Vec<Message>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct AIResponse {
    pub choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
pub struct Choice {
    pub message: Message,
    pub finish_reason: Option<String>,
}

pub struct AIClient {
    pub provider: AIProvider,
    pub api_key: Option<String>,
    pub model: String,
    pub client: Client,
}

impl AIClient {
    pub fn new(config: &AIConfig) -> Self {
        let provider = match config.provider.as_str() {
            "openai" => AIProvider::OpenAI,
            "anthropic" => AIProvider::Anthropic,
            url if url.starts_with("http") => AIProvider::Local(url.to_string()),
            _ => AIProvider::OpenAI, // Default fallback
        };

        AIClient {
            provider,
            api_key: config.api_key.clone(),
            model: config.model.clone(),
            client: Client::new(),
        }
    }

    pub async fn generate_command(&self, prompt: &str, context: Option<&str>) -> Result<String> {
        let system_prompt = r#"
You are Sulphur AI, an expert terminal assistant. Generate safe, accurate shell commands based on user requests.

Rules:
1. Return ONLY the command, no explanations
2. Use cross-platform commands when possible
3. For dangerous operations (rm, format, drop, etc.), add safety flags
4. If the request is unclear, return an error message starting with "ERROR:"

Examples:
User: "find all Python files larger than 1MB"
Response: find . -name "*.py" -size +1M

User: "delete all .log files"
Response: find . -name "*.log" -delete
"#;

        let messages = vec![
            Message {
                role: "system".to_string(),
                content: system_prompt.to_string(),
            },
            Message {
                role: "user".to_string(),
                content: if let Some(ctx) = context {
                    format!("Context: {}\n\nRequest: {}", ctx, prompt)
                } else {
                    prompt.to_string()
                },
            },
        ];

        self.send_request(messages).await
    }

    pub async fn explain_command(&self, command: &str) -> Result<String> {
        let system_prompt = r#"
You are Sulphur AI, an expert at explaining shell commands. Provide clear, concise explanations of what commands do.

Format your response as:
1. Brief summary
2. Parameter breakdown (if applicable)
3. Potential risks or important notes (if any)

Be educational but concise.
"#;

        let messages = vec![
            Message {
                role: "system".to_string(),
                content: system_prompt.to_string(),
            },
            Message {
                role: "user".to_string(),
                content: format!("Explain this command: {}", command),
            },
        ];

        self.send_request(messages).await
    }

    async fn send_request(&self, messages: Vec<Message>) -> Result<String> {
        let request = AIRequest {
            model: self.model.clone(),
            messages,
            max_tokens: Some(500),
            temperature: Some(0.1),
        };

        let (url, headers) = match &self.provider {
            AIProvider::OpenAI => {
                let mut headers = reqwest::header::HeaderMap::new();
                if let Some(key) = &self.api_key {
                    headers.insert(
                        reqwest::header::AUTHORIZATION,
                        format!("Bearer {}", key).parse()?,
                    );
                }
                headers.insert(
                    reqwest::header::CONTENT_TYPE,
                    "application/json".parse()?,
                );
                ("https://api.openai.com/v1/chat/completions".to_string(), headers)
            }
            AIProvider::Anthropic => {
                let mut headers = reqwest::header::HeaderMap::new();
                if let Some(key) = &self.api_key {
                    headers.insert("x-api-key", key.parse()?);
                }
                headers.insert(
                    reqwest::header::CONTENT_TYPE,
                    "application/json".parse()?,
                );
                ("https://api.anthropic.com/v1/messages".to_string(), headers)
            }
            AIProvider::Local(url) => {
                let headers = reqwest::header::HeaderMap::new();
                (format!("{}/v1/chat/completions", url), headers)
            }
        };

        let response = self
            .client
            .post(&url)
            .headers(headers)
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(anyhow!("AI API request failed: {}", response.status()));
        }

        let ai_response: AIResponse = response.json().await?;
        
        if let Some(choice) = ai_response.choices.first() {
            Ok(choice.message.content.trim().to_string())
        } else {
            Err(anyhow!("No response from AI"))
        }
    }
}
