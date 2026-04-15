# How To

This guide is organized around common jobs:

- start using `fellow-humans`
- create JSON from a preset
- define a voice from scratch
- rewrite a file
- create a custom pack
- add a custom preset
- add a custom axis
- validate and test a pack
- generate catalog or schema output

For the full config and pack spec, see
[reference.md](./reference.md).

## 30-Minute Path

If you want one concrete workflow to start from, use this:

1. Create a params file:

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

Save it as `voice.json`.

2. Inspect the fully resolved config:

```bash
fellow-humans --format json @voice.json
```

This shows the exact `form`, `structure`, and `tone` values that will be used
after preset defaults and sparse overrides are merged.

3. Generate the system prompt:

```bash
fellow-humans @voice.json > system-prompt.txt
```

Now you have the full prompt text in `system-prompt.txt`.

4. Rewrite a draft with that voice.

Recommended for best quality: use `system-prompt.txt` with Claude Opus 4.6 and
send your draft as the user message.

Convenient built-in path: use the explicit OpenAI-backed `rewrite` command.

```bash
OPENAI_API_KEY=... fellow-humans rewrite \
  --provider openai \
  --params @voice.json \
  --input draft.md \
  --write
```

This rewrites `draft.md` in place using the compiled prompt.

5. Tweak one axis and repeat:

- if the result is too stiff, try `register = "casual"`
- if it is too soft, try `pushback = "challenging"`
- if the preset is close but wrong in several ways, inspect the resolved JSON
  and then define a custom voice from scratch

This is the intended feedback loop:

- start from a preset
- inspect the resolved config
- rewrite a real draft
- change one or two axes
- rerun

## 30-Minute Pack Path

If you want one concrete pack-authoring workflow to start from, use this:

1. Create the scaffold:

```bash
fellow-humans pack init ./my-pack
```

This gives you:

```text
my-pack/
  fellow-humans-pack.toml
  structure/
    skepticism-mild-skeptical.md
    skepticism-skeptical.md
```

2. Replace the scaffold manifest with a minimal custom preset:

```toml
schema_version = 1

[[axis]]
id = "skepticism"
group = "structure"
applies_to = ["conversation"]
description = "How aggressively the voice pressure-tests claims."

[[axis.option]]
id = "mild-skeptical"
module = "structure/skepticism-mild-skeptical.md"

[[axis.option]]
id = "skeptical"
module = "structure/skepticism-skeptical.md"

[[preset]]
id = "reviewer"
description = "Direct reviewer who pressure-tests weak claims."
form = "conversation"

[preset.structure]
directness = "direct"
skepticism = "skeptical"
verbosity = "mild-terse"

[preset.tone]
register = "casual"
mode = "cerebral"
```

3. Edit the module text if needed:

- `structure/skepticism-mild-skeptical.md`
- `structure/skepticism-skeptical.md`

Those files are the actual prompt fragments that get injected when the axis is
selected.

4. Validate the pack:

```bash
fellow-humans pack validate ./my-pack
```

This checks the manifest, axis ids, preset ids, preset selections, and module
paths.

5. Test the preset end to end:

```bash
fellow-humans --pack ./my-pack '{"version":1,"preset":"reviewer"}'
```

6. Inspect the fully resolved config:

```bash
fellow-humans --pack ./my-pack --format json '{"version":1,"preset":"reviewer"}'
```

7. Test the custom axis directly without the preset:

```bash
fellow-humans --pack ./my-pack --format json \
  '{"version":1,"form":"conversation","structure":{"skepticism":"skeptical"}}'
```

This is the intended pack feedback loop:

- scaffold with `pack init`
- edit the manifest and module files
- run `pack validate`
- test a real preset or direct config with `--pack`
- refine the module text and rerun

The sections below are follow-up recipes. If you are new to the tool, start
with one of the two end-to-end paths above and come back here only when you
need a more specific task.

## Start Using `fellow-humans`

List the shipped presets:

```bash
fellow-humans --list
```

Emit a prompt from a preset:

```bash
fellow-humans '{"version":1,"preset":"mentor"}' > system-prompt.txt
```

Inspect the fully resolved config behind a preset:

```bash
fellow-humans --format json '{"version":1,"preset":"mentor"}'
```

If you want to see the valid axes and values before writing JSON:

```bash
fellow-humans catalog
```

## Create JSON From A Preset

Start with the smallest possible params file:

```json
{
  "version": 1,
  "preset": "mentor"
}
```

Then override only the axes you care about:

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

Check the resolved result:

```bash
fellow-humans --format json @voice.json
```

## Define A Voice From Scratch

If you do not want a preset, specify a `form` and the axes directly:

```json
{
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
}
```

You can inspect the canonical resolved form of any custom config:

```bash
fellow-humans --format json @voice.json
```

## Rewrite A File

For the best rewrite quality, emit the prompt first and use it with Claude
Opus 4.6:

```bash
fellow-humans @voice.json > system-prompt.txt
```

Then use `system-prompt.txt` as the system prompt and your draft as the user
message in Opus 4.6.

If you want the convenient all-in-one CLI path instead, use the built-in
OpenAI rewrite command:

Rewrite a file in place:

```bash
OPENAI_API_KEY=... fellow-humans rewrite \
  --provider openai \
  --params @voice.json \
  --input draft.md \
  --write
```

Rewrite stdin and keep path metadata for the model:

```bash
cat draft.md | OPENAI_API_KEY=... fellow-humans rewrite \
  --provider openai \
  --params @voice.json \
  --stdin \
  --path draft.md \
  --instruction "Tighten the prose but preserve meaning." \
  > rewritten.md
```

## Common Pack Edits

Use these patterns after you already have a pack scaffold.

### Add A Custom Preset

Add a `[[preset]]` entry to `fellow-humans-pack.toml`:

```toml
[[preset]]
id = "reviewer"
description = "Direct reviewer who pressure-tests weak claims."
form = "conversation"

[preset.structure]
directness = "direct"
pushback = "challenging"
verbosity = "mild-terse"

[preset.tone]
register = "casual"
mode = "cerebral"
```

### Add A Custom Axis

Add an axis to the manifest:

```toml
[[axis]]
id = "skepticism"
group = "structure"
applies_to = ["conversation"]
description = "How aggressively the voice pressure-tests claims."

[[axis.option]]
id = "mild-skeptical"
module = "structure/skepticism-mild-skeptical.md"

[[axis.option]]
id = "skeptical"
module = "structure/skepticism-skeptical.md"
```

Then create the referenced module files:

```text
my-pack/
  fellow-humans-pack.toml
  structure/
    skepticism-mild-skeptical.md
    skepticism-skeptical.md
```

## Generate Catalog Or Schema Output

Export the merged runtime catalog:

```bash
fellow-humans catalog
fellow-humans catalog --pack ./my-pack
```

Generate JSON Schema for editor support:

```bash
fellow-humans schema > fellow-humans.schema.json
fellow-humans schema --pack ./my-pack > fellow-humans.schema.json
```

Reference the schema from a params file:

```json
{
  "$schema": "./fellow-humans.schema.json",
  "version": 1,
  "preset": "mentor"
}
```
