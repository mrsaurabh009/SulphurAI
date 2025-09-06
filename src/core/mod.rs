use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub mod ai;
pub mod shell;
pub mod workflow;
pub mod config;
pub mod security;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CommandBlock {
    pub id: Uuid,
    pub command: String,
    pub output: Option<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub execution_time: Option<u64>, // milliseconds
    pub exit_code: Option<i32>,
    pub is_dangerous: bool,
    pub confirmed: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Session {
    pub id: Uuid,
    pub name: String,
    pub blocks: Vec<CommandBlock>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_active: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Workflow {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub commands: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub tags: Vec<String>,
}

pub struct AppState {
    pub sessions: Arc<Mutex<HashMap<Uuid, Session>>>,
    pub workflows: Arc<Mutex<HashMap<Uuid, Workflow>>>,
    pub current_session: Arc<Mutex<Option<Uuid>>>,
    pub config: Arc<Mutex<config::Config>>,
    pub ai_client: Arc<Mutex<ai::AIClient>>,
    pub shell_executor: Arc<Mutex<shell::ShellExecutor>>,
}

impl AppState {
    pub fn new() -> Self {
        let config = config::Config::load().unwrap_or_default();
        let ai_client = ai::AIClient::new(&config.ai);
        let shell_executor = shell::ShellExecutor::new();

        AppState {
            sessions: Arc::new(Mutex::new(HashMap::new())),
            workflows: Arc::new(Mutex::new(HashMap::new())),
            current_session: Arc::new(Mutex::new(None)),
            config: Arc::new(Mutex::new(config)),
            ai_client: Arc::new(Mutex::new(ai_client)),
            shell_executor: Arc::new(Mutex::new(shell_executor)),
        }
    }

    pub fn create_session(&self, name: String) -> Uuid {
        let session_id = Uuid::new_v4();
        let session = Session {
            id: session_id,
            name,
            blocks: Vec::new(),
            created_at: chrono::Utc::now(),
            last_active: chrono::Utc::now(),
        };

        let mut sessions = self.sessions.lock().unwrap();
        sessions.insert(session_id, session);
        
        let mut current = self.current_session.lock().unwrap();
        *current = Some(session_id);
        
        session_id
    }

    pub fn add_command_block(&self, session_id: Uuid, command: String, is_dangerous: bool) -> Result<Uuid, String> {
        let block_id = Uuid::new_v4();
        let block = CommandBlock {
            id: block_id,
            command,
            output: None,
            timestamp: chrono::Utc::now(),
            execution_time: None,
            exit_code: None,
            is_dangerous,
            confirmed: !is_dangerous, // Auto-confirm non-dangerous commands
        };

        let mut sessions = self.sessions.lock().unwrap();
        if let Some(session) = sessions.get_mut(&session_id) {
            session.blocks.push(block);
            session.last_active = chrono::Utc::now();
            Ok(block_id)
        } else {
            Err("Session not found".to_string())
        }
    }
}
