mod cli;
mod cmux;
mod config;
mod entries;
mod scanner;
mod ui;

use anyhow::{Context, Result};

fn main() -> Result<()> {
    match cli::parse() {
        cli::Mode::InitShell => {
            cli::print_zsh_init();
            return Ok(());
        }
        cli::Mode::Tui => {}
    }

    let config = config::Config::load()?;
    let client = cmux::CmuxClient::new().context("Failed to initialize cmux client")?;

    let workspaces = client
        .list_workspaces()
        .context("Failed to list cmux workspaces")?;
    let projects = scanner::scan(
        &config.scan_paths,
        config.scan_depth(),
        &config.project_markers(),
    );

    let entries = entries::build(workspaces, projects);

    if entries.is_empty() {
        eprintln!(
            "No workspaces or projects found. Check your config at ~/.config/tuner/config.toml"
        );
        return Ok(());
    }

    let action = ui::run(entries)?;

    match action {
        Some(ui::Action::SwitchWorkspace { id }) => {
            client
                .select_workspace(&id)
                .context("Failed to switch workspace")?;
        }
        Some(ui::Action::CreateWorkspace { path, name }) => {
            let (id, ref_) = client
                .create_workspace()
                .context("Failed to create workspace")?;
            client
                .rename_workspace(&ref_, &name)
                .context("Failed to rename workspace")?;
            client
                .send_keys(&ref_, &format!("cd {}\n", path.display()))
                .context("Failed to send cd command")?;
            client
                .select_workspace(&id)
                .context("Failed to switch to new workspace")?;
        }
        None => {
            // User cancelled — exit silently
        }
    }

    Ok(())
}
