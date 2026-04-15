use clap::{Args, Parser, Subcommand, ValueEnum};
use fellow_humans::{
    Catalog, Form, OPENAI_DEFAULT_REWRITE_MODEL, ParamsInput, catalog_json, compose_prompt,
    list_presets, list_presets_with_catalog, load_catalog, resolve_params,
    resolve_params_with_catalog, resolved_config_json, rewrite_text_with_openai, schema_json,
};
use std::fs;
use std::io::Read;
use std::path::Path;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "fellow-humans")]
#[command(about = "Compose writing prompts and rewrite files with modular voice settings")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    #[command(flatten)]
    compose: ComposeArgs,
}

#[derive(Subcommand)]
enum Command {
    /// Export the merged catalog of forms, axes, and presets
    Catalog(CatalogArgs),
    /// Export JSON Schema for params files
    Schema(SchemaArgs),
    /// Rewrite an existing file or stdin using the selected voice parameters
    Rewrite(RewriteArgs),
    /// Create or validate custom voice packs
    Pack {
        #[command(subcommand)]
        command: PackCommand,
    },
}

#[derive(Subcommand)]
enum PackCommand {
    /// Scaffold a new voice pack
    Init(PackInitArgs),
    /// Validate a voice pack against the built-in catalog
    Validate(PackValidateArgs),
}

#[derive(Args)]
struct PackInitArgs {
    /// Directory to create for the pack
    #[arg(value_name = "PATH")]
    path: PathBuf,
}

#[derive(Args)]
struct PackValidateArgs {
    /// Pack directory or fellow-humans-pack.toml manifest file
    #[arg(value_name = "PATH")]
    path: PathBuf,
}

#[derive(Args, Default)]
struct ComposeArgs {
    /// List available presets
    #[arg(long)]
    list: bool,

    /// Output format: prompt or json
    #[arg(long, value_enum, default_value_t = OutputFormat::Prompt)]
    format: OutputFormat,

    /// Load a custom voice pack directory or manifest file
    #[arg(long, value_name = "PATH")]
    pack: Vec<PathBuf>,

    /// Versioned JSON params as an inline string, @file path, or -
    #[arg(value_name = "PARAMS")]
    params: Option<String>,
}

#[derive(Args)]
struct CatalogArgs {
    /// Output format: json
    #[arg(long, value_enum, default_value_t = CatalogFormat::Json)]
    format: CatalogFormat,

    /// Load a custom voice pack directory or manifest file
    #[arg(long, value_name = "PATH")]
    pack: Vec<PathBuf>,
}

#[derive(Args)]
struct SchemaArgs {
    /// Load a custom voice pack directory or manifest file
    #[arg(long, value_name = "PATH")]
    pack: Vec<PathBuf>,
}

#[derive(Args)]
struct RewriteArgs {
    /// Versioned JSON params as an inline string, @file path, or -
    #[arg(long, value_name = "PARAMS")]
    params: String,

    /// Input file to rewrite
    #[arg(long, value_name = "PATH", conflicts_with = "stdin")]
    input: Option<PathBuf>,

    /// Read file contents from stdin
    #[arg(long)]
    stdin: bool,

    /// Original path metadata when using --stdin
    #[arg(long, value_name = "PATH", requires = "stdin")]
    path: Option<PathBuf>,

    /// Additional rewrite instruction
    #[arg(long)]
    instruction: Option<String>,

    /// Load a custom voice pack directory or manifest file
    #[arg(long, value_name = "PATH")]
    pack: Vec<PathBuf>,

    /// Built-in rewrite provider to use
    #[arg(long, value_enum)]
    provider: Option<RewriteProvider>,

    /// Model used for rewriting with --provider openai
    #[arg(long, default_value = OPENAI_DEFAULT_REWRITE_MODEL)]
    model: String,

    /// API key used with --provider openai. Defaults to OPENAI_API_KEY.
    #[arg(long, env = "OPENAI_API_KEY", hide_env_values = true)]
    api_key: Option<String>,

    /// Write rewritten contents to this path instead of stdout
    #[arg(long, value_name = "PATH", conflicts_with = "write")]
    output: Option<PathBuf>,

    /// Overwrite the input file in place
    #[arg(long, requires = "input", conflicts_with = "output")]
    write: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
enum OutputFormat {
    #[default]
    Prompt,
    Json,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
enum CatalogFormat {
    #[default]
    Json,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
enum RewriteProvider {
    Openai,
}

fn read_stdin_text(label: &str) -> Result<String, String> {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|e| format!("Error reading {label} from stdin: {e}"))?;
    Ok(input)
}

fn load_text_spec(spec: &str, label: &str) -> Result<String, String> {
    if spec == "-" {
        read_stdin_text(label)
    } else if let Some(path) = spec.strip_prefix('@') {
        std::fs::read_to_string(path).map_err(|e| format!("Error reading {label} file {path}: {e}"))
    } else {
        Ok(spec.to_string())
    }
}

fn load_params_input(spec: &str) -> Result<ParamsInput, String> {
    let raw = load_text_spec(spec, "params")?;
    serde_json::from_str(&raw).map_err(|e| format!("Error parsing params JSON: {e}"))
}

fn write_output(path: &PathBuf, text: &str, label: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("Error writing {label} {}: {e}", path.display()))
}

fn ensure_empty_or_missing_dir(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    if !path.is_dir() {
        return Err(format!(
            "Pack init target exists and is not a directory: {}",
            path.display()
        ));
    }
    let mut entries = fs::read_dir(path)
        .map_err(|e| format!("Error reading pack init target {}: {e}", path.display()))?;
    if entries.next().is_some() {
        return Err(format!(
            "Pack init target must be empty: {}",
            path.display()
        ));
    }
    Ok(())
}

fn slugify_pack_id(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("my-pack");
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in name.chars() {
        let lowered = ch.to_ascii_lowercase();
        if lowered.is_ascii_alphanumeric() {
            slug.push(lowered);
            prev_dash = false;
        } else if !prev_dash {
            slug.push('-');
            prev_dash = true;
        }
    }
    let trimmed = slug.trim_matches('-');
    if trimmed.is_empty() {
        "my-pack".to_string()
    } else {
        trimmed.to_string()
    }
}

fn scaffold_pack_manifest(pack_id: &str) -> String {
    format!(
        r#"schema_version = 1

[[axis]]
id = "skepticism"
group = "structure"
applies_to = ["conversation"]
description = "How aggressively the voice pressure-tests claims."

[[axis.option]]
id = "mild-skeptical"
module = "structure/skepticism-mild-skeptical.md"

[[axis.option]]
id = "skeptical"
module = "structure/skepticism-skeptical.md"

[[preset]]
id = "{pack_id}-reviewer"
description = "Direct reviewer who pressure-tests weak claims."
form = "conversation"

[preset.structure]
directness = "direct"
skepticism = "skeptical"
verbosity = "mild-terse"

[preset.tone]
register = "casual"
mode = "cerebral"
"#
    )
}

fn run_pack_init(cli: PackInitArgs) {
    ensure_empty_or_missing_dir(&cli.path).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });

    let pack_id = slugify_pack_id(&cli.path);
    fs::create_dir_all(cli.path.join("structure")).unwrap_or_else(|e| {
        eprintln!(
            "Error creating pack directory {}: {e}",
            cli.path.join("structure").display()
        );
        std::process::exit(1);
    });

    let manifest_path = cli.path.join("fellow-humans-pack.toml");
    fs::write(&manifest_path, scaffold_pack_manifest(&pack_id)).unwrap_or_else(|e| {
        eprintln!(
            "Error writing pack manifest {}: {e}",
            manifest_path.display()
        );
        std::process::exit(1);
    });

    let mild_module = cli.path.join("structure/skepticism-mild-skeptical.md");
    fs::write(
        &mild_module,
        "# Custom Pack: Skepticism\n\nGently challenge weak claims before accepting them.\n",
    )
    .unwrap_or_else(|e| {
        eprintln!("Error writing pack module {}: {e}", mild_module.display());
        std::process::exit(1);
    });

    let strong_module = cli.path.join("structure/skepticism-skeptical.md");
    fs::write(
        &strong_module,
        "# Custom Pack: Skepticism\n\nChallenge weak claims directly. Ask for evidence, expose leaps, and do not pretend uncertainty is resolved when it is not.\n",
    )
    .unwrap_or_else(|e| {
        eprintln!("Error writing pack module {}: {e}", strong_module.display());
        std::process::exit(1);
    });

    println!("Created pack scaffold at {}", cli.path.display());
    println!("Next steps:");
    println!("  1. Edit {}", manifest_path.display());
    println!(
        "  2. Adjust the sample modules under {}",
        cli.path.join("structure").display()
    );
    println!(
        "  3. Run: fellow-humans pack validate {}",
        cli.path.display()
    );
}

fn added_axis_count(catalog: &Catalog, builtins: &Catalog, form: Form, tone: bool) -> usize {
    if tone {
        catalog
            .tone_axis_count()
            .saturating_sub(builtins.tone_axis_count())
    } else {
        catalog
            .structure_axes(form)
            .len()
            .saturating_sub(builtins.structure_axes(form).len())
    }
}

fn run_pack_validate(cli: PackValidateArgs) {
    let builtins = Catalog::builtin();
    let catalog = load_catalog(std::slice::from_ref(&cli.path)).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });

    let added_presets = catalog
        .presets()
        .len()
        .saturating_sub(builtins.presets().len());
    let added_structure_axes: usize = [
        Form::Essay,
        Form::Fiction,
        Form::Poetry,
        Form::News,
        Form::Conversation,
    ]
    .iter()
    .map(|form| added_axis_count(&catalog, &builtins, *form, false))
    .sum();
    let added_tone_axes = added_axis_count(&catalog, &builtins, Form::Essay, true);

    println!("Pack valid: {}", cli.path.display());
    println!("Added presets: {added_presets}");
    println!("Added structure axes: {added_structure_axes}");
    println!("Added tone axes: {added_tone_axes}");
}

fn run_compose_mode(cli: ComposeArgs) {
    let catalog = if cli.pack.is_empty() {
        None
    } else {
        Some(load_catalog(&cli.pack).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        }))
    };

    if cli.list {
        if let Some(catalog) = &catalog {
            print!("{}", list_presets_with_catalog(catalog));
        } else {
            print!("{}", list_presets());
        }
        println!("Usage: fellow-humans '{{\"version\":1,\"preset\":\"hemingway\"}}'");
        println!("       fellow-humans @params.json");
        println!("       fellow-humans --pack ./my-pack --list");
        println!("       fellow-humans --format json '{{...}}'");
        println!(
            "       fellow-humans rewrite --provider openai --params @voice.json --input draft.md --write"
        );
        return;
    }

    let params_spec = cli.params.as_deref().unwrap_or_else(|| {
        eprintln!("Specify <json|@file|->. Use --list to see presets.");
        std::process::exit(1);
    });

    let params = load_params_input(params_spec).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });

    let resolved = if let Some(catalog) = catalog {
        resolve_params_with_catalog(catalog, params)
    } else {
        resolve_params(params)
    }
    .unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });

    match cli.format {
        OutputFormat::Json => {
            match serde_json::to_string_pretty(&resolved_config_json(&resolved)) {
                Ok(text) => println!("{text}"),
                Err(e) => {
                    eprintln!("Error serializing config: {e}");
                    std::process::exit(1);
                }
            }
        }
        OutputFormat::Prompt => match compose_prompt(&resolved) {
            Ok(prompt) => print!("{prompt}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
    }
}

fn run_catalog_mode(cli: CatalogArgs) {
    let catalog = if cli.pack.is_empty() {
        Catalog::builtin()
    } else {
        load_catalog(&cli.pack).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        })
    };

    match cli.format {
        CatalogFormat::Json => match serde_json::to_string_pretty(&catalog_json(&catalog)) {
            Ok(text) => println!("{text}"),
            Err(e) => {
                eprintln!("Error serializing catalog: {e}");
                std::process::exit(1);
            }
        },
    }
}

fn run_schema_mode(cli: SchemaArgs) {
    let catalog = if cli.pack.is_empty() {
        Catalog::builtin()
    } else {
        load_catalog(&cli.pack).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        })
    };

    match serde_json::to_string_pretty(&schema_json(&catalog)) {
        Ok(text) => println!("{text}"),
        Err(e) => {
            eprintln!("Error serializing schema: {e}");
            std::process::exit(1);
        }
    }
}

fn run_rewrite_mode(cli: RewriteArgs) {
    let catalog = if cli.pack.is_empty() {
        None
    } else {
        Some(load_catalog(&cli.pack).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        }))
    };

    let params = load_params_input(&cli.params).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });

    let resolved = if let Some(catalog) = catalog {
        resolve_params_with_catalog(catalog, params)
    } else {
        resolve_params(params)
    }
    .unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });

    let (source_text, source_path, input_path) = match (&cli.input, cli.stdin) {
        (Some(path), false) => {
            let source_text = std::fs::read_to_string(path).unwrap_or_else(|e| {
                eprintln!("Error reading rewrite input file {}: {e}", path.display());
                std::process::exit(1);
            });
            (
                source_text,
                Some(path.display().to_string()),
                Some(path.clone()),
            )
        }
        (None, true) => {
            let source_text = read_stdin_text("rewrite input").unwrap_or_else(|e| {
                eprintln!("{e}");
                std::process::exit(1);
            });
            let source_path = cli.path.as_ref().map(|path| path.display().to_string());
            (source_text, source_path, None)
        }
        (Some(_), true) => {
            eprintln!("Specify exactly one of --input or --stdin.");
            std::process::exit(1);
        }
        (None, false) => {
            eprintln!("Specify one of --input <path> or --stdin.");
            std::process::exit(1);
        }
    };

    let rewritten = match cli.provider {
        Some(RewriteProvider::Openai) => {
            let api_key = cli.api_key.as_deref().unwrap_or_else(|| {
                eprintln!("Set OPENAI_API_KEY or pass --api-key.");
                std::process::exit(1);
            });

            rewrite_text_with_openai(
                api_key,
                &cli.model,
                &resolved,
                &source_text,
                source_path.as_deref(),
                cli.instruction.as_deref(),
            )
            .unwrap_or_else(|e| {
                eprintln!("{e}");
                std::process::exit(1);
            })
        }
        None => {
            eprintln!(
                "No rewrite provider selected. The default workflow is to emit the prompt and use it with your preferred model. To use the built-in OpenAI integration, pass --provider openai."
            );
            std::process::exit(1);
        }
    };

    if cli.write {
        let path = input_path.as_ref().unwrap_or_else(|| {
            eprintln!("--write requires --input.");
            std::process::exit(1);
        });
        write_output(path, &rewritten, "rewrite output").unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        });
        return;
    }

    if let Some(path) = cli.output.as_ref() {
        write_output(path, &rewritten, "rewrite output").unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        });
        return;
    }

    print!("{rewritten}");
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Some(Command::Catalog(catalog_cli)) => run_catalog_mode(catalog_cli),
        Some(Command::Schema(schema_cli)) => run_schema_mode(schema_cli),
        Some(Command::Rewrite(rewrite_cli)) => run_rewrite_mode(rewrite_cli),
        Some(Command::Pack {
            command: PackCommand::Init(pack_cli),
        }) => run_pack_init(pack_cli),
        Some(Command::Pack {
            command: PackCommand::Validate(pack_cli),
        }) => run_pack_validate(pack_cli),
        None => run_compose_mode(cli.compose),
    }
}
