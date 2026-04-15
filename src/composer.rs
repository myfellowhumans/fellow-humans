use crate::catalog::{ModuleRef, ModuleSource, NEUTRAL};
use crate::params::{ResolvedConfig, canonical_group_entries};
use include_dir::{Dir, include_dir};
use std::path::Path;

static EMBEDDED_MODULES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/prompt/modules");

fn read_module(module: &ModuleRef, override_modules_dir: Option<&Path>) -> Result<String, String> {
    if let Some(root) = override_modules_dir {
        let override_path = root.join(module.logical_path());
        if override_path.is_file() {
            return std::fs::read_to_string(&override_path)
                .map_err(|e| format!("Error reading override {}: {e}", override_path.display()));
        }
    }

    match module.source() {
        ModuleSource::Embedded { relative_path } => EMBEDDED_MODULES
            .get_file(relative_path)
            .and_then(|f| f.contents_utf8())
            .map(|s| s.to_string())
            .ok_or_else(|| format!("Embedded module not found: {relative_path}")),
        ModuleSource::File { path } => std::fs::read_to_string(path)
            .map_err(|e| format!("Error reading pack module {}: {e}", path.display())),
    }
}

fn compose_prompt_impl(
    resolved: &ResolvedConfig,
    override_modules_dir: Option<&Path>,
) -> Result<String, String> {
    let mut parts = Vec::new();
    let catalog = resolved.catalog();

    parts.push(read_module(catalog.base_module(), override_modules_dir)?);

    if let Some(form_base) = catalog.form_base_module(resolved.form()) {
        parts.push(read_module(form_base, override_modules_dir)?);
    }

    for (axis_id, value) in
        canonical_group_entries(catalog.structure_axes(resolved.form()), &resolved.structure)
    {
        if value == NEUTRAL {
            continue;
        }

        let axis = catalog
            .structure_axes(resolved.form())
            .iter()
            .find(|axis| axis.id() == axis_id)
            .ok_or_else(|| {
                format!(
                    "Resolved config contains unknown structure dimension '{}' for form '{}'",
                    axis_id,
                    resolved.form().as_str()
                )
            })?;
        let option = axis.option(&value).ok_or_else(|| {
            format!(
                "Resolved config contains unsupported structure value '{}' for dimension '{}'",
                value, axis_id
            )
        })?;
        parts.push(read_module(option.module(), override_modules_dir)?);
    }

    let tone_axes = catalog.tone_axes(resolved.form());
    for (axis_id, value) in canonical_group_entries(tone_axes.iter().copied(), &resolved.tone) {
        if value == NEUTRAL {
            continue;
        }

        let axis = catalog
            .tone_axis(resolved.form(), &axis_id)
            .ok_or_else(|| {
                format!(
                    "Resolved config contains unknown tone dimension '{}' for form '{}'",
                    axis_id,
                    resolved.form().as_str()
                )
            })?;
        let option = axis.option(&value).ok_or_else(|| {
            format!(
                "Resolved config contains unsupported tone value '{}' for dimension '{}'",
                value, axis_id
            )
        })?;
        parts.push(read_module(option.module(), override_modules_dir)?);
    }

    Ok(parts.join("\n\n---\n\n"))
}

pub fn compose_prompt(resolved: &ResolvedConfig) -> Result<String, String> {
    if let Some(ref override_dir) = resolved.override_modules_dir {
        compose_prompt_with_override_dir(Path::new(override_dir), resolved)
    } else {
        compose_prompt_embedded(resolved)
    }
}

pub fn compose_prompt_embedded(resolved: &ResolvedConfig) -> Result<String, String> {
    compose_prompt_impl(resolved, None)
}

pub fn compose_prompt_with_override_dir(
    override_modules_dir: &Path,
    resolved: &ResolvedConfig,
) -> Result<String, String> {
    if !override_modules_dir.is_dir() {
        return Err(format!(
            "Override modules directory not found: {}",
            override_modules_dir.display()
        ));
    }

    compose_prompt_impl(resolved, Some(override_modules_dir))
}
