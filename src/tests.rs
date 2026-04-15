use crate::composer::{compose_prompt_embedded, compose_prompt_with_override_dir};
use crate::params::validate_dimension_map;
use crate::{
    Catalog, Form, ParamsInput, ResolvedConfig, compose_prompt, list_presets_with_catalog,
    load_catalog, resolve_params, resolve_params_with_catalog, resolved_config_json,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn modules_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("prompt/modules")
}

fn fixture_pack_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("reviewer-pack")
}

fn temp_override_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "fellow-humans-override-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn axis_names(catalog: &Catalog, form: Form) -> Vec<String> {
    catalog
        .structure_axes(form)
        .iter()
        .map(|axis| axis.id().to_string())
        .collect()
}

#[test]
fn base_md_exists() {
    let dir = modules_dir();
    assert!(
        dir.join("base.md").exists(),
        "base.md not found at {}",
        dir.display()
    );
}

#[test]
fn built_in_module_files_exist() {
    let dir = modules_dir();
    let catalog = Catalog::builtin();

    assert!(dir.join(catalog.base_module().logical_path()).exists());

    for form in [
        Form::Essay,
        Form::Fiction,
        Form::Poetry,
        Form::News,
        Form::Conversation,
    ] {
        if let Some(module) = catalog.form_base_module(form) {
            assert!(
                dir.join(module.logical_path()).exists(),
                "Missing form base module: {}",
                module.logical_path()
            );
        }

        for axis in catalog.structure_axes(form) {
            for option in axis.options() {
                assert!(
                    dir.join(option.module().logical_path()).exists(),
                    "Missing structure module: {}",
                    option.module().logical_path()
                );
            }
        }

        for axis in catalog.tone_axes(form) {
            for option in axis.options() {
                assert!(
                    dir.join(option.module().logical_path()).exists(),
                    "Missing tone module: {}",
                    option.module().logical_path()
                );
            }
        }
    }
}

#[test]
fn built_in_presets_are_valid_and_unique() {
    let catalog = Catalog::builtin();
    let mut names = Vec::new();

    for preset in catalog.presets() {
        names.push(preset.name().to_string());

        for (axis_id, value) in preset.structure() {
            let axis = catalog
                .structure_axes(preset.form())
                .iter()
                .find(|axis| axis.id() == axis_id)
                .unwrap();
            assert!(axis.allows_value(value));
        }

        for (axis_id, value) in preset.tone() {
            let axis = catalog.tone_axis(preset.form(), axis_id).unwrap();
            assert!(axis.allows_value(value));
        }
    }

    names.sort();
    let before = names.len();
    names.dedup();
    assert_eq!(before, names.len(), "Duplicate preset names found");
}

#[test]
fn all_presets_compose_successfully_with_full_override_dir() {
    let dir = modules_dir();
    for preset in Catalog::builtin().presets() {
        let resolved = resolve_params(ParamsInput {
            version: 1,
            preset: Some(preset.name().to_string()),
            form: None,
            structure: BTreeMap::new(),
            tone: BTreeMap::new(),
            override_modules_dir: None,
        })
        .unwrap();
        let prompt = compose_prompt_with_override_dir(&dir, &resolved).unwrap();
        assert!(prompt.contains("Anti-AI Hygiene"));
        assert!(prompt.len() > 500);
    }
}

#[test]
fn all_presets_compose_successfully_embedded() {
    for preset in Catalog::builtin().presets() {
        let resolved = resolve_params(ParamsInput {
            version: 1,
            preset: Some(preset.name().to_string()),
            form: None,
            structure: BTreeMap::new(),
            tone: BTreeMap::new(),
            override_modules_dir: None,
        })
        .unwrap();
        let prompt = compose_prompt(&resolved).unwrap();
        assert!(prompt.contains("Anti-AI Hygiene"));
    }
}

#[test]
fn embedded_matches_full_override_dir() {
    let dir = modules_dir();
    for preset in Catalog::builtin().presets() {
        let resolved = resolve_params(ParamsInput {
            version: 1,
            preset: Some(preset.name().to_string()),
            form: None,
            structure: BTreeMap::new(),
            tone: BTreeMap::new(),
            override_modules_dir: None,
        })
        .unwrap();
        let from_dir = compose_prompt_with_override_dir(&dir, &resolved).unwrap();
        let from_embedded = compose_prompt_embedded(&resolved).unwrap();
        assert_eq!(from_dir, from_embedded);
    }
}

#[test]
fn empty_override_dir_matches_embedded() {
    let dir = temp_override_dir();
    let resolved = resolve_params(ParamsInput {
        version: 1,
        preset: Some("hemingway".to_string()),
        form: None,
        structure: BTreeMap::new(),
        tone: BTreeMap::new(),
        override_modules_dir: Some(dir.to_string_lossy().into_owned()),
    })
    .unwrap();

    let with_overrides = compose_prompt(&resolved).unwrap();
    let embedded = compose_prompt_embedded(&resolved).unwrap();
    assert_eq!(with_overrides, embedded);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn preset_listing_mentions_known_presets() {
    let listing = crate::list_presets();
    assert!(listing.contains("Essay presets:"));
    assert!(listing.contains("hemingway"));
    assert!(listing.contains("Conversation presets:"));
}

#[test]
fn single_module_override_replaces_embedded_module() {
    let dir = temp_override_dir();
    let tone_dir = dir.join("tone");
    fs::create_dir_all(&tone_dir).unwrap();
    fs::write(
        tone_dir.join("register-casual.md"),
        "Override register module sentinel.",
    )
    .unwrap();

    let resolved = resolve_params(ParamsInput {
        version: 1,
        preset: Some("hemingway".to_string()),
        form: None,
        structure: BTreeMap::new(),
        tone: BTreeMap::new(),
        override_modules_dir: Some(dir.to_string_lossy().into_owned()),
    })
    .unwrap();

    let prompt = compose_prompt(&resolved).unwrap();
    assert!(prompt.contains("Override register module sentinel."));
    assert!(prompt.contains("Anti-AI Hygiene"));

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn validate_rejects_unknown_dimension() {
    let catalog = Catalog::builtin();
    let mut tone = BTreeMap::new();
    tone.insert("bogus".to_string(), "casual".to_string());
    let result = validate_dimension_map(&tone, catalog.tone_axes(Form::Essay), "tone");
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("bogus"));
}

#[test]
fn validate_rejects_invalid_value_for_dimension() {
    let catalog = Catalog::builtin();
    let mut tone = BTreeMap::new();
    tone.insert("register".to_string(), "bogus".to_string());
    let result = validate_dimension_map(&tone, catalog.tone_axes(Form::Essay), "tone");
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("bogus"));
}

#[test]
fn validate_accepts_valid_dimension_map() {
    let catalog = Catalog::builtin();
    let mut tone = BTreeMap::new();
    tone.insert("register".to_string(), "casual".to_string());
    tone.insert("perspective".to_string(), "personal".to_string());
    tone.insert("humor".to_string(), "dry".to_string());
    let result = validate_dimension_map(&tone, catalog.tone_axes(Form::Essay), "tone");
    assert!(result.is_ok());
}

#[test]
fn resolve_custom_params_keeps_omitted_dimensions_neutral_in_show_json() {
    let mut structure = BTreeMap::new();
    structure.insert("stance".to_string(), "assertive".to_string());
    let resolved = resolve_params(ParamsInput {
        version: 1,
        preset: None,
        form: Some("essay".to_string()),
        structure,
        tone: BTreeMap::new(),
        override_modules_dir: None,
    })
    .unwrap();

    let json = resolved_config_json(&resolved);
    assert_eq!(json["form"], "essay");
    assert_eq!(json["structure"]["stance"], "assertive");
    assert_eq!(json["structure"]["texture"], "neutral");
    assert_eq!(json["tone"]["register"], "neutral");
}

#[test]
fn resolve_preset_merges_sparse_overrides() {
    let resolved = resolve_params(ParamsInput {
        version: 1,
        preset: Some("hemingway".to_string()),
        form: None,
        structure: BTreeMap::from([("texture".to_string(), "smooth".to_string())]),
        tone: BTreeMap::from([("register".to_string(), "formal".to_string())]),
        override_modules_dir: None,
    })
    .unwrap();

    assert_eq!(resolved.preset(), Some("hemingway"));
    assert_eq!(resolved.form(), Form::Essay);
    assert_eq!(
        resolved.structure().get("texture").map(String::as_str),
        Some("smooth")
    );
    assert_eq!(
        resolved.structure().get("density").map(String::as_str),
        Some("sparse")
    );
    assert_eq!(
        resolved.tone().get("register").map(String::as_str),
        Some("formal")
    );
    assert_eq!(
        resolved.tone().get("mode").map(String::as_str),
        Some("sensory")
    );
}

#[test]
fn resolve_preset_accepts_matching_form() {
    let resolved = resolve_params(ParamsInput {
        version: 1,
        preset: Some("mentor".to_string()),
        form: Some("conversation".to_string()),
        structure: BTreeMap::from([("pushback".to_string(), "agreeable".to_string())]),
        tone: BTreeMap::new(),
        override_modules_dir: None,
    })
    .unwrap();

    assert_eq!(resolved.form(), Form::Conversation);
    assert_eq!(
        resolved.structure().get("pushback").map(String::as_str),
        Some("agreeable")
    );
}

#[test]
fn resolve_rejects_preset_form_mismatch() {
    let result = resolve_params(ParamsInput {
        version: 1,
        preset: Some("mentor".to_string()),
        form: Some("essay".to_string()),
        structure: BTreeMap::new(),
        tone: BTreeMap::new(),
        override_modules_dir: None,
    });

    assert!(result.is_err());
    assert!(
        result
            .unwrap_err()
            .contains("Preset 'mentor' uses form 'conversation'")
    );
}

#[test]
fn resolve_rejects_missing_form_without_preset() {
    let result = resolve_params(ParamsInput {
        version: 1,
        preset: None,
        form: None,
        structure: BTreeMap::new(),
        tone: BTreeMap::new(),
        override_modules_dir: None,
    });

    assert!(result.is_err());
    assert!(
        result
            .unwrap_err()
            .contains("must specify 'form' when 'preset' is omitted")
    );
}

#[test]
fn resolve_keeps_override_modules_dir_in_show_json() {
    let resolved = resolve_params(ParamsInput {
        version: 1,
        preset: Some("hemingway".to_string()),
        form: None,
        structure: BTreeMap::new(),
        tone: BTreeMap::new(),
        override_modules_dir: Some("/tmp/custom-modules".to_string()),
    })
    .unwrap();

    let json = resolved_config_json(&resolved);
    assert_eq!(json["override_modules_dir"], "/tmp/custom-modules");
}

#[test]
fn built_in_structure_axes_are_reusable_across_forms() {
    let catalog = Catalog::builtin();
    let essay = axis_names(&catalog, Form::Essay);
    let fiction = axis_names(&catalog, Form::Fiction);
    let news = axis_names(&catalog, Form::News);
    let poetry = axis_names(&catalog, Form::Poetry);
    let conversation = axis_names(&catalog, Form::Conversation);

    assert!(essay.contains(&"stance".to_string()));
    assert!(fiction.contains(&"pov".to_string()));
    assert!(news.contains(&"lede".to_string()));
    assert!(poetry.contains(&"lineation".to_string()));
    assert!(conversation.contains(&"pushback".to_string()));
    assert!(fiction.contains(&"stance".to_string()));
    assert!(essay.contains(&"pov".to_string()));
    assert_eq!(essay, fiction);
    assert_eq!(essay, news);
    assert_eq!(essay, poetry);
    assert_eq!(essay, conversation);
}

#[test]
fn compose_supports_cross_form_structure_axes() {
    let resolved = resolve_params(ParamsInput {
        version: 1,
        preset: None,
        form: Some("fiction".to_string()),
        structure: BTreeMap::from([
            ("stance".to_string(), "assertive".to_string()),
            ("pov".to_string(), "third-person".to_string()),
        ]),
        tone: BTreeMap::new(),
        override_modules_dir: None,
    })
    .unwrap();

    let prompt = compose_prompt(&resolved).unwrap();
    assert!(prompt.contains("# Fiction: Anti-AI Hygiene"));
    assert!(prompt.contains("# Stance: Assertive"));
    assert!(prompt.contains("# POV: Third Person"));
}

#[test]
fn resolve_params_validates_custom_configs() {
    let result = resolve_params(ParamsInput {
        version: 1,
        preset: None,
        form: Some("news".to_string()),
        structure: BTreeMap::from([
            ("lede".to_string(), "hard".to_string()),
            ("stance".to_string(), "assertive".to_string()),
        ]),
        tone: BTreeMap::new(),
        override_modules_dir: None,
    });
    assert!(result.is_ok());

    let result = resolve_params(ParamsInput {
        version: 1,
        preset: None,
        form: Some("news".to_string()),
        structure: BTreeMap::from([("bogus".to_string(), "hard".to_string())]),
        tone: BTreeMap::new(),
        override_modules_dir: None,
    });
    assert!(result.is_err());
}

#[test]
fn custom_pack_adds_axes_presets_and_modules() {
    let catalog = load_catalog(&[fixture_pack_dir()]).unwrap();
    assert!(list_presets_with_catalog(&catalog).contains("reviewer"));
    assert!(
        catalog
            .structure_axes(Form::Conversation)
            .iter()
            .any(|axis| axis.id() == "skepticism")
    );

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
    assert!(prompt.contains("Challenge weak claims"));
}

#[test]
fn custom_pack_axes_appear_in_resolved_json() {
    let catalog = load_catalog(&[fixture_pack_dir()]).unwrap();
    let resolved = resolve_params_with_catalog(
        catalog,
        ParamsInput {
            version: 1,
            preset: None,
            form: Some("conversation".to_string()),
            structure: BTreeMap::from([("skepticism".to_string(), "skeptical".to_string())]),
            tone: BTreeMap::new(),
            override_modules_dir: None,
        },
    )
    .unwrap();

    let json = resolved_config_json(&resolved);
    assert_eq!(json["structure"]["skepticism"], "skeptical");
    assert_eq!(json["tone"]["register"], "neutral");
}

#[test]
fn pack_tone_axes_respect_form_applicability() {
    let dir = temp_override_dir();
    let tone_dir = dir.join("tone");
    fs::create_dir_all(&tone_dir).unwrap();
    fs::write(
        dir.join("fellow-humans-pack.toml"),
        r#"schema_version = 1

[[axis]]
id = "empathy"
group = "tone"
applies_to = ["conversation"]
description = "How explicitly the voice acknowledges the other person's situation."

[[axis.option]]
id = "high"
module = "tone/empathy-high.md"
"#,
    )
    .unwrap();
    fs::write(
        tone_dir.join("empathy-high.md"),
        "# Custom Pack: Empathy\n\nAcknowledge emotional stakes directly when they are present.\n",
    )
    .unwrap();

    let catalog = load_catalog(std::slice::from_ref(&dir)).unwrap();
    assert!(catalog.tone_axis(Form::Conversation, "empathy").is_some());
    assert!(catalog.tone_axis(Form::Essay, "empathy").is_none());

    let conversation_result = resolve_params_with_catalog(
        catalog.clone(),
        ParamsInput {
            version: 1,
            preset: None,
            form: Some("conversation".to_string()),
            structure: BTreeMap::new(),
            tone: BTreeMap::from([("empathy".to_string(), "high".to_string())]),
            override_modules_dir: None,
        },
    );
    assert!(conversation_result.is_ok());

    let essay_result = resolve_params_with_catalog(
        catalog,
        ParamsInput {
            version: 1,
            preset: None,
            form: Some("essay".to_string()),
            structure: BTreeMap::new(),
            tone: BTreeMap::from([("empathy".to_string(), "high".to_string())]),
            override_modules_dir: None,
        },
    );
    assert!(essay_result.is_err());
    assert!(
        essay_result
            .unwrap_err()
            .contains("Unknown tone dimension 'empathy'")
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compose_rejects_invalid_internal_resolved_config() {
    let resolved = ResolvedConfig {
        catalog: Catalog::builtin(),
        preset: None,
        form: Form::Essay,
        structure: BTreeMap::from([("texture".to_string(), "bogus".to_string())]),
        tone: BTreeMap::new(),
        override_modules_dir: None,
    };

    let result = compose_prompt(&resolved);
    assert!(result.is_err());
    assert!(
        result
            .unwrap_err()
            .contains("unsupported structure value 'bogus'")
    );
}
