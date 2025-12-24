use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::process::{Command, Stdio};

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandRequest {
    pub command: String,
    pub args: Vec<String>,
    pub process_id: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandResponse {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}

pub struct CommandExecutor;

impl CommandExecutor {
    pub async fn execute(request: &CommandRequest) -> CommandResponse {
        let mut cmd = Command::new(&request.command);
        cmd.args(&request.args);
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        if let Some(pid) = request.process_id {
            if let Err(e) = Self::set_process_identity(&mut cmd, pid) {
                return CommandResponse {
                    success: false,
                    stdout: String::new(),
                    stderr: String::new(),
                    exit_code: None,
                    error: Some(format!("Failed to set process identity: {}", e)),
                };
            }
        }

        match cmd.output() {
            Ok(output) => CommandResponse {
                success: output.status.success(),
                stdout: String::from_utf8_lossy(&output.stdout).to_string(),
                stderr: String::from_utf8_lossy(&output.stderr).to_string(),
                exit_code: output.status.code(),
                error: None,
            },
            Err(e) => CommandResponse {
                success: false,
                stdout: String::new(),
                stderr: String::new(),
                exit_code: None,
                error: Some(format!("Failed to execute command: {}", e)),
            },
        }
    }

    #[cfg(unix)]
    fn set_process_identity(cmd: &mut Command, pid: u32) -> Result<()> {
        unsafe {
            use std::os::unix::process::CommandExt;
            cmd.pre_exec(move || {
                let target_uid = ProcessInfo::get_uid(pid)?;
                let target_gid = ProcessInfo::get_gid(pid)?;
                
                let gid: libc::gid_t = target_gid as libc::gid_t;
                let uid: libc::uid_t = target_uid as libc::uid_t;
                
                if libc::setgid(gid) != 0 {
                    anyhow::bail!("Failed to setgid: {}", std::io::Error::last_os_error());
                }
                if libc::setuid(uid) != 0 {
                    anyhow::bail!("Failed to setuid: {}", std::io::Error::last_os_error());
                }
                
                Ok(())
            });
        }
        Ok(())
    }

    #[cfg(not(unix))]
    fn set_process_identity(_cmd: &mut Command, _pid: u32) -> Result<()> {
        anyhow::bail!("Process identity switching is only supported on Unix systems")
    }
}

struct ProcessInfo;

impl ProcessInfo {
    fn get_uid(pid: u32) -> Result<u32> {
        let status_path = format!("/proc/{}/status", pid);
        let content = std::fs::read_to_string(&status_path)?;
        for line in content.lines() {
            if line.starts_with("Uid:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    return Ok(parts[1].parse()?);
                }
            }
        }
        anyhow::bail!("Could not find Uid in /proc/{}/status", pid)
    }

    fn get_gid(pid: u32) -> Result<u32> {
        let status_path = format!("/proc/{}/status", pid);
        let content = std::fs::read_to_string(&status_path)?;
        for line in content.lines() {
            if line.starts_with("Gid:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    return Ok(parts[1].parse()?);
                }
            }
        }
        anyhow::bail!("Could not find Gid in /proc/{}/status", pid)
    }
}

