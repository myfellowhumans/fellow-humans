use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

fn cli_path() -> &'static str {
    env!("CARGO_BIN_EXE_fellow-humans")
}

fn temp_json_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "fellow-humans-cli-test-{}-{nanos}.json",
        std::process::id()
    ))
}

fn fixture_pack_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("reviewer-pack")
}

fn temp_pack_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "fellow-humans-pack-test-{}-{nanos}",
        std::process::id()
    ))
}

fn run_cli(args: &[&str]) -> Output {
    Command::new(cli_path()).args(args).output().unwrap()
}

fn run_cli_without_openai_key(args: &[&str]) -> Output {
    Command::new(cli_path())
        .args(args)
        .env_remove("OPENAI_API_KEY")
        .output()
        .unwrap()
}

fn run_cli_with_stdin(args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(cli_path())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();

    child.wait_with_output().unwrap()
}

#[test]
fn cli_list_shows_presets_and_usage() {
    let output = run_cli(&["--list"]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Essay presets:"));
    assert!(stdout.contains("Conversation presets:"));
    assert!(stdout.contains("Usage: fellow-humans"));
}

#[test]
fn cli_format_json_resolves_preset() {
    let output = run_cli(&["--format", "json", "{\"version\":1,\"preset\":\"mentor\"}"]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"preset\": \"mentor\""));
    assert!(stdout.contains("\"form\": \"conversation\""));
    assert!(stdout.contains("\"pushback\": \"challenging\""));
}

#[test]
fn cli_catalog_exports_grouped_forms() {
    let output = run_cli(&["catalog"]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"forms\""));
    assert!(stdout.contains("\"essay\""));
    assert!(stdout.contains("\"suggested_structure\""));
    assert!(stdout.contains("\"available_structure\""));
    assert!(stdout.contains("\"presets\""));
}

#[test]
fn cli_schema_exports_json_schema() {
    let output = run_cli(&["schema"]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"$schema\""));
    assert!(stdout.contains("\"oneOf\""));
    assert!(stdout.contains("\"version\""));
    assert!(stdout.contains("\"form\""));
}

#[test]
fn cli_reads_params_from_file() {
    let path = temp_json_path();
    fs::write(&path, "{\"version\":1,\"preset\":\"mentor\"}\n").unwrap();

    let output = run_cli(&[&format!("@{}", path.display())]);
    fs::remove_file(&path).unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("# Base: Anti-AI Hygiene"));
    assert!(stdout.contains("# Conversation: Anti-AI Hygiene"));
}

#[test]
fn cli_reads_params_from_stdin() {
    let output = run_cli_with_stdin(&["-"], "{\"version\":1,\"preset\":\"mentor\"}\n");
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("# Base: Anti-AI Hygiene"));
    assert!(stdout.contains("# Conversation: Anti-AI Hygiene"));
}

#[test]
fn cli_lists_pack_presets() {
    let pack = fixture_pack_dir();
    let output = run_cli(&["--pack", &pack.display().to_string(), "--list"]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("reviewer"));
}

#[test]
fn cli_resolves_custom_pack_axis_in_json() {
    let pack = fixture_pack_dir();
    let output = run_cli(&[
        "--pack",
        &pack.display().to_string(),
        "--format",
        "json",
        "{\"version\":1,\"form\":\"conversation\",\"structure\":{\"skepticism\":\"skeptical\"}}",
    ]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"skepticism\": \"skeptical\""));
}

#[test]
fn cli_catalog_includes_pack_axes_under_form() {
    let pack = fixture_pack_dir();
    let output = run_cli(&["catalog", "--pack", &pack.display().to_string()]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"conversation\""));
    assert!(stdout.contains("\"skepticism\""));
    assert!(stdout.contains("\"reviewer\""));
}

#[test]
fn cli_schema_includes_pack_axes_and_presets() {
    let pack = fixture_pack_dir();
    let output = run_cli(&["schema", "--pack", &pack.display().to_string()]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"skepticism\""));
    assert!(stdout.contains("\"reviewer\""));
}

#[test]
fn pack_init_scaffolds_a_valid_pack() {
    let path = temp_pack_dir();
    let output = run_cli(&["pack", "init", &path.display().to_string()]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Created pack scaffold"));
    assert!(path.join("fellow-humans-pack.toml").exists());
    assert!(path.join("structure/skepticism-skeptical.md").exists());

    let validate = run_cli(&["pack", "validate", &path.display().to_string()]);
    let validate_stdout = String::from_utf8(validate.stdout).unwrap();
    assert!(validate.status.success());
    assert!(validate_stdout.contains("Pack valid:"));

    fs::remove_dir_all(path).unwrap();
}

#[test]
fn pack_validate_accepts_fixture_pack() {
    let pack = fixture_pack_dir();
    let output = run_cli(&["pack", "validate", &pack.display().to_string()]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Pack valid:"));
    assert!(stdout.contains("Added presets: 1"));
    assert!(stdout.contains("Added structure axes: 1"));
}

#[test]
fn cli_reports_parse_errors_on_stderr() {
    let output = run_cli(&["{"]);
    assert!(!output.status.success());

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Error parsing params JSON"));
}

#[test]
fn rewrite_requires_input_or_stdin() {
    let output = run_cli_without_openai_key(&[
        "rewrite",
        "--params",
        "{\"version\":1,\"preset\":\"mentor\"}",
    ]);
    assert!(!output.status.success());

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Specify one of --input <path> or --stdin."));
}

#[test]
fn rewrite_requires_provider_before_api_key() {
    let path = temp_json_path();
    fs::write(&path, "Original file body.\n").unwrap();

    let output = run_cli_without_openai_key(&[
        "rewrite",
        "--params",
        "{\"version\":1,\"preset\":\"mentor\"}",
        "--input",
        &path.display().to_string(),
    ]);
    fs::remove_file(&path).unwrap();

    assert!(!output.status.success());

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("No rewrite provider selected."));
}

#[test]
fn rewrite_requires_api_key_before_network() {
    let path = temp_json_path();
    fs::write(&path, "Original file body.\n").unwrap();

    let output = run_cli_without_openai_key(&[
        "rewrite",
        "--provider",
        "openai",
        "--params",
        "{\"version\":1,\"preset\":\"mentor\"}",
        "--input",
        &path.display().to_string(),
    ]);
    fs::remove_file(&path).unwrap();

    assert!(!output.status.success());

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Set OPENAI_API_KEY or pass --api-key."));
}
