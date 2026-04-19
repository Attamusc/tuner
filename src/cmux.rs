use anyhow::{Context, Result, bail};
use std::path::PathBuf;
use std::process::Command;

#[allow(dead_code)]
pub struct Workspace {
    pub id: String,
    pub ref_: String,
    pub title: String,
    pub selected: bool,
    pub is_current: bool,
}

pub struct CmuxClient {
    socket_path: PathBuf,
    caller_workspace_ref: Option<String>,
}

impl CmuxClient {
    pub fn new() -> Result<Self> {
        let socket_path = std::env::var("CMUX_SOCKET_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("/tmp/cmux.sock"));

        if !socket_path.exists() {
            bail!(
                "cmux socket not found at {}. Is cmux running? \
                 Tuner must be run inside a cmux terminal.",
                socket_path.display()
            );
        }

        let caller_workspace_ref = std::env::var("CMUX_WORKSPACE_ID").ok();

        Ok(Self {
            socket_path,
            caller_workspace_ref,
        })
    }

    fn cmux_cmd(&self) -> Command {
        let mut cmd = Command::new("cmux");
        cmd.arg("--socket").arg(&self.socket_path);
        cmd
    }

    fn run(&self, args: &[&str]) -> Result<String> {
        let output = self
            .cmux_cmd()
            .args(args)
            .output()
            .context("Failed to run cmux CLI")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("cmux {} failed: {}", args.join(" "), stderr.trim());
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    pub fn list_workspaces(&self) -> Result<Vec<Workspace>> {
        let output = self.run(&["list-workspaces"])?;
        let mut workspaces = Vec::new();

        for line in output.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            let selected = trimmed.starts_with('*');
            let rest = trimmed.trim_start_matches('*').trim();

            // Format: "workspace:N  Title  [selected]?"
            let ref_ = rest.split_whitespace().next().unwrap_or("").to_string();

            if !ref_.starts_with("workspace:") {
                continue;
            }

            // Title is everything after the ref, minus trailing [selected]
            let after_ref = rest[ref_.len()..].trim();
            let title = after_ref.trim_end_matches("[selected]").trim().to_string();

            let is_current = self
                .caller_workspace_ref
                .as_deref()
                .map(|cr| cr == ref_)
                .unwrap_or(false);

            workspaces.push(Workspace {
                id: ref_.clone(),
                ref_,
                title,
                selected,
                is_current,
            });
        }

        Ok(workspaces)
    }

    pub fn select_workspace(&self, id: &str) -> Result<()> {
        self.run(&["select-workspace", "--workspace", id])?;
        Ok(())
    }

    pub fn create_workspace(&self) -> Result<(String, String)> {
        let output = self.run(&["new-workspace"])?;
        // Output is "OK <uuid>" — strip the prefix to get the workspace id.
        let id = output
            .trim()
            .strip_prefix("OK ")
            .unwrap_or(output.trim())
            .to_string();
        Ok((id.clone(), id))
    }

    pub fn rename_workspace(&self, ref_: &str, title: &str) -> Result<()> {
        self.run(&["rename-workspace", "--workspace", ref_, "--", title])?;
        Ok(())
    }

    pub fn send_keys(&self, ref_: &str, text: &str) -> Result<()> {
        self.run(&["send", "--workspace", ref_, "--", text])?;
        Ok(())
    }
}
