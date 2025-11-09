use crate::error::AgentError;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Validate that a path is within the workspace directory
/// Prevents directory traversal attacks
pub fn validate_path(path: &Path, workspace: &Path) -> Result<()> {
    // Ensure workspace is absolute
    if !workspace.is_absolute() {
        return Err(AgentError::path_validation(format!(
            "Workspace must be an absolute path: {}",
            workspace.display()
        ))
        .into());
    }

    // Ensure path is absolute
    let absolute_path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        workspace.join(path)
    };

    // Canonicalize workspace
    let canonical_workspace = workspace
        .canonicalize()
        .with_context(|| format!("Failed to canonicalize workspace: {}", workspace.display()))?;

    // Check if path is within workspace
    // For existing paths, canonicalize and check
    // For non-existing paths, check if parent directory is within workspace
    let path_within_workspace = if absolute_path.exists() {
        let canonical_path = absolute_path
            .canonicalize()
            .with_context(|| format!("Failed to canonicalize path: {}", absolute_path.display()))?;
        canonical_path.starts_with(&canonical_workspace)
    } else {
        // For non-existing paths, check if parent directory is within workspace
        if let Some(parent) = absolute_path.parent() {
            if parent.exists() {
                // Parent exists, canonicalize and check
                let canonical_parent = parent
                    .canonicalize()
                    .with_context(|| format!("Failed to canonicalize parent: {}", parent.display()))?;
                canonical_parent.starts_with(&canonical_workspace)
            } else {
                // Parent doesn't exist, recursively check parent's parent
                // But first check if the path string starts with workspace (basic check)
                let workspace_str = canonical_workspace.to_string_lossy().to_string();
                let path_str = absolute_path.to_string_lossy().to_string();
                path_str.starts_with(&workspace_str)
            }
        } else {
            // No parent (root path), should not be in workspace
            false
        }
    };

    if !path_within_workspace {
        return Err(AgentError::path_validation(format!(
            "Path '{}' is outside workspace '{}'",
            path.display(),
            workspace.display()
        ))
        .into());
    }

    // Check for dangerous patterns
    let path_str = path.to_string_lossy();
    if path_str.contains("..") || path_str.contains("//") {
        return Err(AgentError::path_validation(format!(
            "Path contains dangerous patterns: {}",
            path.display()
        ))
        .into());
    }

    Ok(())
}

/// Check if a command is dangerous
pub fn is_dangerous_command(command: &str) -> bool {
    let command_lower = command.to_lowercase();
    let dangerous_commands = [
        "rm", "rmdir", "del", "delete", "format", "mkfs", "dd", "shred",
        "mkfs.ext", "mkfs.ntfs", "fdisk", "parted", "wipefs",
        "chmod", "chown", "chgrp", "umount", "mount",
        "sudo", "su", "doas",
        "passwd", "useradd", "userdel", "groupadd", "groupdel",
        "systemctl", "service", "init",
        "killall", "pkill", "kill",
        "iptables", "firewall", "ufw",
        "crontab", "at",
        "history", "bash_history",
    ];

    // Check if command matches any dangerous command
    for dangerous in &dangerous_commands {
        if command_lower == *dangerous || command_lower.starts_with(&format!("{} ", dangerous)) {
            return true;
        }
    }

    // Check for dangerous patterns
    let dangerous_patterns = [
        "rm -rf",
        "rm -r",
        "rm -f",
        "rm *",
        "rm -",
        "> /dev/",
        "> /proc/",
        "> /sys/",
        "| rm",
        "&& rm",
        "|| rm",
        "; rm",
        "chmod 777",
        "chmod +x",
        "chown root",
        "sudo ",
        "su -",
        "mkfs",
        "format",
        "dd if=",
        "shred",
    ];

    for pattern in &dangerous_patterns {
        if command_lower.contains(pattern) {
            return true;
        }
    }

    false
}

/// Validate a command for dangerous operations
pub fn validate_command(command: &str) -> Result<()> {
    if command.trim().is_empty() {
        return Err(AgentError::validation("Command cannot be empty".to_string()).into());
    }

    if is_dangerous_command(command) {
        return Err(AgentError::validation(format!(
            "Dangerous command detected: {}",
            command
        ))
        .into());
    }

    // Check for command injection patterns
    let dangerous_chars = [';', '|', '&', '`', '$', '(', ')', '<', '>'];
    for char in dangerous_chars {
        if command.contains(char) {
            // Allow some safe uses
            if char == '|' && !command.contains("| rm") && !command.contains("| sudo") {
                // Pipes might be okay in some contexts, but we'll be conservative
                continue;
            }
            if char == '&' && !command.contains("&& rm") && !command.contains("&& sudo") {
                // && might be okay for chaining safe commands
                continue;
            }
            return Err(AgentError::validation(format!(
                "Command contains potentially dangerous character '{}': {}",
                char, command
            ))
            .into());
        }
    }

    Ok(())
}

/// Validate a Git repository URL
pub fn validate_repo_url(url: &str) -> Result<()> {
    if url.trim().is_empty() {
        return Err(AgentError::validation("Repository URL cannot be empty".to_string()).into());
    }

    // Check for valid URL formats
    let valid_prefixes = ["http://", "https://", "git@", "ssh://"];
    let has_valid_prefix = valid_prefixes.iter().any(|prefix| url.starts_with(prefix));

    if !has_valid_prefix {
        return Err(AgentError::validation(format!(
            "Invalid repository URL format: {}. Must start with http://, https://, git@, or ssh://",
            url
        ))
        .into());
    }

    // Check for dangerous patterns (but allow // in http:// and https://)
    let url_without_protocol = if url.starts_with("http://") {
        &url[7..]
    } else if url.starts_with("https://") {
        &url[8..]
    } else if url.starts_with("ssh://") {
        &url[6..]
    } else {
        url
    };

    if url_without_protocol.contains("..") || url_without_protocol.contains("//") {
        return Err(AgentError::validation(format!(
            "Repository URL contains dangerous patterns: {}",
            url
        ))
        .into());
    }

    // Basic URL validation
    if url.len() > 2048 {
        return Err(AgentError::validation(
            "Repository URL is too long (max 2048 characters)".to_string(),
        )
        .into());
    }

    // For SSH URLs, validate format
    if url.starts_with("git@") {
        // Format: git@hostname:path/to/repo.git
        if !url.contains(':') {
            return Err(AgentError::validation(format!(
                "Invalid SSH URL format: {}. Expected format: git@hostname:path/to/repo.git",
                url
            ))
            .into());
        }
    }

    // For HTTP/HTTPS URLs, validate basic structure
    if url.starts_with("http://") || url.starts_with("https://") {
        // Basic check for valid URL structure
        if !url.contains('.') && !url.contains('/') {
            return Err(AgentError::validation(format!(
                "Invalid HTTP/HTTPS URL format: {}",
                url
            ))
            .into());
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_validate_path_within_workspace() {
        let temp_dir = TempDir::new().unwrap();
        let workspace = temp_dir.path().to_path_buf();

        // Create a subdirectory
        let subdir = workspace.join("project");
        fs::create_dir_all(&subdir).unwrap();

        // Valid path within workspace (existing)
        assert!(validate_path(&subdir, &workspace).is_ok());
        
        // Valid path within workspace (non-existing file, but parent exists)
        let file_path = workspace.join("project").join("file.txt");
        // Parent directory already exists from subdir creation above
        assert!(validate_path(&file_path, &workspace).is_ok());
    }

    #[test]
    fn test_validate_path_outside_workspace() {
        let temp_dir = TempDir::new().unwrap();
        let workspace = temp_dir.path().to_path_buf();

        // Path outside workspace
        let outside_path = PathBuf::from("/etc/passwd");
        assert!(validate_path(&outside_path, &workspace).is_err());
    }

    #[test]
    fn test_validate_path_with_dotdot() {
        let temp_dir = TempDir::new().unwrap();
        let workspace = temp_dir.path().to_path_buf();

        // Path with .. should be rejected
        let dangerous_path = workspace.join("..").join("etc");
        assert!(validate_path(&dangerous_path, &workspace).is_err());
    }

    #[test]
    fn test_validate_path_relative() {
        let temp_dir = TempDir::new().unwrap();
        let workspace = temp_dir.path().to_path_buf();

        // Create parent directory for relative path
        let project_dir = workspace.join("project");
        fs::create_dir_all(&project_dir).unwrap();

        // Relative path should be resolved relative to workspace
        let relative_path = PathBuf::from("project/file.txt");
        assert!(validate_path(&relative_path, &workspace).is_ok());
    }

    #[test]
    fn test_is_dangerous_command() {
        assert!(is_dangerous_command("rm"));
        assert!(is_dangerous_command("rm -rf"));
        assert!(is_dangerous_command("sudo rm"));
        assert!(is_dangerous_command("format"));
        assert!(is_dangerous_command("dd if=/dev/zero"));
        assert!(is_dangerous_command("chmod 777"));
        assert!(is_dangerous_command("sudo su"));

        assert!(!is_dangerous_command("ls"));
        assert!(!is_dangerous_command("cat"));
        assert!(!is_dangerous_command("echo"));
        assert!(!is_dangerous_command("docker ps"));
        assert!(!is_dangerous_command("git clone"));
    }

    #[test]
    fn test_validate_command_empty() {
        assert!(validate_command("").is_err());
        assert!(validate_command("   ").is_err());
    }

    #[test]
    fn test_validate_command_dangerous() {
        assert!(validate_command("rm -rf /").is_err());
        assert!(validate_command("sudo rm").is_err());
        assert!(validate_command("format c:").is_err());
    }

    #[test]
    fn test_validate_command_safe() {
        assert!(validate_command("ls -la").is_ok());
        assert!(validate_command("docker ps").is_ok());
        assert!(validate_command("git clone https://example.com/repo.git").is_ok());
    }

    #[test]
    fn test_validate_command_injection_patterns() {
        assert!(validate_command("ls; rm -rf /").is_err());
        assert!(validate_command("ls | rm").is_err());
        assert!(validate_command("ls && sudo rm").is_err());
        assert!(validate_command("ls `rm`").is_err());
        assert!(validate_command("ls $(rm)").is_err());
    }

    #[test]
    fn test_validate_repo_url_http() {
        assert!(validate_repo_url("https://github.com/user/repo.git").is_ok());
        assert!(validate_repo_url("http://gitlab.com/user/repo.git").is_ok());
    }

    #[test]
    fn test_validate_repo_url_ssh() {
        assert!(validate_repo_url("git@github.com:user/repo.git").is_ok());
        assert!(validate_repo_url("ssh://git@gitlab.com/user/repo.git").is_ok());
    }

    #[test]
    fn test_validate_repo_url_invalid() {
        assert!(validate_repo_url("").is_err());
        assert!(validate_repo_url("invalid-url").is_err());
        assert!(validate_repo_url("file:///etc/passwd").is_err());
        assert!(validate_repo_url("git@invalid").is_err()); // Missing colon
    }

    #[test]
    fn test_validate_repo_url_dangerous_patterns() {
        assert!(validate_repo_url("https://example.com/../etc/passwd").is_err());
        assert!(validate_repo_url("git@example.com:///etc/passwd").is_err());
    }

    #[test]
    fn test_validate_repo_url_too_long() {
        let long_url = "https://example.com/".to_string() + &"a".repeat(2050);
        assert!(validate_repo_url(&long_url).is_err());
    }
}
