use skilldock_core::{discover, inspect_skill, AgentId, FindingSeverity, InstallScope};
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
    println!("    inspect    Validate and statically scan a skill directory");
    println!("    help       Show this help");
    println!();
    println!("DISCOVER:");
    println!("    skilldock discover <agent> [--scope user|project] [--project-root PATH]");
    println!("INSPECT:");
    println!("    skilldock inspect <SKILL_DIRECTORY>");
    println!();
    println!("Inspection treats all package content as untrusted data. It never runs scripts");
    println!("and never modifies the inspected directory.");
}

fn run_discover(args: &[String]) -> Result<(), String> {
    let agent_name = args
        .first()
        .ok_or_else(|| "discover requires an agent identifier".to_string())?;
    let agent =
        AgentId::from_str(agent_name).ok_or_else(|| format!("unsupported agent: {agent_name}"))?;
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

    let report =
        discover(agent, scope, project_root.as_deref()).map_err(|error| error.to_string())?;
    println!("Agent: {}", agent.as_str());
    println!(
        "Scope: {}",
        if scope == InstallScope::User {
            "user"
        } else {
            "project"
        }
    );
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

fn run_inspect(args: &[String]) -> Result<(), String> {
    let path = args
        .first()
        .ok_or_else(|| "inspect requires a skill directory path".to_string())?;
    if args.len() != 1 {
        return Err("inspect accepts exactly one skill directory path".into());
    }
    let report = inspect_skill(&PathBuf::from(path)).map_err(|error| error.to_string())?;
    println!("Skill: {}", report.manifest.name);
    println!("Description: {}", report.manifest.description);
    println!("Directory: {}", report.root.display());
    println!("Files scanned: {}", report.scan.files_scanned);
    println!("Bytes scanned: {}", report.scan.bytes_scanned);
    println!("Security findings: {}", report.scan.findings.len());
    for finding in &report.scan.findings {
        let severity = match finding.severity {
            FindingSeverity::High => "HIGH",
            FindingSeverity::Medium => "MEDIUM",
        };
        println!(
            "  [{severity}] {}:{} — {} ({})",
            finding.path.display(),
            finding.line,
            finding.message,
            finding.rule
        );
    }
    if !report.scan.warnings.is_empty() {
        println!("Warnings: {}", report.scan.warnings.len());
        for warning in &report.scan.warnings {
            println!("  - {warning}");
        }
    }
    println!();
    println!("Inspection complete. Findings are advisory; no scripts were executed and no files were changed.");
    Ok(())
}

fn main() {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "help".to_string());
    match command.as_str() {
        "version" | "--version" | "-V" => println!("skilldock {}", env!("CARGO_PKG_VERSION")),
        "status" => {
            println!("SkillDock foundation status");
            println!("Agent targets:");
            for agent in AgentId::ALL {
                println!("  - {}", agent.as_str());
            }
            println!(
                "Read-only discovery, manifest validation, and static scanning are available."
            );
            println!("Import installation and desktop application are not implemented yet.");
        }
        "discover" => {
            if let Err(error) = run_discover(&args.collect::<Vec<_>>()) {
                eprintln!("Error: {error}");
                process::exit(2);
            }
        }
        "inspect" => {
            if let Err(error) = run_inspect(&args.collect::<Vec<_>>()) {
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
