use std::collections::HashSet;
use regex::Regex;
use anyhow::{Result, anyhow};

#[derive(Debug, Clone)]
pub struct SecurityPolicy {
    pub allowed_commands: HashSet<String>,
    pub blocked_commands: HashSet<String>,
    pub dangerous_patterns: Vec<Regex>,
    pub require_confirmation: bool,
    pub max_command_length: usize,
}

impl Default for SecurityPolicy {
    fn default() -> Self {
        let dangerous_patterns = vec![
            // File deletion patterns
            Regex::new(r"rm\s+-rf?\s+/").unwrap(),
            Regex::new(r"del\s+/[sS]").unwrap(),
            Regex::new(r"rmdir\s+/[sS]").unwrap(),
            
            // System modification
            Regex::new(r"format\s+[cC]:").unwrap(),
            Regex::new(r"mkfs\.\w+").unwrap(),
            Regex::new(r"fdisk\s+/dev/").unwrap(),
            
            // Process killing
            Regex::new(r"killall\s+-9").unwrap(),
            Regex::new(r"pkill\s+-9").unwrap(),
            
            // Database operations
            Regex::new(r"drop\s+(database|table)").unwrap(),
            Regex::new(r"truncate\s+table").unwrap(),
            Regex::new(r"delete\s+from\s+\w+\s*;?\s*$").unwrap(),
            
            // System control
            Regex::new(r"shutdown\s+(-[hHrR]|now)").unwrap(),
            Regex::new(r"reboot\s+(now|0)").unwrap(),
            Regex::new(r"init\s+[06]").unwrap(),
            
            // Permission changes
            Regex::new(r"chmod\s+777").unwrap(),
            Regex::new(r"chown\s+-R\s+root").unwrap(),
            
            // Network operations
            Regex::new(r"wget.*>\s*/dev/").unwrap(),
            Regex::new(r"curl.*>\s*/dev/").unwrap(),
        ];

        SecurityPolicy {
            allowed_commands: HashSet::new(),
            blocked_commands: [
                "format".to_string(),
                "fdisk".to_string(),
                "mkfs".to_string(),
            ].iter().cloned().collect(),
            dangerous_patterns,
            require_confirmation: true,
            max_command_length: 2048,
        }
    }
}

#[derive(Debug, Clone)]
pub enum SecurityThreat {
    DangerousPattern(String),
    BlockedCommand(String),
    TooLong,
    SuspiciousInjection,
    UnauthorizedPath,
}

pub struct SecurityValidator {
    policy: SecurityPolicy,
    sensitive_paths: HashSet<String>,
}

impl SecurityValidator {
    pub fn new(policy: SecurityPolicy) -> Self {
        let sensitive_paths = [
            "/bin", "/usr/bin", "/sbin", "/usr/sbin",
            "/etc", "/var", "/sys", "/proc", "/dev",
            "C:\\Windows", "C:\\Program Files", "C:\\Users",
            "C:\\Windows\\System32", "/System", "/Library",
        ].iter().map(|s| s.to_string()).collect();

        SecurityValidator {
            policy,
            sensitive_paths,
        }
    }

    pub fn validate_command(&self, command: &str) -> Result<Vec<SecurityThreat>> {
        let mut threats = Vec::new();

        // Check command length
        if command.len() > self.policy.max_command_length {
            threats.push(SecurityThreat::TooLong);
        }

        // Check for blocked commands
        for blocked in &self.policy.blocked_commands {
            if command.to_lowercase().contains(&blocked.to_lowercase()) {
                threats.push(SecurityThreat::BlockedCommand(blocked.clone()));
            }
        }

        // Check dangerous patterns
        for pattern in &self.policy.dangerous_patterns {
            if pattern.is_match(command) {
                threats.push(SecurityThreat::DangerousPattern(
                    pattern.as_str().to_string()
                ));
            }
        }

        // Check for command injection patterns
        if self.has_injection_risk(command) {
            threats.push(SecurityThreat::SuspiciousInjection);
        }

        // Check for unauthorized path access
        if self.accesses_sensitive_path(command) {
            threats.push(SecurityThreat::UnauthorizedPath);
        }

        Ok(threats)
    }

    pub fn is_safe_command(&self, command: &str) -> bool {
        match self.validate_command(command) {
            Ok(threats) => threats.is_empty(),
            Err(_) => false,
        }
    }

    pub fn requires_confirmation(&self, command: &str) -> bool {
        if !self.policy.require_confirmation {
            return false;
        }

        match self.validate_command(command) {
            Ok(threats) => !threats.is_empty(),
            Err(_) => true, // Err on the side of caution
        }
    }

    fn has_injection_risk(&self, command: &str) -> bool {
        // Count potentially risky characters
        let risky_chars = [';', '|', '&', '`', '$', '(', ')', '{', '}'];
        let risky_count = risky_chars.iter()
            .map(|&c| command.matches(c).count())
            .sum::<usize>();

        // Also check for common injection patterns
        let injection_patterns = [
            "$(", "${", "`;", "||", "&&", "|&"
        ];

        let has_patterns = injection_patterns.iter()
            .any(|pattern| command.contains(pattern));

        risky_count > 3 || has_patterns
    }

    fn accesses_sensitive_path(&self, command: &str) -> bool {
        // Check if command involves file operations on sensitive paths
        let file_ops = ["rm", "del", "mv", "cp", "copy", "move", "chmod", "chown"];
        
        let has_file_op = file_ops.iter()
            .any(|&op| command.to_lowercase().contains(op));

        if !has_file_op {
            return false;
        }

        // Check if any sensitive path is mentioned
        self.sensitive_paths.iter()
            .any(|path| command.to_lowercase().contains(&path.to_lowercase()))
    }

    pub fn sanitize_command(&self, command: &str) -> String {
        let mut sanitized = command.to_string();

        // Remove null bytes and control characters
        sanitized = sanitized.chars()
            .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
            .collect();

        // Limit length
        if sanitized.len() > self.policy.max_command_length {
            sanitized.truncate(self.policy.max_command_length);
        }

        sanitized
    }

    pub fn get_threat_description(&self, threat: &SecurityThreat) -> String {
        match threat {
            SecurityThreat::DangerousPattern(pattern) => {
                format!("Command matches dangerous pattern: {}", pattern)
            }
            SecurityThreat::BlockedCommand(cmd) => {
                format!("Command contains blocked operation: {}", cmd)
            }
            SecurityThreat::TooLong => {
                format!("Command exceeds maximum length of {} characters", 
                        self.policy.max_command_length)
            }
            SecurityThreat::SuspiciousInjection => {
                "Command contains patterns that may indicate injection attempt".to_string()
            }
            SecurityThreat::UnauthorizedPath => {
                "Command attempts to access sensitive system paths".to_string()
            }
        }
    }

    pub fn create_backup_command(&self, file_path: &str) -> String {
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        
        if cfg!(target_os = "windows") {
            format!("copy \"{}\" \"{}.backup_{}_sulphur\"", file_path, file_path, timestamp)
        } else {
            format!("cp \"{}\" \"{}.backup_{}_sulphur\"", file_path, file_path, timestamp)
        }
    }
}
