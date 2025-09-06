use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use anyhow::{Result, anyhow};
use portable_pty::{PtySize, PtySystem};

#[derive(Debug, Clone)]
pub struct CommandResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub execution_time: Duration,
}

pub struct ShellExecutor {
    pub working_directory: std::path::PathBuf,
}

impl ShellExecutor {
    pub fn new() -> Self {
        ShellExecutor {
            working_directory: std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("/")),
        }
    }

    pub fn set_working_directory(&mut self, path: std::path::PathBuf) -> Result<()> {
        if path.exists() && path.is_dir() {
            self.working_directory = path;
            Ok(())
        } else {
            Err(anyhow!("Directory does not exist: {:?}", path))
        }
    }

    pub async fn execute(&self, command: &str) -> Result<CommandResult> {
        let start_time = Instant::now();
        
        let (shell, flag) = if cfg!(target_os = "windows") {
            ("cmd", "/C")
        } else {
            ("sh", "-c")
        };

        let mut cmd = Command::new(shell);
        cmd.arg(flag)
           .arg(command)
           .current_dir(&self.working_directory)
           .stdout(Stdio::piped())
           .stderr(Stdio::piped());

        let output = cmd.output()?;
        let execution_time = start_time.elapsed();

        Ok(CommandResult {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
            execution_time,
        })
    }

    pub fn is_dangerous_command(&self, command: &str) -> bool {
        let dangerous_patterns = [
            "rm -rf",
            "rm -fr", 
            "del /s",
            "format",
            "mkfs",
            "dd if=",
            "fdisk",
            "parted",
            "> /dev/",
            "drop database",
            "drop table",
            "truncate table",
            "delete from",
            "shutdown",
            "reboot",
            "init 0",
            "init 6",
            "halt",
            "poweroff",
            "chmod 777",
            "chown -R",
            "killall",
            "pkill -9",
        ];

        let command_lower = command.to_lowercase();
        
        for pattern in &dangerous_patterns {
            if command_lower.contains(pattern) {
                return true;
            }
        }

        // Check for file operations on important directories
        let sensitive_paths = [
            "/bin", "/usr", "/etc", "/var", "/sys", "/proc",
            "c:\\windows", "c:\\program files", "c:\\users",
        ];

        for path in &sensitive_paths {
            if command_lower.contains(path) && 
               (command_lower.contains("rm ") || command_lower.contains("del ") ||
                command_lower.contains("rmdir") || command_lower.contains("rd ")) {
                return true;
            }
        }

        false
    }

    pub fn validate_command(&self, command: &str) -> Result<()> {
        // Basic validation
        if command.trim().is_empty() {
            return Err(anyhow!("Command cannot be empty"));
        }

        // Check for command injection patterns
        let injection_patterns = [
            ";", "&&", "||", "|", "`", "$(", "${",
        ];

        let suspicious_count = injection_patterns.iter()
            .filter(|pattern| command.contains(*pattern))
            .count();

        if suspicious_count > 2 {
            return Err(anyhow!("Command contains suspicious patterns that may indicate injection"));
        }

        Ok(())
    }

    pub async fn execute_interactive(&self, command: &str) -> Result<()> {
        // For interactive commands, we'll use portable-pty
        let pty_system = portable_pty::native_pty_system();
        let pty_pair = pty_system.openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })?;

        let mut child = pty_pair.slave.spawn_command(
            if cfg!(target_os = "windows") {
                portable_pty::CommandBuilder::new("cmd")
                    .arg("/C")
                    .arg(command)
            } else {
                portable_pty::CommandBuilder::new("sh")
                    .arg("-c")
                    .arg(command)
            }
        )?;

        // For now, just wait for completion
        // In a real implementation, you'd handle I/O properly
        let exit_status = child.wait()?;
        
        if exit_status.success() {
            Ok(())
        } else {
            Err(anyhow!("Command failed with exit code: {:?}", exit_status.code()))
        }
    }
}
