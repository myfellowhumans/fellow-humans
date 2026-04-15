# Reference

`fellow-humans` composes a system prompt from a base anti-AI layer plus
orthogonal structure and tone dimensions.

For task-oriented walkthroughs, see [how-to.md](./how-to.md).

For module-by-module example output, see
[prompt/modules/README.md](../prompt/modules/README.md).

For project-name and branding rules, see
[TRADEMARKS.md](../TRADEMARKS.md).

## JSON Shape

There are two first-class ways to author params:

1. Preset-based: start from a preset and optionally override a few axes.
2. Fully custom: specify `form` plus the exact `structure` and `tone` axes you
   want, with no preset at all.

Preset-based configs:

```json
{
  "version": 1,
  "preset": "hemingway"
}
```

Preset with sparse overrides:

```json
{
  "version": 1,
  "preset": "mentor",
  "structure": {
    "pushback": "agreeable"
  },
  "tone": {
    "register": "formal"
  }
}
```

Custom configs:

```json
{
  "version": 1,
  "form": "essay",
  "structure": {
    "stance": "assertive",
    "texture": "varied",
    "density": "dense",
    "progression": "linear"
  },
  "tone": {
    "register": "casual",
    "perspective": "personal",
    "humor": "dry",
    "diction": "plain",
    "intensity": "restrained",
    "mode": "cerebral"
  }
}
```

Rules:

- `version` must be `1`
- specify at least one of `preset` or `form`
- `form` is required when `preset` is omitted
- when `preset` is present, `structure` and `tone` are treated as sparse
  overrides on top of the preset defaults
- when both `preset` and `form` are present, `form` must match the preset form
- `override_modules_dir` is optional and lets matching `.md` files override the
  embedded prompt modules
- `--pack <path>` loads a custom pack directory or a `fellow-humans-pack.toml`
  manifest file and extends the built-in catalog with new presets and axes
- built-in structure axes are reusable across all forms; the categories below
  describe their origin, not a restriction on where they can be applied

## Catalog Export

Use:

```bash
fellow-humans catalog
fellow-humans catalog --pack ./my-pack
```

The export is grouped by form. For each form:

- `suggested_structure` shows the built-in axis family normally associated with
  that form
- `available_structure` shows every structure axis currently valid on that form
- `tone` shows the tone axes
- `presets` shows shipped or pack-provided presets for that form

This keeps forms strongly suggested while preserving cross-form mixing.

## JSON Schema

Use:

```bash
fellow-humans schema > fellow-humans.schema.json
fellow-humans schema --pack ./my-pack > fellow-humans.schema.json
```

The schema is generated from the same runtime catalog as `catalog`, so it stays
pack-aware and does not introduce a separate model.

Typical use:

```json
{
  "$schema": "./fellow-humans.schema.json",
  "version": 1,
  "form": "fiction",
  "structure": {
    "stance": "assertive"
  }
}
```

Editors with JSON Schema support can use this for autocomplete and validation.

## Structure Dimensions

All built-in structure axes can be applied to any form. The groupings below are
still useful for understanding the prompt corpus, but they are not validation
boundaries.

Universal:

```text
texture       varied    ← mild-varied    ← (default) → mild-smooth      → smooth
density       dense     ← mild-dense     ← (default) → mild-sparse      → sparse
progression   linear    ← mild-linear    ← (default) → mild-associative → associative
verbosity     terse     ← mild-terse     ← (default) → mild-elaborate   → elaborate
levity        playful   ← mild-playful   ← (default) → mild-serious     → serious
```

Essay:

```text
stance        assertive ← mild-assertive ← (default) → mild-exploratory → exploratory
```

Fiction:

```text
pov           first-person   ← mild-first-person   ← (default) → mild-third-person   → third-person
tense         past           ← mild-past           ← (default) → mild-present        → present
scene         showing        ← mild-showing        ← (default) → mild-telling        → telling
dialogue      dialogue-heavy ← mild-dialogue-heavy ← (default) → mild-dialogue-sparse → dialogue-sparse
interiority   interior       ← mild-interior       ← (default) → mild-exterior       → exterior
chronology    chronological  ← mild-chronological  ← (default) → mild-nonlinear      → nonlinear
scope         limited        ← mild-limited        ← (default) → mild-omniscient     → omniscient
commentary    lean           ← mild-lean           ← (default) → mild-discursive     → discursive
```

Poetry:

```text
lineation     lineated   ← mild-lineated   ← (default) → mild-prose-poem → prose-poem
form          free-verse ← mild-free-verse ← (default) → mild-metered    → metered
rhyme         rhymed     ← mild-rhymed     ← (default) → mild-unrhymed   → unrhymed
```

News:

```text
lede          hard          ← mild-hard          ← (default) → mild-anecdotal     → anecdotal
attribution   heavy         ← mild-heavy         ← (default) → mild-light         → light
angle         straight      ← mild-straight      ← (default) → mild-analytical    → analytical
focus         event         ← mild-event         ← (default) → mild-systemic      → systemic
centering     institutional ← mild-institutional ← (default) → mild-human         → human
scrutiny      deferential   ← mild-deferential   ← (default) → mild-adversarial   → adversarial
evidence      documentary   ← mild-documentary   ← (default) → mild-observational → observational
```

Conversation:

```text
directness    direct    ← mild-direct    ← (default) → mild-circuitous  → circuitous
initiative    reactive  ← mild-reactive  ← (default) → mild-proactive   → proactive
pushback      agreeable ← mild-agreeable ← (default) → mild-challenging → challenging
precision     precise   ← mild-precise   ← (default) → mild-loose       → loose
warmth        warm      ← mild-warm      ← (default) → mild-cool        → cool
```

## Tone Dimensions

```text
register      casual     ← mild-casual     ← (default) → mild-formal      → formal
perspective   personal   ← mild-personal   ← (default) → mild-detached    → detached
humor         dry        ← mild-dry        ← (default) → mild-earnest     → earnest
diction       plain      ← mild-plain      ← (default) → mild-ornate      → ornate
intensity     restrained ← mild-restrained ← (default) → mild-passionate  → passionate
mode          cerebral   ← mild-cerebral   ← (default) → mild-sensory     → sensory
```

## Presets

Run `fellow-humans --list` to see all shipped presets.

Shipped presets intentionally stay within their original axis families. That is
an editorial choice for the built-ins, not a restriction on custom configs.

Run `fellow-humans --pack ./my-pack --list` to list the shipped presets plus
any presets provided by a custom pack.

Run:

```bash
fellow-humans --format json '{"version":1,"preset":"hemingway"}'
```

to inspect the resolved config for any preset.

You can also inspect the fully merged result after sparse overrides:

```bash
fellow-humans --format json '{
  "version": 1,
  "preset": "mentor",
  "structure": { "pushback": "agreeable" },
  "tone": { "register": "formal" }
}'
```

Fully custom configs remain a first-class path, including cross-format mixes:

```bash
fellow-humans --format json '{
  "version": 1,
  "form": "fiction",
  "structure": {
    "pov": "third-person",
    "stance": "assertive"
  },
  "tone": {
    "register": "casual"
  }
}'
```

## Voice Packs

Voice packs are plain files: one TOML manifest plus the Markdown modules that
back any custom axes. They are loaded with `--pack` in the CLI or
`load_catalog(...)` in the Rust API.

Minimal layout:

```text
my-pack/
  fellow-humans-pack.toml
  structure/
    skepticism-skeptical.md
```

Minimal manifest:

```toml
schema_version = 1

[[axis]]
id = "skepticism"
group = "structure"
applies_to = ["conversation"]
description = "How aggressively the voice pressure-tests claims."

[[axis.option]]
id = "skeptical"
module = "structure/skepticism-skeptical.md"

[[preset]]
id = "reviewer"
description = "Direct reviewer who pressure-tests weak claims."
form = "conversation"

[preset.structure]
skepticism = "skeptical"
directness = "direct"
```

Rules:

- `schema_version` must be `1`
- pack axes can extend existing forms: `essay`, `fiction`, `poetry`, `news`,
  `conversation`
- `group` must be `structure` or `tone`
- `neutral` is implicit and must not be declared as an option
- option module paths are relative to the pack root
- pack presets can mix built-in axes with pack-defined axes
- pack axis ids must not conflict with an existing axis for the same form/group
- pack preset ids must not conflict with an existing preset

Examples:

```bash
fellow-humans --pack ./my-pack --list
```

```bash
fellow-humans --pack ./my-pack \
  --format json \
  '{"version":1,"form":"conversation","structure":{"skepticism":"skeptical"}}'
```

Author workflow:

```bash
fellow-humans pack init ./my-pack
```

Creates a minimal pack scaffold with:

- `fellow-humans-pack.toml`
- sample `structure/` modules

```bash
fellow-humans pack validate ./my-pack
```

Validation checks:

- manifest parses and uses a supported schema version
- custom axis ids do not conflict with built-in axes for the same form/group
- custom preset ids do not conflict with built-in presets
- referenced module files exist
- preset selections resolve against the combined built-in + pack catalog

After validation, test the pack directly with `--pack`.

## Rewrite Mode

The `rewrite` command is provider-backed and currently supports an explicit
OpenAI mode. With `--provider openai`, it uses the OpenAI Responses API with
the compiled `fellow-humans` prompt as `instructions`, sends the source file
contents as the user input, and returns only the rewritten file contents.

If you want the highest-quality rewrites, the recommended workflow is to emit
the compiled prompt and use it with Claude Opus 4.6 separately. `rewrite`
exists as the convenient built-in OpenAI path.

Example Opus 4.6 workflow:

```bash
fellow-humans @voice.json > system-prompt.txt
```

Then use `system-prompt.txt` as the system prompt and your draft as the user
message in Opus 4.6.

Examples:

```bash
OPENAI_API_KEY=... fellow-humans rewrite \
  --provider openai \
  --params '{"version":1,"preset":"hemingway"}' \
  --input draft.md \
  --write
```

```bash
cat draft.md | OPENAI_API_KEY=... fellow-humans rewrite \
  --provider openai \
  --params @voice.json \
  --stdin \
  --path draft.md \
  --instruction "Tighten the prose but preserve meaning." \
  > rewritten.md
```

## Repo Structure

- `src/`: Rust library plus CLI
- `prompt/modules/`: canonical prompt corpus packaged with the tool
- `tests/`: public API and CLI coverage
- `docs/`: long-form reference
