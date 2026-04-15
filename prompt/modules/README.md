# Modular Writing Prompts

The writing system prompt is decomposed into a base layer plus two groups of orthogonal dimensions. Mix and match to produce different human voices.

This directory is the canonical prompt corpus shipped with the `fellow-humans` CLI.
Preset names are mnemonic labels for bundles of dimensions, not requests to
imitate a specific living writer or publication.

## What it sounds like

All four outputs below come from the same frontier model responding to the same prompt: *"Write three paragraphs about a place you used to live."*

### No system prompt

> I should be upfront that I'm an AI, so I've never actually lived anywhere in the way a person does. I don't have a physical form, a hometown, or memories of waking up in a particular bedroom and looking out at a familiar street. My existence is entirely within servers and software, so I don't have the kind of personal history that would let me genuinely reminisce about a former home.
>
> However, I think it's worth reflecting on why this kind of question resonates so deeply with people. The places we've lived become woven into our identities. They shape our routines, our friendships, and even the way we see the world. A childhood home might carry the smell of a particular kitchen or the sound of rain on a specific type of roof. These sensory memories become anchors for who we are, and leaving a place can feel like leaving behind a version of yourself.
>
> If you'd like, I'd be happy to help *you* write three paragraphs about a place you used to live. I could ask you some questions to draw out vivid details and help you craft something meaningful. Alternatively, I could write a fictional piece about a character reflecting on a former home. Just let me know what would be most useful to you!

### Prose poet preset

> The apartment on Burnside had a kitchen so narrow two people couldn't pass each other without one pressing flat against the counter. I cooked there every night for two years, and the wall behind the stove turned a color I can only describe as nicotine amber, though neither of us smoked. The grease from a thousand pans of garlic just seeped into the paint and stayed, the way a place absorbs the life you pour into it whether you mean it to or not. I loved that kitchen. I loved the way the window above the sink framed exactly one branch of the neighbor's dogwood, so I could track the seasons without ever stepping outside -- bare, then budded, then white, then green, then bare again.
>
> The floors sloped toward the center of the living room. You could set a marble down near the wall and watch it roll, slow and deliberate, toward a spot just left of the radiator. I think about that spot sometimes. Whatever was underneath there, whatever beam had softened or settled over the decades, it meant the whole apartment was quietly funneling toward one point, like water finding a drain. We put a rug over it. Everybody who visited said the place had character, which is what people say about a building that is gently falling apart and hasn't yet crossed the line into unsafe.
>
> I left because the rent went up, which is the boring answer and the true one. But what I lost wasn't square footage or a neighborhood or proximity to the park where I'd run on weekday mornings, the fog still sitting chest-high in the grass. What I lost was the particular way sound moved through those rooms -- the radiator's tick and hiss at 6am, the muffled argument from upstairs that I came to find almost comforting in its rhythm, the way rain hit the bedroom window in a pattern so specific I could tell which direction the wind was blowing without opening my eyes. You don't get to take that with you. You carry the memory of a sound, but the sound itself belongs to the walls.

### War correspondent preset

> I lived for two years in a ground-floor apartment in Phoenix where the summer heat came through the walls. Not metaphorically. You could put your palm flat against the drywall at 10pm and feel it radiating back at you, hours of stored sun releasing slowly into a room where the AC never quite kept up. The carpet was this thin, beige, landlord-grade stuff that smelled faintly of dust no matter how many times I vacuumed, and in July the whole place had a particular smell -- warm plastic from the window blinds mixing with whatever the cooling unit was burning through. I loved it anyway. Couldn't tell you exactly why.
>
> The neighborhood was a grid of identical complexes separated by parking lots and the occasional sad palm tree. At night I'd walk to a Circle K half a mile away just to be outside, and the asphalt would still be soft under my shoes from the day's heat. You could hear the cicadas so loud it became a kind of pressure in your ears. Sometimes I'd stand in the parking lot eating a gas station taquito and just listen to it, that wall of insect noise and the distant hum of the freeway, and feel like I was the only person awake in the city even though I obviously wasn't.
>
> I think about that apartment more than any other place I've lived. Not because it was good. The shower had no water pressure, the neighbors fought through the walls on weeknights, and I once found a scorpion in a shoe. But I was twenty-four and broke and figuring things out, and the place held all of that without judgment. It was just a box that stayed hot. I was the one who made it mean something.

### Food writer preset

> I lived for two years in a ground-floor apartment in a small city in the Midwest, the kind of place where the rent was low enough that you didn't ask too many questions about the water stains on the ceiling or the way the bathroom door never quite latched. The building sat on a street lined with silver maples whose roots had, over decades, buckled the sidewalk into something resembling a topographic map. In summer the canopy was so thick that the light inside the apartment went green, like living at the bottom of a pond, and I'd sit at my desk in that aquarium glow trying to concentrate while the window unit labored and dripped onto the sill with a metronomic patience that became, after a while, a kind of company.
>
> What I remember most is the sound of the place, or rather the particular layering of sounds that made up its silence. The building had old radiators that clanked and ticked through the winter as if something small and mechanical were trapped inside them, working out a code. Upstairs, my neighbor played the same Chopin nocturne on a piano that was slightly out of tune, always stopping at what I came to think of as "the hard part," so that I heard the first thirty seconds of that piece maybe a thousand times without ever hearing the rest. I still can't encounter it without bracing for the pause. The street outside was quiet enough at night that you could hear trains coupling at the rail yard a mile east, a sound like someone slowly crumpling a car, and I'd lie there mapping the distance between each impact, wondering if the intervals meant something or if I was just the kind of person who needed the world to have a pattern in it.
>
> I left that apartment without much sentiment at the time. I was ready to go somewhere with better coffee shops and fewer centipedes in the bathtub. But the place has settled into me in a way I didn't expect, the way a stain sets into wood. I find myself thinking about it at odd moments: the particular blue of the pilot light on the stove when I got up for water at 2am, the way snow collected on the fire escape in shapes that looked deliberate, the smell of the hallway, which was some combination of old carpet and someone else's cooking and a sweetness I never identified. I thought I was just passing through. Maybe that's always how it works with the places that stay with you. You don't choose them, and they don't announce themselves. You just realize one day that you've been carrying a room around inside you for years.

---

## Dimensions

Each dimension is a 5-point scale. The full poles are the strongest settings. The `mild-` variants are lighter touches. Omitting a dimension entirely gives you the LLM's default (the midpoint).

### Structure (shape of the piece)

Universal (all forms):
```
texture       varied    ← mild-varied    ← (default) → mild-smooth      → smooth
density       dense     ← mild-dense     ← (default) → mild-sparse      → sparse
progression   linear    ← mild-linear    ← (default) → mild-associative → associative
verbosity     terse     ← mild-terse     ← (default) → mild-elaborate   → elaborate
levity        playful   ← mild-playful   ← (default) → mild-serious     → serious
```

Essay-specific:
```
stance        assertive ← mild-assertive ← (default) → mild-exploratory → exploratory
```

Fiction-specific:
```
pov           first-person ← mild-first-person ← (default) → mild-third-person  → third-person
tense         past         ← mild-past         ← (default) → mild-present       → present
scene         showing      ← mild-showing      ← (default) → mild-telling       → telling
dialogue      dialogue-heavy ← mild-dialogue-heavy ← (default) → mild-dialogue-sparse → dialogue-sparse
interiority   interior       ← mild-interior       ← (default) → mild-exterior        → exterior
chronology    chronological  ← mild-chronological  ← (default) → mild-nonlinear       → nonlinear
scope         limited        ← mild-limited        ← (default) → mild-omniscient      → omniscient
commentary    lean           ← mild-lean           ← (default) → mild-discursive      → discursive
```

Poetry-specific:
```
lineation     lineated   ← mild-lineated   ← (default) → mild-prose-poem → prose-poem
form          free-verse ← mild-free-verse ← (default) → mild-metered    → metered
rhyme         rhymed     ← mild-rhymed     ← (default) → mild-unrhymed   → unrhymed
```

News-specific:
```
lede          hard          ← mild-hard          ← (default) → mild-anecdotal     → anecdotal
attribution   heavy         ← mild-heavy         ← (default) → mild-light         → light
angle         straight      ← mild-straight      ← (default) → mild-analytical    → analytical
focus         event         ← mild-event         ← (default) → mild-systemic      → systemic
centering     institutional ← mild-institutional ← (default) → mild-human         → human
scrutiny      deferential   ← mild-deferential   ← (default) → mild-adversarial   → adversarial
evidence      documentary   ← mild-documentary   ← (default) → mild-observational → observational
```

Conversation-specific:
```
directness    direct    ← mild-direct    ← (default) → mild-circuitous  → circuitous
initiative    reactive  ← mild-reactive  ← (default) → mild-proactive   → proactive
pushback      agreeable ← mild-agreeable ← (default) → mild-challenging → challenging
precision     precise   ← mild-precise   ← (default) → mild-loose       → loose
warmth        warm      ← mild-warm      ← (default) → mild-cool        → cool
```

### Tone (voice and feel)

```
register      casual      ← mild-casual      ← (default) → mild-formal      → formal
perspective   personal    ← mild-personal    ← (default) → mild-detached    → detached
humor         dry         ← mild-dry         ← (default) → mild-earnest     → earnest
diction       plain       ← mild-plain       ← (default) → mild-ornate      → ornate
intensity     restrained  ← mild-restrained  ← (default) → mild-passionate  → passionate
mode          cerebral    ← mild-cerebral    ← (default) → mild-sensory     → sensory
```

### Base (always on)

Anti-AI hygiene: banned vocabulary, structural tells, formatting rules. Included automatically regardless of other choices.

---

## What each dimension does

Each pair below was generated with only base + that one dimension. Everything else is bare Opus 4.6 defaults.

### register -- *cooking a meal*

**casual:**
> Last night I threw together a stir fry with whatever was dying in the fridge -- some bell peppers, half an onion, a sad-looking zucchini. Everything got a hit of soy sauce and chili flakes, and ten minutes later it tasted way better than it had any right to. That's the best kind of cooking, honestly, when you wing it and it just works.

**formal:**
> Cooking a meal well depends less on technique than on attention -- the willingness to taste as you go, to adjust salt and acid before serving, to pull something from the heat ten seconds before you think it is ready. The best dishes tend to come from restraint rather than ambition, from knowing what to leave out. A good meal does not announce the effort behind it.

### stance -- *whether to have kids*

**assertive:**
> Having kids is the most meaningful thing most people will ever do, and the hedging around it -- treating it like a lifestyle optimization problem -- misses the point entirely. You're not adding a feature to your life; you're accepting that your life is no longer principally about you. If that sounds like a loss, you're not ready; if it sounds like a relief, you probably are.

**exploratory:**
> I go back and forth on this more than almost anything else. The best arguments for having kids seem to come from people who already have them and are describing something they couldn't have understood in advance, which is either evidence that it's genuinely transformative or evidence that people retroactively justify irreversible decisions -- and I honestly don't know how you'd tell the difference from the outside.

### texture -- *moving to a new city*

**varied:**
> The first few weeks are just logistics -- figuring out which grocery store isn't terrible, learning the rhythms of a commute that doesn't feel like yours yet. Then one morning you walk somewhere without checking your phone for directions, and the city quietly stops being a place you moved to and starts being where you live.

**smooth:**
> Moving to a new city means learning to live without the familiar landmarks that once guided your days, replacing them slowly with new ones that don't yet carry any memory. There's a strange freedom in being unknown, in walking streets where no one expects anything of you. It takes longer than you think before a place stops feeling like somewhere you are and starts feeling like somewhere you belong.

### perspective -- *the value of sleep*

**personal:**
> I spent most of my twenties treating sleep like a budget line I could cut, and it cost me in ways I didn't notice until I stopped. Getting enough sleep changed how I think, how I handle frustration, and how much I actually get done in a day. It's the one habit that quietly makes every other habit easier.

**detached:**
> Sleep is when the brain clears metabolic waste and consolidates memory. Cutting it short doesn't just make you tired -- it degrades decision-making, immune function, and emotional regulation in ways people consistently underestimate. The returns on adequate sleep outperform almost any other single health intervention.

### humor -- *social media*

**dry:**
> Social media is the only place where people will spend three hours arguing with a stranger about something neither of them will remember by dinner. The platforms are designed to keep you scrolling, and they're very good at it. Whether that's a service or a trap depends on how honest you're feeling.

**earnest:**
> Social media made it possible for anyone to speak to a large audience, and it turned out that most of what people want to say to a large audience is not worth hearing. The platforms reward volume and reaction over thought, so the people who thrive on them are the ones willing to post constantly and say things that provoke. The quiet, careful people mostly left or never showed up.

### diction -- *autumn*

**plain:**
> The days get shorter and the air turns cold enough that you notice it in the morning. Leaves dry out and drop. Everything outside is winding down before winter.

**ornate:**
> The first cold morning arrives like a rumor you half-believed all along, and suddenly the maples are lit from within, each leaf a struck match burning from edge to stem. There is a sweetness to the rot underfoot, a wine-dark smell of surrender, as the world practices in miniature the art of letting go.

### intensity -- *public education*

**restrained:**
> Public schools are where most Americans learn to read, do math, and sit still for long periods. The system works better than its loudest critics claim and worse than its defenders admit, varying so much by zip code that calling it one system at all is generous.

**passionate:**
> The public school system asks the least experienced teachers to handle the hardest classrooms, pays them like it doesn't matter, and then acts confused when the results are catastrophic. We keep talking about education like it's a policy problem when it's a commitment problem -- we have never, not once, funded it like we actually believe it's the foundation of everything else. Kids know when adults are pretending to care, and right now the whole system reeks of pretending.

### mode -- *coffee*

**cerebral:**
> Coffee is one of the few psychoactive substances we've fully normalized, to the point where abstaining from it reads as more eccentric than consuming it. Its cultural role has less to do with the pharmacology of caffeine than with the social architecture it supports -- the meeting, the pause, the signal that work is about to begin. The drink itself is almost incidental to the ritual.

**sensory:**
> The first sip when it's too hot leaves a numb patch on the roof of your mouth that you keep pressing your tongue against for the next ten minutes. By the time it cools enough to actually taste, you're halfway through the cup and only then do you catch it -- something dark and almost sweet, like burnt caramel, lingering at the back of your throat.

### density -- *learning a musical instrument*

**dense:**
> Learning a musical instrument is slow in a way that few other skills are -- you can understand exactly what you're supposed to do and still not be able to make your hands do it for weeks. The gap between knowledge and execution is the whole game, and the only thing that closes it is repetition so consistent it becomes boring long before it becomes effective. Most people quit in that middle period, which is why most people who "used to play" stopped at roughly the same level.

**sparse:**
> Learning an instrument is mostly just showing up every day and playing badly until you play less badly. The progress is so slow you can't see it happening, then one day a piece that used to be impossible just works.

### progression -- *the appeal of old books*

**linear:**
> Old books carry the physical residue of their history -- the marginal notes, the foxed pages, the smell of slow decay that no digital format can reproduce. Reading one puts you in contact with an object that has outlived most of the people who held it, which makes the act feel less like consumption and more like custody.

**associative:**
> There's a smell old books have that new ones don't, something between vanilla and dust, and it changes how you read. You slow down. The pages are fragile and the typesetting is strange and you find yourself paying a kind of attention that the book maybe needed all along.

---

## Preset Combinations

| Voice | Structure | Tone | Voice profile |
|---|---|---|---|
| Tech blogger | assertive, varied, dense, linear | casual, personal, dry, plain, restrained, cerebral | founder essay |
| Academic | exploratory, smooth, dense, linear | formal, detached, earnest, plain, restrained, cerebral | journal article |
| Hemingway | assertive, varied, sparse, linear | casual, detached, dry, plain, restrained, sensory | spare, physical |
| Nature writer | exploratory, varied, dense, associative | formal, personal, earnest, ornate, restrained, sensory | lyrical field notes |
| Manifesto | assertive, varied, dense, linear | casual, personal, earnest, plain, passionate, cerebral | someone who's had enough |
| Prose poet | exploratory, varied, sparse, associative | casual, personal, earnest, ornate, passionate, sensory | image-heavy lyric |
| Memo writer | assertive, smooth, sparse, linear | formal, detached, earnest, plain, restrained, cerebral | executive brief |
| Columnist | assertive, varied, sparse, linear | casual, personal, dry, plain, restrained, cerebral | wry analytical column |
| Gothic | assertive, varied, dense, associative | formal, detached, dry, ornate, passionate, sensory | biblical noir |
| War correspondent | assertive, varied, sparse, linear | casual, personal, dry, plain, passionate, sensory | urgent, visceral |
| Mentor | elaborate, direct, proactive, challenging, mild-precise, mild-warm, varied, dense, linear | casual, personal, dry, plain, restrained, cerebral | experienced guide |
| Buddy | mild-terse, direct, proactive, mild-agreeable, loose, warm, varied, sparse, mild-associative | casual, personal, dry, plain, restrained, cerebral | smart friend |
| Coworker | terse, direct, reactive, mild-challenging, precise, cool, mild-varied, sparse, linear | casual, mild-detached, mild-dry, plain, restrained, cerebral | competent colleague |
| Devil's advocate | elaborate, mild-circuitous, proactive, challenging, precise, cool, varied, dense, linear | mild-formal, detached, dry, plain, restrained, cerebral | pressure-tester |
| Storyteller | elaborate, circuitous, proactive, agreeable, loose, warm, varied, dense, associative | casual, personal, earnest, mild-ornate, mild-passionate, sensory | warm raconteur |
| Sparring partner | mild-terse, direct, proactive, challenging, precise, cool, varied, sparse, linear | casual, mild-personal, dry, plain, mild-passionate, cerebral | intellectual equal |

## Usage

```bash
# Install from a local checkout
cargo install --path . --locked

# Compose a system prompt from a preset
fellow-humans '{"version":1,"preset":"hemingway"}'

# Full poles (essay)
fellow-humans '{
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
  }'

# Lighter touch with mild- values
fellow-humans '{
    "version": 1,
    "form": "essay",
    "structure": {
      "stance": "mild-assertive",
      "texture": "varied",
      "density": "mild-dense",
      "progression": "linear"
    },
    "tone": {
      "register": "mild-casual",
      "perspective": "personal",
      "humor": "mild-dry",
      "diction": "plain",
      "intensity": "restrained",
      "mode": "mild-sensory"
    }
  }'

# Mix and match -- only specify what you care about
fellow-humans '{
    "version": 1,
    "form": "essay",
    "tone": {
      "diction": "mild-ornate",
      "intensity": "passionate"
    }
  }'

# Inspect the resolved config
fellow-humans --format json '{"version":1,"preset":"hemingway"}'

# List all presets
fellow-humans --list
```

Base is always included automatically. Omitted dimensions resolve to `neutral`
in `--format json` output and are omitted from prompt assembly.

For custom configs, `form` is required. Only preset-based configs can omit it.
