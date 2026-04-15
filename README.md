# fellow-humans

*how do you do, fellow humans*

Compose modular system prompts for LLM writing that feels more human.

`fellow-humans` builds a voice from orthogonal writing dimensions, emits the
result as a system prompt, and can also drive explicit provider-backed rewrite
flows using that voice.

Preset names are mnemonic labels for bundles of dimensions. They describe voice
characteristics, not a request to imitate a specific living writer or
publication.

## Install

Release binaries may be published on GitHub Releases for Linux, macOS, and
Windows. If there is not a release for your platform yet, install from source:

```bash
git clone https://github.com/myfellowhumans/fellow-humans.git
cd fellow-humans
cargo install --path . --locked
```

## Quick Start

There are two first-class JSON workflows:

- start from a preset, optionally with sparse overrides
- define a voice entirely from scratch with `form` plus explicit axes

```bash
# List available presets
fellow-humans --list

# Emit a system prompt from a preset
fellow-humans '{"version":1,"preset":"hemingway"}' > system-prompt.txt

# Inspect the fully resolved config
fellow-humans --format json '{"version":1,"preset":"mentor"}'

# Export the merged catalog of forms, axes, and presets
fellow-humans catalog
fellow-humans catalog --pack ./my-pack

# Generate JSON Schema for params files
fellow-humans schema > fellow-humans.schema.json
fellow-humans schema --pack ./my-pack > fellow-humans.schema.json

# Start from a preset and override only the axes you care about
fellow-humans --format json '{
  "version": 1,
  "preset": "mentor",
  "tone": {
    "register": "formal"
  },
  "structure": {
    "pushback": "agreeable"
  }
}'

# Define a voice from scratch without any preset
fellow-humans --format json '{
  "version": 1,
  "form": "conversation",
  "structure": {
    "directness": "direct",
    "pushback": "challenging",
    "verbosity": "mild-terse"
  },
  "tone": {
    "register": "casual",
    "mode": "cerebral"
  }
}'

# Load a third-party pack and use its presets or axes
fellow-humans --pack ./my-pack --list
fellow-humans --pack ./my-pack \
  --format json \
  '{"version":1,"form":"conversation","structure":{"skepticism":"skeptical"}}'

# Scaffold and validate a new pack
fellow-humans pack init ./my-pack
fellow-humans pack validate ./my-pack

# Rewrite a file in place with the selected voice
OPENAI_API_KEY=... fellow-humans rewrite \
  --provider openai \
  --params '{"version":1,"preset":"hemingway"}' \
  --input draft.md \
  --write

# Rewrite stdin and provide path metadata for the model
cat draft.md | OPENAI_API_KEY=... fellow-humans rewrite \
  --provider openai \
  --params @voice.json \
  --stdin \
  --path draft.md \
  --instruction "Tighten the prose but preserve meaning." \
  > rewritten.md
```

For the highest-quality rewrites, the recommended workflow is usually to emit
the compiled prompt and use it with Claude Opus 4.6 in your preferred client.
The built-in `rewrite` command is an explicit provider-backed convenience path
when you want an all-in-one CLI flow.

```bash
fellow-humans @voice.json > system-prompt.txt
```

Then use `system-prompt.txt` as the system prompt and your draft as the user
message in Opus 4.6.

If you prefer not to install, build locally with `cargo build --release` and
use `./target/release/fellow-humans`.

## Library

The crate also exposes the prompt compiler and explicit OpenAI rewrite helpers
as a Rust library.

```rust
use fellow_humans::{
    OPENAI_DEFAULT_REWRITE_MODEL, ParamsInput, compose_prompt, load_catalog,
    resolve_params, resolve_params_with_catalog, rewrite_text_with_openai,
};
use std::collections::BTreeMap;

let resolved = resolve_params(ParamsInput {
    version: 1,
    preset: Some("mentor".to_string()),
    form: None,
    structure: BTreeMap::from([("pushback".to_string(), "agreeable".to_string())]),
    tone: BTreeMap::from([("register".to_string(), "formal".to_string())]),
    override_modules_dir: None,
})?;

let system_prompt = compose_prompt(&resolved)?;

let rewritten = rewrite_text_with_openai(
    std::env::var("OPENAI_API_KEY")?.as_str(),
    OPENAI_DEFAULT_REWRITE_MODEL,
    &resolved,
    "# Draft\n\nThis needs work.\n",
    Some("draft.md"),
    Some("Tighten the prose but keep the structure."),
)?;
```

To resolve params against custom packs, load a catalog first:

```rust
let catalog = load_catalog(&[std::path::PathBuf::from("./my-pack")])?;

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
)?;
```

`ResolvedConfig` is a validated type returned by `resolve_params`. Downstream
code should treat it as opaque and use its accessor methods rather than trying
to assemble prompt state by hand.

When `preset` is present, `structure` and `tone` act as sparse overrides on top
of that preset. `form` stays optional in that case; if you do provide it, it
must match the preset's form.

You can also omit `preset` entirely and define a voice directly from `form`
plus explicit `structure` and `tone` selections.

Built-in structure axes are reusable across forms. The categories in the docs
describe where those modules came from, not hard validation boundaries, so you
can apply something like `stance` to fiction if that gives the voice you want.
Shipped presets stay conservative and remain within their original axis
families; cross-form mixes are available for custom configs.

## Pack Authoring

Use the built-in author workflow to start a pack from a correct minimal
template and validate it against the built-in catalog:

```bash
fellow-humans pack init ./my-pack
fellow-humans pack validate ./my-pack
```

`pack init` creates:

- `fellow-humans-pack.toml`
- sample Markdown modules under `structure/`

Then edit the scaffold, validate it, and test it locally with `--pack`.

## Catalog Export

Use `catalog` to export the merged runtime catalog as JSON. The output is
grouped by form and distinguishes:

- `suggested_structure`: the built-in axis family normally associated with that form
- `available_structure`: every built-in or pack-provided structure axis valid on that form

This makes forms strongly suggested without making them hard constraints.

## JSON Schema

Use `schema` to generate standard JSON Schema for params files:

```bash
fellow-humans schema > fellow-humans.schema.json
fellow-humans schema --pack ./my-pack > fellow-humans.schema.json
```

Then reference it from a params file:

```json
{
  "$schema": "./fellow-humans.schema.json",
  "version": 1,
  "preset": "mentor",
  "structure": {
    "pushback": "agreeable"
  }
}
```

This is intended for editor support: autocomplete, validation, and inline
feedback while authoring JSON.

## Docs

- [How To](docs/how-to.md): task-oriented guides for starting, rewriting, and
  building custom packs
- [Reference](docs/reference.md): dimensions, presets, JSON shape, overrides,
  voice packs, and repo structure
- [Prompt Module Examples](prompt/modules/README.md): example output from every
  dimension and preset
- [Trademark Policy](TRADEMARKS.md): what counts as official branding and what
  forks or hosted services may not imply

## Repo

- `src/`: Rust library plus CLI
- `prompt/modules/`: canonical prompt corpus packaged with the tool
- `tests/`: public API and CLI coverage
