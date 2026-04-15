use crate::catalog::{Axis, Catalog, Form, NEUTRAL};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamsInput {
    pub version: u32,
    pub preset: Option<String>,
    pub form: Option<String>,
    #[serde(default)]
    pub structure: BTreeMap<String, String>,
    #[serde(default)]
    pub tone: BTreeMap<String, String>,
    #[serde(default)]
    pub override_modules_dir: Option<String>,
}

#[derive(Debug)]
pub struct ResolvedConfig {
    pub(crate) catalog: Catalog,
    pub(crate) preset: Option<String>,
    pub(crate) form: Form,
    pub(crate) structure: BTreeMap<String, String>,
    pub(crate) tone: BTreeMap<String, String>,
    pub(crate) override_modules_dir: Option<String>,
}

impl ResolvedConfig {
    pub fn preset(&self) -> Option<&str> {
        self.preset.as_deref()
    }

    pub fn form(&self) -> Form {
        self.form
    }

    pub fn structure(&self) -> &BTreeMap<String, String> {
        &self.structure
    }

    pub fn tone(&self) -> &BTreeMap<String, String> {
        &self.tone
    }

    pub fn override_modules_dir(&self) -> Option<&str> {
        self.override_modules_dir.as_deref()
    }

    pub(crate) fn catalog(&self) -> &Catalog {
        &self.catalog
    }
}

pub(crate) fn validate_dimension_map<'a, I>(
    selections: &BTreeMap<String, String>,
    axes: I,
    group_label: &str,
) -> Result<(), String>
where
    I: IntoIterator<Item = &'a Axis>,
{
    let axes: Vec<&Axis> = axes.into_iter().collect();
    let valid_dims: Vec<&str> = axes.iter().map(|axis| axis.id()).collect();

    for (dim, value) in selections {
        let axis = axes
            .iter()
            .copied()
            .find(|axis| axis.id() == dim.as_str())
            .ok_or_else(|| {
                format!(
                    "Unknown {group_label} dimension '{dim}'. Valid: {}",
                    valid_dims.join(", ")
                )
            })?;

        if !axis.allows_value(value) {
            return Err(format!(
                "Invalid {group_label} value '{value}' for dimension '{dim}'. Valid: {}",
                {
                    let mut values = vec![NEUTRAL];
                    values.extend(axis.option_values());
                    values.join(", ")
                }
            ));
        }
    }

    Ok(())
}

pub fn resolve_params(input: ParamsInput) -> Result<ResolvedConfig, String> {
    resolve_params_with_catalog(Catalog::builtin(), input)
}

pub fn resolve_params_with_catalog(
    catalog: Catalog,
    input: ParamsInput,
) -> Result<ResolvedConfig, String> {
    let ParamsInput {
        version,
        preset,
        form,
        structure,
        tone,
        override_modules_dir,
    } = input;

    if version != 1 {
        return Err(format!(
            "Unsupported params version {}. Supported versions: 1",
            version
        ));
    }

    match (preset, form) {
        (Some(preset_name), maybe_form_name) => {
            let preset = catalog.preset(&preset_name).ok_or_else(|| {
                format!("Unknown preset '{preset_name}'. Use --list to see presets.")
            })?;
            let form = preset.form();
            if let Some(form_name) = maybe_form_name {
                let explicit_form = parse_form(&form_name)?;
                if explicit_form != form {
                    return Err(format!(
                        "Preset '{preset_name}' uses form '{}', but params specified form '{}'.",
                        form.as_str(),
                        explicit_form.as_str()
                    ));
                }
            }

            validate_dimension_map(&structure, catalog.structure_axes(form), "structure")?;
            validate_dimension_map(&tone, catalog.tone_axes(form), "tone")?;

            let mut resolved_structure = preset.structure().clone();
            resolved_structure.extend(structure);

            let mut resolved_tone = preset.tone().clone();
            resolved_tone.extend(tone);

            Ok(ResolvedConfig {
                catalog,
                preset: Some(preset_name),
                form,
                structure: resolved_structure,
                tone: resolved_tone,
                override_modules_dir,
            })
        }
        (None, Some(form_name)) => {
            let form = parse_form(&form_name)?;
            validate_dimension_map(&structure, catalog.structure_axes(form), "structure")?;
            validate_dimension_map(&tone, catalog.tone_axes(form), "tone")?;

            Ok(ResolvedConfig {
                catalog,
                preset: None,
                form,
                structure,
                tone,
                override_modules_dir,
            })
        }
        (None, None) => {
            Err("Custom configs must specify 'form' when 'preset' is omitted.".to_string())
        }
    }
}

fn parse_form(form_name: &str) -> Result<Form, String> {
    form_name.parse::<Form>().map_err(|_| {
        format!("Unknown form '{form_name}'. Valid: essay, fiction, poetry, news, conversation")
    })
}

pub(crate) fn canonical_group_entries<'a, I>(
    axes: I,
    selections: &BTreeMap<String, String>,
) -> Vec<(String, String)>
where
    I: IntoIterator<Item = &'a Axis>,
{
    let axes: Vec<&Axis> = axes.into_iter().collect();
    axes.into_iter()
        .map(|axis| {
            (
                axis.id().to_string(),
                selections
                    .get(axis.id())
                    .cloned()
                    .unwrap_or_else(|| NEUTRAL.to_string()),
            )
        })
        .collect()
}

pub fn resolved_config_json(resolved: &ResolvedConfig) -> Value {
    let mut root = Map::new();
    root.insert("version".to_string(), Value::from(1));
    if let Some(preset) = &resolved.preset {
        root.insert("preset".to_string(), Value::from(preset.clone()));
    }
    if let Some(path) = &resolved.override_modules_dir {
        root.insert(
            "override_modules_dir".to_string(),
            Value::from(path.clone()),
        );
    }
    root.insert("form".to_string(), Value::from(resolved.form.as_str()));

    let mut structure = Map::new();
    for (dim, value) in canonical_group_entries(
        resolved.catalog().structure_axes(resolved.form),
        &resolved.structure,
    ) {
        structure.insert(dim, Value::from(value));
    }
    root.insert("structure".to_string(), Value::Object(structure));

    let mut tone = Map::new();
    for (dim, value) in
        canonical_group_entries(resolved.catalog().tone_axes(resolved.form), &resolved.tone)
    {
        tone.insert(dim, Value::from(value));
    }
    root.insert("tone".to_string(), Value::Object(tone));

    Value::Object(root)
}
