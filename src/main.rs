use anyhow::Result;
use clap::{Parser, Subcommand};
use console::{Style, style};

use lets_conflict::{ConflictGenerator, ConflictTemplate, ConflictTemplate, Difficu};

#[derive(Parser)]
#[command(name = "lets-conflict")]
#[command(about = "A tool for experimenting with merge conflicts and practicing with Jujitsu 2", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List available conflict templates
    Templates {
        /// Show detailed template information
        #[arg(short, long)]
        detailed: bool,
    },
    /// Generate conflicts from a template
    Generate {
        /// Template name to use
        template_name: String,
        /// Output directory for conflicts
        #[arg(short, long, default_value = ".")]
        output: String,
    },
    /// Initialize a new Jujitsu repository for practice
    InitJj {
        /// Path to initialize
        path: Option<String>,
    },
    /// Create a practice scenario in a JJ repo
    Practice {
        /// Difficulty level (beginner, intermediate, advanced)
        #[arg(short, long, default_value = "beginner")]
        difficulty: String,
        /// Path to JJ repo (default: current directory)
        #[arg(short, long)]
        repo: Option<String>,
    },
    /// Show current conflicts in JJ repo
    ShowConflicts {
        /// Path to JJ repo (default: current directory)
        #[arg(short, long)]
        repo: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Templates { detailed } => {
            list_templates(detailed);
        }
        Commands::Generate {
            template_name,
            output,
        } => {
            generate_from_template(&template_name, &output)?;
        }
        Commands::InitJj { path } => {
            init_jj_repo(path)?;
        }
        Commands::Practice { difficulty, repo } => {
            create_practice_scenario(&difficulty, repo)?;
        }
        Commands::ShowConflicts { repo } => {
            show_conflicts(repo)?;
        }
    }

    Ok(())
}

fn print_header(title: &str) {
    let header = Style::new().bold().cyan();
    println!();
    println!("{}", header.apply_to(title));
    println!("{}", header.apply_to("=".repeat(title.len())));
    println!();
}

fn list_templates(detailed: bool) {
    print_header("Available Conflict Templates");

    let templates = ConflictTemplate::all();

    for template in templates {
        let name = Style::new().bold().green();
        let desc = Style::new().dim();
        let label = Style::new().bold().yellow();

        println!(
            "{} {}",
           
           
        
            "{} {
            "{} {}",
           
           
        
            label.apply_to("Template:"),
            name.apply_to(&template.name)
        );
        println!(
            "{} {}",
            label.apply_to("Description:"),
            desc.apply_to(&template.description)
        );
        println!(
            "{} {} conflict(s)",
            label.apply_to("Conflicts:"),
            template.conflicts.len()
        );

        if detailed {
            println!();
            let file_label = Style::new().bold().white();
            for (i, conflict) in template.conflicts.iter().enumerate() {
                println!(
                    "  {}. {} ({:?})",
                    i + 1,
                    file_label.apply_to(&conflict.file_path),
                    conflict.conflict_type
                );
            }
        }
        println!();
    }
}

fn generate_from_template(template_name: &str, output: &str) -> Result<()> {
    let template = ConflictTemplate::by_name(template_name)
        .ok_or_else(|| anyhow::anyhow!("Template '{}' not found", template_name))?;

    print_header(&format!("Generating: {}", template.name));

    let generator = ConflictGenerator::new(output)?;

    for conflict in &template.conflicts {
        println!(
            "
        "{}",
       ",
    
            style("Creating conflict in:").bold(),
            style(&conflict.file_path).cyan()
        );
        generator.write_conflict_to_file(conflict)?;
    }

    println!();
    println!(
        "{}",
        style("✓ Conflicts generated successfully!").bold().green()
    );
    println!(
        "{} {}",
        style("Check the files in:").bold(),
        style(output).cyan()
    );

    Ok(())
}

fn init_jj_repo(path: Option<String>) -> Result<()> {
    print_header("Initializing Jujitsu Repository");

    let repo_path = path.unwrap_or_else(|| ".".to_string());

    match JujitsuHelper::init(&repo_path) {
        Ok(_helper) => {
            println!(
                "{} {}",
                style("✓ JJ repository initialized at:").bold().green(),
                style(&repo_path).cyan()
            );
            println!();
            println!(
                "{} {}",
                style("Next steps:").bold().yellow(),
                "Use 'lets-conflict practice' to create conflict scenarios"
            );
            Ok(())
        }
        Err(e) => {
            println!(
                "{} {}",
                style("✗ Failed to initialize JJ repo:").bold().red(),
                style(&format!("{}", e)).red()
            );
            println!();
            println!(
        
       
    
                "{} {}",
                style("Hint:").bold().yellow(),
                "Make sure 'jj' is installed: https://github.com/jj-vcs/jj"
            );
            Err(e.into())
        }
    }
}

fn create_practice_scenario(difficulty: &str, repo: Option<String>) -> Result<()> {
    print_header(&format!(
        "Creating {} Practice Scenario",
        style(difficulty).cyan()
    ));

    let repo_path = repo.unwrap_or_else(|| ".".to_string());
    let helper = JujitsuHelper::new(&repo_path)?;

    let diff = match difficulty.to_lowercase().as_str() {
        "intermediate" => Difficulty::Intermediate,
        "advanced" => Difficulty::Advanced,
        _ => Difficulty::Beginner,
    };

    let generator = ConflictGenerator::new(&repo_path)?;
    let conflicts = generator.practice_scenario(diff)?;

    println!(
        "{} {} {}",
        style("Creating").bold(),
        style(conflicts.len()).cyan(),
        style("conflict(s)").bold()
    );

    // Create divergence for practice
    let (change1, _change2) = helper.create_divergence(&format!("practice-{}", difficulty))?;

    println!(
        "{} {}",
        style("Created change:").bold(),
        style(&change1).cyan()
    );

    // Write conflicts in first change
    for conflict in &conflicts {
        helper.edit_file(conflict.file_path.as_ref(), &conflict.to_markers())?;
    }
    helper.stage_all()?;

    // Edit description
    helper.describe_current(&format!("Practice scenario: {} - version A", difficulty))?;

    println!();
    println!("{}", style("✓ Practice scenario created!").bold().green());
    println!();
    println!(
        "{}",
        style("You now have diverged changes. Try resolving them!")
            .bold()
            .yellow()
    );
    println!();
    println!("Useful JJ commands:");
    println!("  jj log           - View the commit graph");
    println!("  jj diff          - Show changes");
    println!("  jj resolve       - Resolve conflicts interactively");
    println!("  jj new           - Create a new change");

    Ok(())
}

fn show_conflicts(repo: Option<String>) -> Result<()> {
    print_header("Current Conflicts");

    let repo_path = repo.unwrap_or_else(|| ".".to_string());
    let helper = JujitsuHelper::new(&repo_path)?;

    let conflicts = helper.show_conflicts()?;

    if conflicts.is_empty() {
        println!("{}", style("No conflicts found.").dim());
    } else {
        let count = Style::new().bold().cyan();
        println!("{} conflict(s) found:\n", count.apply_to(conflicts.len()));

        for conflict in conflicts {
            let path = Style::new().cyan();
            println!("  • {}", path.apply_to(conflict.path));
        }
    }

    Ok(())
}
