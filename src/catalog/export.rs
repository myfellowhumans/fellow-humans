use super::builtin::suggested_structure_dims_for_form;
use super::model::{ALL_FORMS, Axis, Catalog, Form, NEUTRAL};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fmt::Write;

pub fn list_presets() -> String {
    list_presets_with_catalog(&Catalog::builtin())
}

pub fn list_presets_with_catalog(catalog: &Catalog) -> String {
    let mut output = String::new();

    for (label, form_filter) in [
        ("Essay", Form::Essay),
        ("Fiction", Form::Fiction),
        ("Poetry", Form::Poetry),
        ("News", Form::News),
        ("Conversation", Form::Conversation),
    ] {
        let form_presets: Vec<_> = catalog
            .presets()
            .iter()
            .filter(|preset| preset.form() == form_filter)
            .collect();
        if form_presets.is_empty() {
            continue;
        }

        let max_name = form_presets
            .iter()
            .map(|preset| preset.name().len())
            .max()
            .unwrap_or(0);

        writeln!(&mut output, "{label} presets:\n").unwrap();
        for preset in form_presets {
            writeln!(
                &mut output,
                "  {:<width$}  {}",
                preset.name(),
                preset.description(),
                width = max_name
            )
            .unwrap();
        }
        output.push('\n');
    }

    output
}

pub fn catalog_json(catalog: &Catalog) -> Value {
    let mut root = Map::new();
    let mut forms = Map::new();

    for form in ALL_FORMS {
        let mut form_json = Map::new();

        let suggested_ids: Vec<&str> = suggested_structure_dims_for_form(form)
            .iter()
            .map(|(id, _)| *id)
            .collect();
        let suggested_structure = axes_json(
            catalog
                .structure_axes(form)
                .iter()
                .filter(|axis| suggested_ids.contains(&axis.id())),
        );
        form_json.insert(
            "suggested_structure".to_string(),
            Value::Object(suggested_structure),
        );

        let available_structure = axes_json(catalog.structure_axes(form).iter());
        form_json.insert(
            "available_structure".to_string(),
            Value::Object(available_structure),
        );

        let tone = axes_json(catalog.tone_axes(form));
        form_json.insert("tone".to_string(), Value::Object(tone));

        let presets = catalog
            .presets()
            .iter()
            .filter(|preset| preset.form() == form)
            .map(|preset| {
                let mut preset_json = Map::new();
                preset_json.insert(
                    "description".to_string(),
                    Value::from(preset.description().to_string()),
                );
                preset_json.insert(
                    "structure".to_string(),
                    Value::Object(string_map_json(preset.structure())),
                );
                preset_json.insert(
                    "tone".to_string(),
                    Value::Object(string_map_json(preset.tone())),
                );
                (preset.name().to_string(), Value::Object(preset_json))
            })
            .collect();
        form_json.insert("presets".to_string(), Value::Object(presets));

        forms.insert(form.as_str().to_string(), Value::Object(form_json));
    }

    root.insert("forms".to_string(), Value::Object(forms));
    Value::Object(root)
}

pub fn schema_json(catalog: &Catalog) -> Value {
    let mut root = Map::new();
    root.insert(
        "$schema".to_string(),
        Value::from("https://json-schema.org/draft/2020-12/schema"),
    );
    root.insert("title".to_string(), Value::from("fellow-humans params"));
    root.insert("type".to_string(), Value::from("object"));
    root.insert("additionalProperties".to_string(), Value::from(false));

    let mut properties = Map::new();
    properties.insert(
        "$schema".to_string(),
        object_schema(&[("type", Value::from("string"))]),
    );
    properties.insert(
        "version".to_string(),
        object_schema(&[("type", Value::from("integer")), ("const", Value::from(1))]),
    );
    properties.insert(
        "preset".to_string(),
        object_schema(&[
            ("type", Value::from("string")),
            (
                "enum",
                Value::Array(
                    catalog
                        .presets()
                        .iter()
                        .map(|preset| Value::from(preset.name().to_string()))
                        .collect(),
                ),
            ),
        ]),
    );
    properties.insert(
        "form".to_string(),
        object_schema(&[
            ("type", Value::from("string")),
            (
                "enum",
                Value::Array(
                    ALL_FORMS
                        .iter()
                        .map(|form| Value::from(form.as_str()))
                        .collect(),
                ),
            ),
        ]),
    );
    properties.insert(
        "override_modules_dir".to_string(),
        object_schema(&[("type", Value::from("string"))]),
    );
    root.insert("properties".to_string(), Value::Object(properties));
    root.insert(
        "required".to_string(),
        Value::Array(vec![Value::from("version")]),
    );

    let branches: Vec<Value> = ALL_FORMS
        .iter()
        .map(|form| form_branch_schema(catalog, *form))
        .collect();
    root.insert("oneOf".to_string(), Value::Array(branches));

    Value::Object(root)
}

fn axes_json<'a>(axes: impl IntoIterator<Item = &'a Axis>) -> Map<String, Value> {
    axes.into_iter()
        .map(|axis| {
            let mut axis_json = Map::new();
            let values: Vec<Value> = std::iter::once(Value::from(NEUTRAL))
                .chain(
                    axis.options()
                        .iter()
                        .map(|option| Value::from(option.value().to_string())),
                )
                .collect();
            axis_json.insert("values".to_string(), Value::Array(values));
            if let Some(description) = axis.description() {
                axis_json.insert(
                    "description".to_string(),
                    Value::from(description.to_string()),
                );
            }
            (axis.id().to_string(), Value::Object(axis_json))
        })
        .collect()
}

fn form_branch_schema(catalog: &Catalog, form: Form) -> Value {
    let preset_names: Vec<Value> = catalog
        .presets()
        .iter()
        .filter(|preset| preset.form() == form)
        .map(|preset| Value::from(preset.name().to_string()))
        .collect();

    let mut branch = Map::new();
    branch.insert("type".to_string(), Value::from("object"));
    branch.insert("additionalProperties".to_string(), Value::from(false));
    branch.insert(
        "required".to_string(),
        Value::Array(vec![Value::from("version")]),
    );

    let mut properties = Map::new();
    properties.insert(
        "$schema".to_string(),
        object_schema(&[("type", Value::from("string"))]),
    );
    properties.insert(
        "version".to_string(),
        object_schema(&[("type", Value::from("integer")), ("const", Value::from(1))]),
    );
    properties.insert(
        "form".to_string(),
        object_schema(&[
            ("type", Value::from("string")),
            ("const", Value::from(form.as_str())),
        ]),
    );
    properties.insert(
        "preset".to_string(),
        object_schema(&[
            ("type", Value::from("string")),
            ("enum", Value::Array(preset_names.clone())),
        ]),
    );
    properties.insert(
        "structure".to_string(),
        axis_map_schema(catalog.structure_axes(form)),
    );
    properties.insert("tone".to_string(), axis_map_schema(catalog.tone_axes(form)));
    properties.insert(
        "override_modules_dir".to_string(),
        object_schema(&[("type", Value::from("string"))]),
    );
    branch.insert("properties".to_string(), Value::Object(properties));

    let mut selectors = Vec::new();
    selectors.push(object_schema(&[
        (
            "properties",
            Value::Object(Map::from_iter([(
                "form".to_string(),
                object_schema(&[("const", Value::from(form.as_str()))]),
            )])),
        ),
        ("required", Value::Array(vec![Value::from("form")])),
    ]));
    if !preset_names.is_empty() {
        selectors.push(object_schema(&[
            (
                "properties",
                Value::Object(Map::from_iter([(
                    "preset".to_string(),
                    object_schema(&[("enum", Value::Array(preset_names))]),
                )])),
            ),
            ("required", Value::Array(vec![Value::from("preset")])),
        ]));
    }
    branch.insert("anyOf".to_string(), Value::Array(selectors));

    let suggested_ids: Vec<Value> = suggested_structure_dims_for_form(form)
        .iter()
        .map(|(id, _)| Value::from(*id))
        .collect();
    branch.insert(
        "$comment".to_string(),
        Value::from(format!(
            "Suggested structure axes for '{}': {}",
            form.as_str(),
            suggested_ids
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        )),
    );

    Value::Object(branch)
}

fn axis_map_schema<'a>(axes: impl IntoIterator<Item = &'a Axis>) -> Value {
    let mut properties = Map::new();
    for axis in axes {
        let mut axis_schema = Map::new();
        axis_schema.insert("type".to_string(), Value::from("string"));
        axis_schema.insert(
            "enum".to_string(),
            Value::Array(
                std::iter::once(Value::from(NEUTRAL))
                    .chain(
                        axis.options()
                            .iter()
                            .map(|option| Value::from(option.value().to_string())),
                    )
                    .collect(),
            ),
        );
        if let Some(description) = axis.description() {
            axis_schema.insert(
                "description".to_string(),
                Value::from(description.to_string()),
            );
        }
        properties.insert(axis.id().to_string(), Value::Object(axis_schema));
    }

    object_schema(&[
        ("type", Value::from("object")),
        ("additionalProperties", Value::from(false)),
        ("properties", Value::Object(properties)),
    ])
}

fn object_schema(entries: &[(&str, Value)]) -> Value {
    Value::Object(
        entries
            .iter()
            .map(|(key, value)| ((*key).to_string(), value.clone()))
            .collect(),
    )
}

fn string_map_json(map: &BTreeMap<String, String>) -> Map<String, Value> {
    map.iter()
        .map(|(key, value)| (key.clone(), Value::from(value.clone())))
        .collect()
}
