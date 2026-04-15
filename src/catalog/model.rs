use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

pub const NEUTRAL: &str = "neutral";

pub(crate) const ALL_FORMS: [Form; 5] = [
    Form::Essay,
    Form::Fiction,
    Form::Poetry,
    Form::News,
    Form::Conversation,
];

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    Essay,
    Fiction,
    Poetry,
    News,
    Conversation,
}

impl Form {
    pub fn as_str(&self) -> &'static str {
        match self {
            Form::Essay => "essay",
            Form::Fiction => "fiction",
            Form::Poetry => "poetry",
            Form::News => "news",
            Form::Conversation => "conversation",
        }
    }
}

impl std::str::FromStr for Form {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "essay" => Ok(Form::Essay),
            "fiction" => Ok(Form::Fiction),
            "poetry" => Ok(Form::Poetry),
            "news" => Ok(Form::News),
            "conversation" => Ok(Form::Conversation),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AxisGroup {
    Structure,
    Tone,
}

#[derive(Clone, Debug)]
pub struct ModuleRef {
    pub(crate) logical_path: String,
    pub(crate) source: ModuleSource,
}

#[derive(Clone, Debug)]
pub(crate) enum ModuleSource {
    Embedded { relative_path: String },
    File { path: PathBuf },
}

impl ModuleRef {
    pub(crate) fn embedded(relative_path: impl Into<String>) -> Self {
        let relative_path = relative_path.into();
        Self {
            logical_path: relative_path.clone(),
            source: ModuleSource::Embedded { relative_path },
        }
    }

    pub(crate) fn file(logical_path: impl Into<String>, path: PathBuf) -> Self {
        Self {
            logical_path: logical_path.into(),
            source: ModuleSource::File { path },
        }
    }

    pub fn logical_path(&self) -> &str {
        &self.logical_path
    }

    pub(crate) fn source(&self) -> &ModuleSource {
        &self.source
    }
}

#[derive(Clone, Debug)]
pub struct AxisOption {
    pub(crate) value: String,
    pub(crate) module: ModuleRef,
}

impl AxisOption {
    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn module(&self) -> &ModuleRef {
        &self.module
    }
}

#[derive(Clone, Debug)]
pub struct Axis {
    pub(crate) id: String,
    pub(crate) group: AxisGroup,
    pub(crate) description: Option<String>,
    pub(crate) options: Vec<AxisOption>,
}

impl Axis {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn group(&self) -> AxisGroup {
        self.group
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn options(&self) -> &[AxisOption] {
        &self.options
    }

    pub fn option(&self, value: &str) -> Option<&AxisOption> {
        self.options.iter().find(|option| option.value == value)
    }

    pub fn allows_value(&self, value: &str) -> bool {
        value == NEUTRAL || self.option(value).is_some()
    }

    pub fn option_values(&self) -> Vec<&str> {
        self.options
            .iter()
            .map(|option| option.value.as_str())
            .collect()
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ApplicableAxis {
    pub(crate) axis: Axis,
    pub(crate) applies_to: BTreeSet<Form>,
}

#[derive(Clone, Debug)]
pub struct PresetDefinition {
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) form: Form,
    pub(crate) structure: BTreeMap<String, String>,
    pub(crate) tone: BTreeMap<String, String>,
}

impl PresetDefinition {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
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
}

#[derive(Clone, Debug)]
pub struct Catalog {
    pub(crate) base_module: ModuleRef,
    pub(crate) form_base_modules: BTreeMap<Form, ModuleRef>,
    pub(crate) structure_axes: BTreeMap<Form, Vec<Axis>>,
    pub(crate) tone_axes: Vec<ApplicableAxis>,
    pub(crate) presets: Vec<PresetDefinition>,
}

impl Catalog {
    pub fn base_module(&self) -> &ModuleRef {
        &self.base_module
    }

    pub fn form_base_module(&self, form: Form) -> Option<&ModuleRef> {
        self.form_base_modules.get(&form)
    }

    pub fn structure_axes(&self, form: Form) -> &[Axis] {
        self.structure_axes
            .get(&form)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn tone_axes(&self, form: Form) -> Vec<&Axis> {
        self.tone_axes
            .iter()
            .filter(|axis| axis.applies_to.contains(&form))
            .map(|axis| &axis.axis)
            .collect()
    }

    pub fn tone_axis(&self, form: Form, axis_id: &str) -> Option<&Axis> {
        self.tone_axes
            .iter()
            .filter(|axis| axis.applies_to.contains(&form))
            .map(|axis| &axis.axis)
            .find(|axis| axis.id() == axis_id)
    }

    pub fn tone_axis_count(&self) -> usize {
        self.tone_axes.len()
    }

    pub fn preset(&self, name: &str) -> Option<&PresetDefinition> {
        self.presets.iter().find(|preset| preset.name == name)
    }

    pub fn presets(&self) -> &[PresetDefinition] {
        &self.presets
    }
}
