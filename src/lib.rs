mod catalog;
mod composer;
mod params;
mod rewrite;

#[cfg(test)]
mod tests;

pub use crate::catalog::{
    Axis, AxisGroup, AxisOption, Catalog, Form, ModuleRef, catalog_json, list_presets,
    list_presets_with_catalog, load_catalog, schema_json,
};
pub use crate::composer::{
    compose_prompt, compose_prompt_embedded, compose_prompt_with_override_dir,
};
pub use crate::params::{
    ParamsInput, ResolvedConfig, resolve_params, resolve_params_with_catalog, resolved_config_json,
};
pub use crate::rewrite::{
    OPENAI_DEFAULT_REWRITE_MODEL, rewrite_file_with_openai, rewrite_text_with_openai,
};
