use skilldock_core::AgentId;

fn print_help() {
    println!("SkillDock — universal AI skills manager");
    println!();
    println!("USAGE:");
    println!("    skilldock <COMMAND>");
    println!();
    println!("COMMANDS:");
    println!("    version    Show version");
    println!("    status     Show supported agent identifiers");
    println!("    help       Show this help");
    println!();
    println!("No files are changed by these diagnostic commands.");
}

fn main() {
    let command = std::env::args().nth(1).unwrap_or_else(|| "help".to_string());

    match command.as_str() {
        "version" | "--version" | "-V" => println!("skilldock {}", env!("CARGO_PKG_VERSION")),
        "status" => {
            println!("SkillDock foundation status");
            println!("Agent targets:");
            for agent in AgentId::ALL {
                println!("  - {}", agent.as_str());
            }
            println!("Integrations are not yet activated; no filesystem changes were made.");
        }
        "help" | "--help" | "-h" => print_help(),
        other => {
            eprintln!("Unknown command: {other}");
            print_help();
            std::process::exit(2);
        }
    }
}
