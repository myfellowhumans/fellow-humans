use fellow_humans::{
    OPENAI_DEFAULT_REWRITE_MODEL, ParamsInput, catalog_json, compose_prompt, list_presets,
    list_presets_with_catalog, load_catalog, resolve_params, resolve_params_with_catalog,
    rewrite_text_with_openai, schema_json,
};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn fixture_pack_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("reviewer-pack")
}

#[test]
fn public_api_compose_prompt_from_preset() {
    let resolved = resolve_params(ParamsInput {
        version: 1,
        preset: Some("mentor".to_string()),
        form: None,
        structure: BTreeMap::new(),
        tone: BTreeMap::new(),
        override_modules_dir: None,
    })
    .unwrap();

    assert_eq!(resolved.preset(), Some("mentor"));
    assert_eq!(resolved.form().as_str(), "conversation");
    assert_eq!(resolved.override_modules_dir(), None);
    assert_eq!(
        resolved.structure().get("pushback").map(String::as_str),
        Some("challenging")
    );

    let prompt = compose_prompt(&resolved).unwrap();
    assert!(prompt.contains("Anti-AI Hygiene"));
    assert!(prompt.contains("Have opinions"));
}

#[test]
fn public_api_merges_preset_overrides() {
    let resolved = resolve_params(ParamsInput {
        version: 1,
        preset: Some("mentor".to_string()),
        form: None,
        structure: BTreeMap::from([("pushback".to_string(), "agreeable".to_string())]),
        tone: BTreeMap::from([("register".to_string(), "formal".to_string())]),
        override_modules_dir: None,
    })
    .unwrap();

    assert_eq!(
        resolved.structure().get("pushback").map(String::as_str),
        Some("agreeable")
    );
    assert_eq!(
        resolved.tone().get("register").map(String::as_str),
        Some("formal")
    );
}

#[test]
fn public_api_lists_known_presets() {
    let listing = list_presets();
    assert!(listing.contains("Conversation presets:"));
    assert!(listing.contains("mentor"));
}

#[test]
fn public_api_loads_custom_pack_catalog() {
    let catalog = load_catalog(&[fixture_pack_dir()]).unwrap();
    let listing = list_presets_with_catalog(&catalog);
    assert!(listing.contains("reviewer"));

    let resolved = resolve_params_with_catalog(
        catalog,
        ParamsInput {
            version: 1,
            preset: Some("reviewer".to_string()),
            form: None,
            structure: BTreeMap::new(),
            tone: BTreeMap::new(),
            override_modules_dir: None,
        },
    )
    .unwrap();

    let prompt = compose_prompt(&resolved).unwrap();
    assert!(prompt.contains("Custom Pack: Skepticism"));
}

#[test]
fn public_api_exports_catalog_json() {
    let catalog = load_catalog(&[fixture_pack_dir()]).unwrap();
    let json = catalog_json(&catalog);

    assert_eq!(
        json["forms"]["conversation"]["presets"]["reviewer"]["description"],
        "Direct reviewer who pressure-tests weak claims."
    );
    assert!(json["forms"]["conversation"]["available_structure"]["skepticism"].is_object());
}

#[test]
fn public_api_exports_schema_json() {
    let catalog = load_catalog(&[fixture_pack_dir()]).unwrap();
    let json = schema_json(&catalog);

    assert_eq!(json["type"], "object");
    assert!(json["oneOf"].is_array());
    assert!(json.to_string().contains("skepticism"));
    assert!(json.to_string().contains("reviewer"));
}

#[test]
fn public_api_exposes_rewrite_helpers() {
    let _rewrite_fn = rewrite_text_with_openai;

    assert_eq!(OPENAI_DEFAULT_REWRITE_MODEL, "gpt-5.4");
}
