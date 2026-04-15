use super::model::{
    ALL_FORMS, ApplicableAxis, Axis, AxisGroup, AxisOption, Catalog, Form, ModuleRef, NEUTRAL,
    PresetDefinition,
};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

impl Catalog {
    pub fn with_packs(pack_paths: &[PathBuf]) -> Result<Self, String> {
        let mut catalog = Self::builtin();
        for pack_path in pack_paths {
            catalog.add_pack(pack_path)?;
        }
        catalog.validate_presets()?;
        Ok(catalog)
    }

    fn add_pack(&mut self, pack_path: &Path) -> Result<(), String> {
        let (manifest_path, pack_root) = resolve_pack_manifest_path(pack_path)?;
        let raw = std::fs::read_to_string(&manifest_path).map_err(|e| {
            format!(
                "Error reading pack manifest {}: {e}",
                manifest_path.display()
            )
        })?;
        let manifest: PackManifest = toml::from_str(&raw).map_err(|e| {
            format!(
                "Error parsing pack manifest {}: {e}",
                manifest_path.display()
            )
        })?;

        if manifest.schema_version != 1 {
            return Err(format!(
                "Unsupported pack schema version {} in {}. Supported versions: 1",
                manifest.schema_version,
                manifest_path.display()
            ));
        }

        for axis in manifest.axis {
            let applies_to = if axis.applies_to.is_empty() {
                ALL_FORMS.to_vec()
            } else {
                axis.applies_to.clone()
            };

            let built_axis = build_pack_axis(&axis, &pack_root)?;
            match built_axis.group {
                AxisGroup::Structure => {
                    for form in applies_to {
                        let axes = self.structure_axes.entry(form).or_default();

                        if axes.iter().any(|existing| existing.id == built_axis.id) {
                            return Err(format!(
                                "Pack axis '{}' conflicts with an existing {:?} axis for form '{}'",
                                built_axis.id,
                                built_axis.group,
                                form.as_str()
                            ));
                        }

                        axes.push(built_axis.clone());
                    }
                }
                AxisGroup::Tone => {
                    let applies_to: BTreeSet<Form> = applies_to.into_iter().collect();
                    let overlapping_forms: Vec<&str> = self
                        .tone_axes
                        .iter()
                        .filter(|existing| existing.axis.id == built_axis.id)
                        .flat_map(|existing| existing.applies_to.intersection(&applies_to))
                        .map(Form::as_str)
                        .collect();
                    if !overlapping_forms.is_empty() {
                        return Err(format!(
                            "Pack axis '{}' conflicts with an existing {:?} axis for forms '{}'",
                            built_axis.id,
                            built_axis.group,
                            overlapping_forms.join(", ")
                        ));
                    }

                    self.tone_axes.push(ApplicableAxis {
                        axis: built_axis,
                        applies_to,
                    });
                }
            }
        }

        for preset in manifest.preset {
            if self.preset(&preset.id).is_some() {
                return Err(format!(
                    "Pack preset '{}' conflicts with an existing preset",
                    preset.id
                ));
            }

            self.presets.push(PresetDefinition {
                name: preset.id,
                description: preset.description,
                form: preset.form,
                structure: preset.structure,
                tone: preset.tone,
            });
        }

        Ok(())
    }

    fn validate_presets(&self) -> Result<(), String> {
        for preset in &self.presets {
            validate_axis_selections(
                &preset.structure,
                self.structure_axes(preset.form),
                "structure",
            )
            .map_err(|e| format!("Preset '{}': {e}", preset.name))?;
            validate_axis_selections(&preset.tone, self.tone_axes(preset.form), "tone")
                .map_err(|e| format!("Preset '{}': {e}", preset.name))?;
        }

        Ok(())
    }
}

pub fn load_catalog(pack_paths: &[PathBuf]) -> Result<Catalog, String> {
    Catalog::with_packs(pack_paths)
}

fn validate_axis_selections<'a, I>(
    selections: &BTreeMap<String, String>,
    axes: I,
    group_label: &str,
) -> Result<(), String>
where
    I: IntoIterator<Item = &'a Axis>,
{
    let axes: Vec<&Axis> = axes.into_iter().collect();
    let valid_axes: Vec<&str> = axes.iter().map(|axis| axis.id()).collect();

    for (axis_id, value) in selections {
        let axis = axes
            .iter()
            .copied()
            .find(|axis| axis.id() == axis_id)
            .ok_or_else(|| {
                format!(
                    "Unknown {group_label} dimension '{axis_id}'. Valid: {}",
                    valid_axes.join(", ")
                )
            })?;

        if !axis.allows_value(value) {
            return Err(format!(
                "Invalid {group_label} value '{value}' for dimension '{axis_id}'. Valid: {}",
                valid_values_for_axis(axis).join(", ")
            ));
        }
    }

    Ok(())
}

fn valid_values_for_axis(axis: &Axis) -> Vec<&str> {
    let mut values = vec![NEUTRAL];
    values.extend(axis.option_values());
    values
}

fn resolve_pack_manifest_path(pack_path: &Path) -> Result<(PathBuf, PathBuf), String> {
    if pack_path.is_dir() {
        let manifest_path = pack_path.join("fellow-humans-pack.toml");
        if !manifest_path.is_file() {
            return Err(format!(
                "Pack directory {} does not contain fellow-humans-pack.toml",
                pack_path.display()
            ));
        }
        return Ok((manifest_path, pack_path.to_path_buf()));
    }

    if !pack_path.is_file() {
        return Err(format!("Pack path not found: {}", pack_path.display()));
    }

    let pack_root = pack_path.parent().ok_or_else(|| {
        format!(
            "Cannot determine pack root for manifest {}",
            pack_path.display()
        )
    })?;
    Ok((pack_path.to_path_buf(), pack_root.to_path_buf()))
}

fn build_pack_axis(axis: &PackAxis, pack_root: &Path) -> Result<Axis, String> {
    if axis.id.trim().is_empty() {
        return Err("Pack axis id cannot be empty".to_string());
    }
    if axis.options.is_empty() {
        return Err(format!(
            "Pack axis '{}' must define at least one option",
            axis.id
        ));
    }

    let mut seen = BTreeMap::<String, ()>::new();
    let mut options = Vec::new();
    for option in &axis.options {
        if option.id == NEUTRAL {
            return Err(format!(
                "Pack axis '{}' cannot define '{}' explicitly; neutral is implicit",
                axis.id, NEUTRAL
            ));
        }
        if seen.insert(option.id.clone(), ()).is_some() {
            return Err(format!(
                "Pack axis '{}' has duplicate option '{}'",
                axis.id, option.id
            ));
        }

        let module_path = pack_root.join(&option.module);
        if !module_path.is_file() {
            return Err(format!(
                "Pack axis '{}' option '{}' references missing module {}",
                axis.id,
                option.id,
                module_path.display()
            ));
        }

        options.push(AxisOption {
            value: option.id.clone(),
            module: ModuleRef::file(option.module.clone(), module_path),
        });
    }

    Ok(Axis {
        id: axis.id.clone(),
        group: axis.group,
        description: axis.description.clone(),
        options,
    })
}

#[derive(Debug, Deserialize)]
struct PackManifest {
    schema_version: u32,
    #[serde(default)]
    axis: Vec<PackAxis>,
    #[serde(default)]
    preset: Vec<PackPreset>,
}

#[derive(Debug, Deserialize)]
struct PackAxis {
    id: String,
    group: AxisGroup,
    #[serde(default)]
    applies_to: Vec<Form>,
    description: Option<String>,
    #[serde(default, rename = "option")]
    options: Vec<PackAxisOption>,
}

#[derive(Debug, Deserialize)]
struct PackAxisOption {
    id: String,
    module: String,
}

#[derive(Debug, Deserialize)]
struct PackPreset {
    id: String,
    description: String,
    form: Form,
    #[serde(default)]
    structure: BTreeMap<String, String>,
    #[serde(default)]
    tone: BTreeMap<String, String>,
}
