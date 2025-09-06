use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::collections::HashMap;
use anyhow::{Result, anyhow};
use crate::core::{Workflow, shell::ShellExecutor};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WorkflowStep {
    pub id: Uuid,
    pub command: String,
    pub description: Option<String>,
    pub continue_on_error: bool,
    pub expected_exit_code: Option<i32>,
    pub timeout_seconds: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WorkflowExecution {
    pub id: Uuid,
    pub workflow_id: Uuid,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub status: ExecutionStatus,
    pub steps: Vec<WorkflowStepResult>,
    pub variables: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WorkflowStepResult {
    pub step_id: Uuid,
    pub command: String,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub execution_time_ms: u64,
    pub status: StepStatus,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ExecutionStatus {
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum StepStatus {
    Pending,
    Running,
    Success,
    Failed,
    Skipped,
}

pub struct WorkflowManager {
    pub workflows: HashMap<Uuid, Workflow>,
    pub executions: HashMap<Uuid, WorkflowExecution>,
}

impl WorkflowManager {
    pub fn new() -> Self {
        WorkflowManager {
            workflows: HashMap::new(),
            executions: HashMap::new(),
        }
    }

    pub fn create_workflow(&mut self, name: String, description: String, commands: Vec<String>) -> Uuid {
        let workflow_id = Uuid::new_v4();
        let workflow = Workflow {
            id: workflow_id,
            name,
            description,
            commands,
            created_at: chrono::Utc::now(),
            tags: Vec::new(),
        };

        self.workflows.insert(workflow_id, workflow);
        workflow_id
    }

    pub fn get_workflow(&self, id: &Uuid) -> Option<&Workflow> {
        self.workflows.get(id)
    }

    pub fn list_workflows(&self) -> Vec<&Workflow> {
        self.workflows.values().collect()
    }

    pub fn delete_workflow(&mut self, id: &Uuid) -> Result<()> {
        if self.workflows.remove(id).is_some() {
            Ok(())
        } else {
            Err(anyhow!("Workflow not found"))
        }
    }

    pub async fn execute_workflow(
        &mut self,
        workflow_id: &Uuid,
        shell_executor: &ShellExecutor,
        variables: HashMap<String, String>,
    ) -> Result<Uuid> {
        let workflow = self.workflows.get(workflow_id)
            .ok_or_else(|| anyhow!("Workflow not found"))?;

        let execution_id = Uuid::new_v4();
        let mut execution = WorkflowExecution {
            id: execution_id,
            workflow_id: *workflow_id,
            started_at: chrono::Utc::now(),
            completed_at: None,
            status: ExecutionStatus::Running,
            steps: Vec::new(),
            variables: variables.clone(),
        };

        // Execute each command in the workflow
        for (index, command) in workflow.commands.iter().enumerate() {
            let step_id = Uuid::new_v4();
            
            // Replace variables in command
            let processed_command = self.replace_variables(command, &variables);
            
            tracing::info!("Executing workflow step {}: {}", index + 1, processed_command);

            let start_time = std::time::Instant::now();
            let result = shell_executor.execute(&processed_command).await;
            let execution_time = start_time.elapsed();

            let step_result = match result {
                Ok(cmd_result) => {
                    WorkflowStepResult {
                        step_id,
                        command: processed_command,
                        stdout: cmd_result.stdout,
                        stderr: cmd_result.stderr,
                        exit_code: cmd_result.exit_code,
                        execution_time_ms: execution_time.as_millis() as u64,
                        status: if cmd_result.exit_code == 0 { 
                            StepStatus::Success 
                        } else { 
                            StepStatus::Failed 
                        },
                    }
                }
                Err(e) => {
                    WorkflowStepResult {
                        step_id,
                        command: processed_command,
                        stdout: String::new(),
                        stderr: e.to_string(),
                        exit_code: -1,
                        execution_time_ms: execution_time.as_millis() as u64,
                        status: StepStatus::Failed,
                    }
                }
            };

            let step_failed = step_result.status == StepStatus::Failed;
            execution.steps.push(step_result);

            if step_failed {
                execution.status = ExecutionStatus::Failed;
                break;
            }
        }

        if execution.status == ExecutionStatus::Running {
            execution.status = ExecutionStatus::Completed;
        }

        execution.completed_at = Some(chrono::Utc::now());
        self.executions.insert(execution_id, execution);

        Ok(execution_id)
    }

    pub fn get_execution(&self, id: &Uuid) -> Option<&WorkflowExecution> {
        self.executions.get(id)
    }

    pub fn list_executions(&self) -> Vec<&WorkflowExecution> {
        self.executions.values().collect()
    }

    fn replace_variables(&self, command: &str, variables: &HashMap<String, String>) -> String {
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

    pub fn export_workflow(&self, id: &Uuid) -> Result<String> {
        let workflow = self.workflows.get(id)
            .ok_or_else(|| anyhow!("Workflow not found"))?;
        
        let json = serde_json::to_string_pretty(workflow)?;
        Ok(json)
    }

    pub fn import_workflow(&mut self, json_data: &str) -> Result<Uuid> {
        let mut workflow: Workflow = serde_json::from_str(json_data)?;
        
        // Generate new ID to avoid conflicts
        workflow.id = Uuid::new_v4();
        workflow.created_at = chrono::Utc::now();

        let workflow_id = workflow.id;
        self.workflows.insert(workflow_id, workflow);
        
        Ok(workflow_id)
    }
}
