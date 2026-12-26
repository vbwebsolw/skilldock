use skilldock_core::{discover, AgentId, InstallScope};
use std::{env, path::PathBuf, process};

fn print_help() {
    println!("SkillDock — universal AI skills manager");
    println!();
    println!("USAGE:");
    println!("    skilldock <COMMAND>");
    println!();
    println!("COMMANDS:");
    println!("    version    Show version");
    println!("    status     Show supported agent identifiers");
    println!("    discover   Read-only discovery of skills for an agent");
    println!("    help       Show this help");
    println!();
    println!("DISCOVER:");
    println!("    skilldock discover <agent> [--scope user|project] [--project-root PATH]");
    println!("    Agents: claude-code, codex, gemini-cli, cursor, opencode");
    println!("    Project scope requires an explicit --project-root.");
    println!();
    println!("Discovery reads bounded skill metadata only. It never runs skill scripts");
    println!("and never modifies agent directories.");
}

fn run_discover(args: &[String]) -> Result<(), String> {
    let agent_name = args
        .first()
        .ok_or_else(|| "discover requires an agent identifier".to_string())?;
    let agent = AgentId::from_str(agent_name)
        .ok_or_else(|| format!("unsupported agent: {agent_name}"))?;

    let mut scope = InstallScope::User;
    let mut project_root: Option<PathBuf> = None;
    let mut index = 1;

    while index < args.len() {
        match args[index].as_str() {
            "--scope" => {
                index += 1;
                let value = args.get(index).ok_or("--scope requires user or project")?;
                scope = match value.as_str() {
                    "user" => InstallScope::User,
                    "project" => InstallScope::Project,
                    _ => return Err(format!("invalid scope: {value}; use user or project")),
                };
            }
            "--project-root" => {
                index += 1;
                let value = args.get(index).ok_or("--project-root requires a path")?;
                project_root = Some(PathBuf::from(value));
            }
            other => return Err(format!("unknown discover option: {other}")),
        }
        index += 1;
    }

    if scope == InstallScope::Project && project_root.is_none() {
        return Err("project scope requires --project-root PATH".into());
    }

    let report = discover(agent, scope, project_root.as_deref())
        .map_err(|error| error.to_string())?;

    let scope_label = match scope {
        InstallScope::User => "user",
        InstallScope::Project => "project",
    };
    println!("Agent: {}", agent.as_str());
    println!("Scope: {scope_label}");
    println!("Roots checked: {}", report.roots_checked.len());
    for root in &report.roots_checked {
        println!("  root: {}", root.display());
    }
    println!("Skills found: {}", report.skills.len());

    for skill in &report.skills {
        println!();
        println!("- {}", skill.metadata.name);
        if let Some(description) = &skill.metadata.description {
            println!("  description: {description}");
        }
        println!("  path: {}", skill.manifest_path.display());
        if skill.legacy_markdown {
            println!("  format: OpenCode root-level Markdown");
        }
    }

    if !report.warnings.is_empty() {
        println!();
        println!("Warnings: {}", report.warnings.len());
        for warning in &report.warnings {
            eprintln!("  {}: {}", warning.path.display(), warning.message);
        }
    }

    println!();
    println!("Read-only operation complete; no files were changed and no scripts were run.");
    Ok(())
}

fn main() {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "help".to_string());

    match command.as_str() {
        "version" | "--version" | "-V" => {
            println!("skilldock {}", env!("CARGO_PKG_VERSION"))
        }
        "status" => {
            println!("SkillDock foundation status");
            println!("Agent targets:");
            for agent in AgentId::ALL {
                println!("  - {}", agent.as_str());
            }
            println!("Read-only discovery is available; installation is not implemented.");
        }
        "discover" => {
            if let Err(error) = run_discover(&args.collect::<Vec<_>>()) {
                eprintln!("Error: {error}");
                process::exit(2);
            }
        }
        "help" | "--help" | "-h" => print_help(),
        other => {
            eprintln!("Unknown command: {other}");
            print_help();
            process::exit(2);
        }
    }
}
