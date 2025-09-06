use tauri::{command, State};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::collections::HashMap;
use crate::core::{AppState, Workflow};

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandRequest {
    pub prompt: String,
    pub context: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandResponse {
    pub command: String,
    pub explanation: Option<String>,
    pub is_dangerous: bool,
    pub requires_confirmation: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExecuteRequest {
    pub command: String,
    pub session_id: Option<String>,
    pub confirmed: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExecuteResponse {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub execution_time_ms: u64,
    pub block_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkflowRequest {
    pub name: String,
    pub description: String,
    pub commands: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkflowExecuteRequest {
    pub workflow_id: String,
    pub variables: HashMap<String, String>,
}

#[command]
pub async fn ai_generate_command(
    request: CommandRequest,
    state: State<'_, AppState>,
) -> Result<CommandResponse, String> {
    let ai_client = state.ai_client.lock().map_err(|e| e.to_string())?;
    
    match ai_client.generate_command(&request.prompt, request.context.as_deref()).await {
        Ok(command) => {
            // Check if command is dangerous
            let shell_executor = state.shell_executor.lock().map_err(|e| e.to_string())?;
            let is_dangerous = shell_executor.is_dangerous_command(&command);
            
            Ok(CommandResponse {
                command,
                explanation: None,
                is_dangerous,
                requires_confirmation: is_dangerous,
            })
        }
        Err(e) => Err(format!("Failed to generate command: {}", e)),
    }
}

#[command]
pub async fn ai_explain_command(
    command: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let ai_client = state.ai_client.lock().map_err(|e| e.to_string())?;
    
    match ai_client.explain_command(&command).await {
        Ok(explanation) => Ok(explanation),
        Err(e) => Err(format!("Failed to explain command: {}", e)),
    }
}

#[command]
pub async fn execute_command(
    request: ExecuteRequest,
    state: State<'_, AppState>,
) -> Result<ExecuteResponse, String> {
    let shell_executor = state.shell_executor.lock().map_err(|e| e.to_string())?;
    
    // Validate the command
    if let Err(e) = shell_executor.validate_command(&request.command) {
        return Err(format!("Invalid command: {}", e));
    }

    // Check if confirmation is required
    let is_dangerous = shell_executor.is_dangerous_command(&request.command);
    if is_dangerous && !request.confirmed {
        return Err("This command requires confirmation due to potential risks".to_string());
    }

    // Get or create session
    let session_id = if let Some(id_str) = request.session_id {
        Uuid::parse_str(&id_str).map_err(|e| format!("Invalid session ID: {}", e))?
    } else {
        state.create_session("Default Session".to_string())
    };

    // Add command block to session
    let block_id = state.add_command_block(session_id, request.command.clone(), is_dangerous)
        .map_err(|e| format!("Failed to create command block: {}", e))?;

    // Execute the command
    let start_time = std::time::Instant::now();
    match shell_executor.execute(&request.command).await {
        Ok(result) => {
            let execution_time_ms = start_time.elapsed().as_millis() as u64;
            
            // Update the command block with results
            // (In a real implementation, you'd have a method to update the block)
            
            Ok(ExecuteResponse {
                success: result.exit_code == 0,
                stdout: result.stdout,
                stderr: result.stderr,
                exit_code: result.exit_code,
                execution_time_ms,
                block_id: block_id.to_string(),
            })
        }
        Err(e) => Err(format!("Command execution failed: {}", e)),
    }
}

#[command]
pub async fn get_workflows(
    state: State<'_, AppState>,
) -> Result<Vec<Workflow>, String> {
    let workflows = state.workflows.lock().map_err(|e| e.to_string())?;
    Ok(workflows.values().cloned().collect())
}

#[command]
pub async fn create_workflow(
    request: WorkflowRequest,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let mut workflows = state.workflows.lock().map_err(|e| e.to_string())?;
    
    let workflow_id = Uuid::new_v4();
    let workflow = Workflow {
        id: workflow_id,
        name: request.name,
        description: request.description,
        commands: request.commands,
        created_at: chrono::Utc::now(),
        tags: request.tags,
    };

    workflows.insert(workflow_id, workflow);
    Ok(workflow_id.to_string())
}

#[command]
pub async fn execute_workflow(
    request: WorkflowExecuteRequest,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let workflow_id = Uuid::parse_str(&request.workflow_id)
        .map_err(|e| format!("Invalid workflow ID: {}", e))?;

    let shell_executor = state.shell_executor.lock().map_err(|e| e.to_string())?;
    let workflows = state.workflows.lock().map_err(|e| e.to_string())?;
    
    let workflow = workflows.get(&workflow_id)
        .ok_or_else(|| "Workflow not found".to_string())?;

    // In a real implementation, you'd have a WorkflowManager
    // For now, execute commands sequentially
    let mut results = Vec::new();
    
    for (index, command) in workflow.commands.iter().enumerate() {
        let processed_command = replace_variables(command, &request.variables);
        
        match shell_executor.execute(&processed_command).await {
            Ok(result) => {
                if result.exit_code != 0 {
                    return Err(format!("Workflow failed at step {}: {}", index + 1, result.stderr));
                }
                results.push(result);
            }
            Err(e) => {
                return Err(format!("Workflow failed at step {}: {}", index + 1, e));
            }
        }
    }

    Ok("Workflow completed successfully".to_string())
}

#[command]
pub async fn get_sessions(
    state: State<'_, AppState>,
) -> Result<Vec<crate::core::Session>, String> {
    let sessions = state.sessions.lock().map_err(|e| e.to_string())?;
    Ok(sessions.values().cloned().collect())
}

#[command]
pub async fn create_session(
    name: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let session_id = state.create_session(name);
    Ok(session_id.to_string())
}

#[command]
pub async fn get_config(
    state: State<'_, AppState>,
) -> Result<crate::core::config::Config, String> {
    let config = state.config.lock().map_err(|e| e.to_string())?;
    Ok(config.clone())
}

#[command]
pub async fn update_config(
    new_config: crate::core::config::Config,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut config = state.config.lock().map_err(|e| e.to_string())?;
    *config = new_config.clone();
    config.save().map_err(|e| e.to_string())?;
    Ok(())
}

fn replace_variables(command: &str, variables: &HashMap<String, String>) -> String {
    let mut result = command.to_string();
    
    for (key, value) in variables {
        let placeholder = format!("{{{}}}", key);
        result = result.replace(&placeholder, value);
    }

    // Also replace environment variables
    for (key, value) in std::env::vars() {
        let placeholder = format!("${{{}}}", key);
        result = result.replace(&placeholder, &value);
    }

    result
}
