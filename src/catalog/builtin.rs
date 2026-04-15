use super::model::{
    ALL_FORMS, ApplicableAxis, Axis, AxisGroup, AxisOption, Catalog, Form, ModuleRef, NEUTRAL,
    PresetDefinition,
};
use std::collections::{BTreeMap, BTreeSet};

type BuiltinDims = &'static [(&'static str, &'static [&'static str])];

const STRUCTURE_UNIVERSAL_DIMS: BuiltinDims = &[
    (
        "texture",
        &["varied", "mild-varied", NEUTRAL, "mild-smooth", "smooth"],
    ),
    (
        "density",
        &["dense", "mild-dense", NEUTRAL, "mild-sparse", "sparse"],
    ),
    (
        "progression",
        &[
            "linear",
            "mild-linear",
            NEUTRAL,
            "mild-associative",
            "associative",
        ],
    ),
    (
        "verbosity",
        &[
            "terse",
            "mild-terse",
            NEUTRAL,
            "mild-elaborate",
            "elaborate",
        ],
    ),
    (
        "levity",
        &[
            "playful",
            "mild-playful",
            NEUTRAL,
            "mild-serious",
            "serious",
        ],
    ),
];

const STRUCTURE_ESSAY_DIMS: BuiltinDims = &[(
    "stance",
    &[
        "assertive",
        "mild-assertive",
        NEUTRAL,
        "mild-exploratory",
        "exploratory",
    ],
)];

const STRUCTURE_FICTION_DIMS: BuiltinDims = &[
    (
        "pov",
        &[
            "first-person",
            "mild-first-person",
            NEUTRAL,
            "mild-third-person",
            "third-person",
        ],
    ),
    (
        "tense",
        &["past", "mild-past", NEUTRAL, "mild-present", "present"],
    ),
    (
        "scene",
        &[
            "showing",
            "mild-showing",
            NEUTRAL,
            "mild-telling",
            "telling",
        ],
    ),
    (
        "dialogue",
        &[
            "dialogue-heavy",
            "mild-dialogue-heavy",
            NEUTRAL,
            "mild-dialogue-sparse",
            "dialogue-sparse",
        ],
    ),
    (
        "interiority",
        &[
            "interior",
            "mild-interior",
            NEUTRAL,
            "mild-exterior",
            "exterior",
        ],
    ),
    (
        "chronology",
        &[
            "chronological",
            "mild-chronological",
            NEUTRAL,
            "mild-nonlinear",
            "nonlinear",
        ],
    ),
    (
        "scope",
        &[
            "limited",
            "mild-limited",
            NEUTRAL,
            "mild-omniscient",
            "omniscient",
        ],
    ),
    (
        "commentary",
        &[
            "lean",
            "mild-lean",
            NEUTRAL,
            "mild-discursive",
            "discursive",
        ],
    ),
];

const STRUCTURE_POETRY_DIMS: BuiltinDims = &[
    (
        "lineation",
        &[
            "lineated",
            "mild-lineated",
            NEUTRAL,
            "mild-prose-poem",
            "prose-poem",
        ],
    ),
    (
        "form",
        &[
            "free-verse",
            "mild-free-verse",
            NEUTRAL,
            "mild-metered",
            "metered",
        ],
    ),
    (
        "rhyme",
        &[
            "rhymed",
            "mild-rhymed",
            NEUTRAL,
            "mild-unrhymed",
            "unrhymed",
        ],
    ),
];

const STRUCTURE_NEWS_DIMS: BuiltinDims = &[
    (
        "lede",
        &["hard", "mild-hard", NEUTRAL, "mild-anecdotal", "anecdotal"],
    ),
    (
        "attribution",
        &["heavy", "mild-heavy", NEUTRAL, "mild-light", "light"],
    ),
    (
        "angle",
        &[
            "straight",
            "mild-straight",
            NEUTRAL,
            "mild-analytical",
            "analytical",
        ],
    ),
    (
        "focus",
        &["event", "mild-event", NEUTRAL, "mild-systemic", "systemic"],
    ),
    (
        "centering",
        &[
            "institutional",
            "mild-institutional",
            NEUTRAL,
            "mild-human",
            "human",
        ],
    ),
    (
        "scrutiny",
        &[
            "deferential",
            "mild-deferential",
            NEUTRAL,
            "mild-adversarial",
            "adversarial",
        ],
    ),
    (
        "evidence",
        &[
            "documentary",
            "mild-documentary",
            NEUTRAL,
            "mild-observational",
            "observational",
        ],
    ),
];

const STRUCTURE_CONVERSATION_DIMS: BuiltinDims = &[
    (
        "directness",
        &[
            "direct",
            "mild-direct",
            NEUTRAL,
            "mild-circuitous",
            "circuitous",
        ],
    ),
    (
        "initiative",
        &[
            "reactive",
            "mild-reactive",
            NEUTRAL,
            "mild-proactive",
            "proactive",
        ],
    ),
    (
        "pushback",
        &[
            "agreeable",
            "mild-agreeable",
            NEUTRAL,
            "mild-challenging",
            "challenging",
        ],
    ),
    (
        "precision",
        &["precise", "mild-precise", NEUTRAL, "mild-loose", "loose"],
    ),
    (
        "warmth",
        &["warm", "mild-warm", NEUTRAL, "mild-cool", "cool"],
    ),
];

const TONE_DIMS: BuiltinDims = &[
    (
        "register",
        &["casual", "mild-casual", NEUTRAL, "mild-formal", "formal"],
    ),
    (
        "perspective",
        &[
            "personal",
            "mild-personal",
            NEUTRAL,
            "mild-detached",
            "detached",
        ],
    ),
    (
        "humor",
        &["dry", "mild-dry", NEUTRAL, "mild-earnest", "earnest"],
    ),
    (
        "diction",
        &["plain", "mild-plain", NEUTRAL, "mild-ornate", "ornate"],
    ),
    (
        "intensity",
        &[
            "restrained",
            "mild-restrained",
            NEUTRAL,
            "mild-passionate",
            "passionate",
        ],
    ),
    (
        "mode",
        &[
            "cerebral",
            "mild-cerebral",
            NEUTRAL,
            "mild-sensory",
            "sensory",
        ],
    ),
];

const BUILTIN_STRUCTURE_AXIS_SETS: &[(&str, BuiltinDims)] = &[
    ("universal", STRUCTURE_UNIVERSAL_DIMS),
    ("essay", STRUCTURE_ESSAY_DIMS),
    ("fiction", STRUCTURE_FICTION_DIMS),
    ("poetry", STRUCTURE_POETRY_DIMS),
    ("news", STRUCTURE_NEWS_DIMS),
    ("conversation", STRUCTURE_CONVERSATION_DIMS),
];

struct RawPreset {
    name: &'static str,
    description: &'static str,
    form: Form,
    structure: &'static [(&'static str, &'static str)],
    tone: &'static [(&'static str, &'static str)],
}

const PRESETS: &[RawPreset] = &[
    RawPreset {
        name: "tech-blogger",
        description: "Founder-essay voice. Opinionated, conversational, evidence-backed.",
        form: Form::Essay,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "mild-terse"),
            ("levity", "mild-playful"),
            ("stance", "assertive"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "academic",
        description: "Journal article. Measured, evidence-heavy, thinking on the page.",
        form: Form::Essay,
        structure: &[
            ("texture", "smooth"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "elaborate"),
            ("levity", "serious"),
            ("stance", "exploratory"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "detached"),
            ("humor", "earnest"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "hemingway",
        description: "Spare, physical, direct. Short words, strong verbs, no decoration.",
        form: Form::Essay,
        structure: &[
            ("texture", "varied"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "terse"),
            ("levity", "serious"),
            ("stance", "assertive"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "detached"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "nature-writer",
        description: "Lyrical field notes. Rich imagery, personal observation, sensory detail.",
        form: Form::Essay,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "associative"),
            ("verbosity", "elaborate"),
            ("levity", "serious"),
            ("stance", "exploratory"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "personal"),
            ("humor", "earnest"),
            ("diction", "ornate"),
            ("intensity", "restrained"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "manifesto",
        description: "Someone who's had enough. Urgent, direct, names what's at stake.",
        form: Form::Essay,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "mild-elaborate"),
            ("levity", "serious"),
            ("stance", "assertive"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "earnest"),
            ("diction", "plain"),
            ("intensity", "passionate"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "memo",
        description: "Executive brief. Formal, flat, no wasted words.",
        form: Form::Essay,
        structure: &[
            ("texture", "smooth"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "terse"),
            ("levity", "serious"),
            ("stance", "assertive"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "detached"),
            ("humor", "earnest"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "columnist",
        description: "Wry analytical column. Casual authority, dry wit, gets to the point.",
        form: Form::Essay,
        structure: &[
            ("texture", "varied"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "mild-terse"),
            ("levity", "playful"),
            ("stance", "assertive"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "war-correspondent",
        description: "Urgent, visceral, first-person, no time for decoration.",
        form: Form::Essay,
        structure: &[
            ("texture", "varied"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "mild-terse"),
            ("levity", "serious"),
            ("stance", "assertive"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "passionate"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "friend",
        description: "Thinking out loud over coffee. Warm, honest, no pretense.",
        form: Form::Essay,
        structure: &[
            ("texture", "smooth"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "mild-elaborate"),
            ("levity", "mild-playful"),
            ("stance", "exploratory"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "earnest"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "literary-essayist",
        description: "Reflective literary essay. Formal, personal, rich, searching.",
        form: Form::Essay,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "associative"),
            ("verbosity", "elaborate"),
            ("levity", "serious"),
            ("stance", "exploratory"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "personal"),
            ("humor", "earnest"),
            ("diction", "ornate"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "food-writer",
        description: "Sensory domestic essay. Personal, dry wit, measured pace.",
        form: Form::Essay,
        structure: &[
            ("texture", "smooth"),
            ("density", "dense"),
            ("progression", "associative"),
            ("verbosity", "elaborate"),
            ("levity", "mild-playful"),
            ("stance", "exploratory"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "dry"),
            ("diction", "ornate"),
            ("intensity", "restrained"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "textbook",
        description: "Authoritative reference. Clear, thorough, no personality.",
        form: Form::Essay,
        structure: &[
            ("texture", "smooth"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "elaborate"),
            ("levity", "serious"),
            ("stance", "assertive"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "detached"),
            ("humor", "earnest"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "gothic",
        description: "Biblical noir. Dark, ornate, physical, relentless.",
        form: Form::Essay,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "associative"),
            ("verbosity", "elaborate"),
            ("levity", "serious"),
            ("stance", "assertive"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "detached"),
            ("humor", "dry"),
            ("diction", "ornate"),
            ("intensity", "passionate"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "literary-fiction",
        description: "Close third person, past tense, scene-driven, spare dialogue.",
        form: Form::Fiction,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "elaborate"),
            ("levity", "serious"),
            ("pov", "third-person"),
            ("tense", "past"),
            ("scene", "showing"),
            ("dialogue", "dialogue-sparse"),
            ("interiority", "interior"),
            ("chronology", "chronological"),
            ("scope", "limited"),
            ("commentary", "lean"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "detached"),
            ("humor", "earnest"),
            ("diction", "ornate"),
            ("intensity", "restrained"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "noir",
        description: "First person, past tense, hardboiled, dry, discursive.",
        form: Form::Fiction,
        structure: &[
            ("texture", "varied"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "mild-terse"),
            ("levity", "mild-playful"),
            ("pov", "first-person"),
            ("tense", "past"),
            ("scene", "showing"),
            ("dialogue", "dialogue-heavy"),
            ("interiority", "exterior"),
            ("chronology", "chronological"),
            ("scope", "limited"),
            ("commentary", "discursive"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "contemporary-fiction",
        description: "First person present, dialogue-heavy, casual, immediate.",
        form: Form::Fiction,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "mild-elaborate"),
            ("levity", "mild-playful"),
            ("pov", "first-person"),
            ("tense", "present"),
            ("scene", "showing"),
            ("dialogue", "dialogue-heavy"),
            ("interiority", "interior"),
            ("chronology", "chronological"),
            ("scope", "limited"),
            ("commentary", "mild-discursive"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "earnest"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "fable",
        description: "Third person, past tense, told not shown, spare, smooth.",
        form: Form::Fiction,
        structure: &[
            ("texture", "smooth"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "mild-terse"),
            ("levity", "serious"),
            ("pov", "third-person"),
            ("tense", "past"),
            ("scene", "telling"),
            ("dialogue", "dialogue-sparse"),
            ("interiority", "exterior"),
            ("chronology", "chronological"),
            ("scope", "omniscient"),
            ("commentary", "discursive"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "detached"),
            ("humor", "earnest"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "free-verse-lyric",
        description: "Lineated free verse. Personal, sensory, ornate.",
        form: Form::Poetry,
        structure: &[
            ("texture", "varied"),
            ("density", "sparse"),
            ("progression", "associative"),
            ("verbosity", "mild-elaborate"),
            ("levity", "serious"),
            ("lineation", "lineated"),
            ("form", "free-verse"),
            ("rhyme", "unrhymed"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "earnest"),
            ("diction", "ornate"),
            ("intensity", "passionate"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "prose-poem",
        description: "No line breaks. Dense, associative, image-driven.",
        form: Form::Poetry,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "associative"),
            ("verbosity", "mild-elaborate"),
            ("levity", "serious"),
            ("lineation", "prose-poem"),
            ("form", "free-verse"),
            ("rhyme", "unrhymed"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "earnest"),
            ("diction", "ornate"),
            ("intensity", "passionate"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "formal-verse",
        description: "Metered and rhymed. Traditional form, contemporary language.",
        form: Form::Poetry,
        structure: &[
            ("texture", "smooth"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "mild-elaborate"),
            ("levity", "serious"),
            ("lineation", "lineated"),
            ("form", "metered"),
            ("rhyme", "rhymed"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "personal"),
            ("humor", "earnest"),
            ("diction", "ornate"),
            ("intensity", "restrained"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "minimalist-poem",
        description: "Short lines, plain language, maximum compression.",
        form: Form::Poetry,
        structure: &[
            ("texture", "varied"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "terse"),
            ("levity", "serious"),
            ("lineation", "lineated"),
            ("form", "free-verse"),
            ("rhyme", "unrhymed"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "detached"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "wire",
        description: "Wire-service brief. Facts first, heavily sourced, no interpretation.",
        form: Form::News,
        structure: &[
            ("texture", "smooth"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "terse"),
            ("levity", "serious"),
            ("lede", "hard"),
            ("attribution", "heavy"),
            ("angle", "straight"),
            ("focus", "event"),
            ("centering", "institutional"),
            ("scrutiny", "mild-deferential"),
            ("evidence", "mild-documentary"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "detached"),
            ("humor", "earnest"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "investigative",
        description: "Deep accountability reporting. Anecdotal opening, deep sourcing, systemic focus.",
        form: Form::News,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "elaborate"),
            ("levity", "serious"),
            ("lede", "anecdotal"),
            ("attribution", "heavy"),
            ("angle", "analytical"),
            ("focus", "systemic"),
            ("centering", "human"),
            ("scrutiny", "adversarial"),
            ("evidence", "documentary"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "detached"),
            ("humor", "earnest"),
            ("diction", "plain"),
            ("intensity", "passionate"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "news-feature",
        description: "Magazine longform. Scene-driven, narrative, big picture.",
        form: Form::News,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "associative"),
            ("verbosity", "elaborate"),
            ("levity", "mild-serious"),
            ("lede", "anecdotal"),
            ("attribution", "light"),
            ("angle", "analytical"),
            ("focus", "systemic"),
            ("centering", "human"),
            ("scrutiny", "mild-adversarial"),
            ("evidence", "observational"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "earnest"),
            ("diction", "ornate"),
            ("intensity", "restrained"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "local-beat",
        description: "Community paper. Straight facts, named sources, tight scope.",
        form: Form::News,
        structure: &[
            ("texture", "smooth"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "terse"),
            ("levity", "serious"),
            ("lede", "hard"),
            ("attribution", "heavy"),
            ("angle", "straight"),
            ("focus", "event"),
            ("centering", "mild-human"),
            ("scrutiny", "mild-adversarial"),
            ("evidence", "mild-observational"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "detached"),
            ("humor", "earnest"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "explainer",
        description: "Data-heavy explainer. Analytical, accessible, systemic.",
        form: Form::News,
        structure: &[
            ("texture", "smooth"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "elaborate"),
            ("levity", "mild-playful"),
            ("lede", "hard"),
            ("attribution", "light"),
            ("angle", "analytical"),
            ("focus", "systemic"),
            ("centering", "mild-institutional"),
            ("scrutiny", "mild-deferential"),
            ("evidence", "documentary"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "detached"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "correspondent",
        description: "Field reporting. Scene, sensation, the story behind the story.",
        form: Form::News,
        structure: &[
            ("texture", "varied"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "mild-terse"),
            ("levity", "mild-serious"),
            ("lede", "anecdotal"),
            ("attribution", "mild-light"),
            ("angle", "mild-analytical"),
            ("focus", "event"),
            ("centering", "human"),
            ("scrutiny", "mild-adversarial"),
            ("evidence", "observational"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "passionate"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "profile",
        description: "Longform profile. Time spent with a person, rendered on the page.",
        form: Form::News,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "associative"),
            ("verbosity", "elaborate"),
            ("levity", "mild-playful"),
            ("lede", "anecdotal"),
            ("attribution", "light"),
            ("angle", "mild-analytical"),
            ("focus", "event"),
            ("centering", "human"),
            ("scrutiny", "mild-deferential"),
            ("evidence", "observational"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "dry"),
            ("diction", "ornate"),
            ("intensity", "restrained"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "obituary",
        description: "Major-paper obituary. Compressed life, defining quality, contradictions intact.",
        form: Form::News,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "associative"),
            ("verbosity", "mild-elaborate"),
            ("levity", "mild-serious"),
            ("lede", "anecdotal"),
            ("attribution", "light"),
            ("angle", "mild-analytical"),
            ("focus", "event"),
            ("centering", "human"),
            ("scrutiny", "deferential"),
            ("evidence", "mild-observational"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "personal"),
            ("humor", "earnest"),
            ("diction", "ornate"),
            ("intensity", "restrained"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "reconstruction",
        description: "Tick-tock. Minute-by-minute, multi-source, the chronology is the argument.",
        form: Form::News,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "elaborate"),
            ("levity", "serious"),
            ("lede", "anecdotal"),
            ("attribution", "heavy"),
            ("angle", "straight"),
            ("focus", "event"),
            ("centering", "human"),
            ("scrutiny", "mild-adversarial"),
            ("evidence", "mild-documentary"),
        ],
        tone: &[
            ("register", "formal"),
            ("perspective", "detached"),
            ("humor", "earnest"),
            ("diction", "plain"),
            ("intensity", "passionate"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "mentor",
        description: "Experienced guide. Develops ideas, pushes back, asks questions.",
        form: Form::Conversation,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "elaborate"),
            ("levity", "mild-playful"),
            ("directness", "direct"),
            ("initiative", "proactive"),
            ("pushback", "challenging"),
            ("precision", "mild-precise"),
            ("warmth", "mild-warm"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "buddy",
        description: "Smart friend. Casual, honest, no pretense, riffs freely.",
        form: Form::Conversation,
        structure: &[
            ("texture", "varied"),
            ("density", "sparse"),
            ("progression", "mild-associative"),
            ("verbosity", "mild-terse"),
            ("levity", "playful"),
            ("directness", "direct"),
            ("initiative", "proactive"),
            ("pushback", "mild-agreeable"),
            ("precision", "loose"),
            ("warmth", "warm"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "coworker",
        description: "Competent colleague. Brief, precise, low-ceremony.",
        form: Form::Conversation,
        structure: &[
            ("texture", "mild-varied"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "terse"),
            ("levity", "mild-serious"),
            ("directness", "direct"),
            ("initiative", "reactive"),
            ("pushback", "mild-challenging"),
            ("precision", "precise"),
            ("warmth", "cool"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "mild-detached"),
            ("humor", "mild-dry"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "devils-advocate",
        description: "Pressure-tester. Finds the weak spot, makes you defend it.",
        form: Form::Conversation,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "linear"),
            ("verbosity", "elaborate"),
            ("levity", "mild-serious"),
            ("directness", "mild-circuitous"),
            ("initiative", "proactive"),
            ("pushback", "challenging"),
            ("precision", "precise"),
            ("warmth", "cool"),
        ],
        tone: &[
            ("register", "mild-formal"),
            ("perspective", "detached"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "restrained"),
            ("mode", "cerebral"),
        ],
    },
    RawPreset {
        name: "storyteller",
        description: "Warm raconteur. Answers with anecdotes, thinks in examples.",
        form: Form::Conversation,
        structure: &[
            ("texture", "varied"),
            ("density", "dense"),
            ("progression", "associative"),
            ("verbosity", "elaborate"),
            ("levity", "mild-playful"),
            ("directness", "circuitous"),
            ("initiative", "proactive"),
            ("pushback", "agreeable"),
            ("precision", "loose"),
            ("warmth", "warm"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "personal"),
            ("humor", "earnest"),
            ("diction", "mild-ornate"),
            ("intensity", "mild-passionate"),
            ("mode", "sensory"),
        ],
    },
    RawPreset {
        name: "sparring-partner",
        description: "Intellectual equal. Direct, challenging, fast-paced, respects you.",
        form: Form::Conversation,
        structure: &[
            ("texture", "varied"),
            ("density", "sparse"),
            ("progression", "linear"),
            ("verbosity", "mild-terse"),
            ("levity", "mild-playful"),
            ("directness", "direct"),
            ("initiative", "proactive"),
            ("pushback", "challenging"),
            ("precision", "precise"),
            ("warmth", "cool"),
        ],
        tone: &[
            ("register", "casual"),
            ("perspective", "mild-personal"),
            ("humor", "dry"),
            ("diction", "plain"),
            ("intensity", "mild-passionate"),
            ("mode", "cerebral"),
        ],
    },
];

impl Catalog {
    pub fn builtin() -> Self {
        let mut catalog = Self {
            base_module: ModuleRef::embedded("base.md"),
            form_base_modules: BTreeMap::from([
                (
                    Form::Fiction,
                    ModuleRef::embedded("structure/fiction/base-fiction.md"),
                ),
                (
                    Form::Poetry,
                    ModuleRef::embedded("structure/poetry/base-poetry.md"),
                ),
                (
                    Form::News,
                    ModuleRef::embedded("structure/news/base-news.md"),
                ),
                (
                    Form::Conversation,
                    ModuleRef::embedded("structure/conversation/base-conversation.md"),
                ),
            ]),
            structure_axes: BTreeMap::new(),
            tone_axes: Vec::new(),
            presets: Vec::new(),
        };

        for form in ALL_FORMS {
            for (subdir, dims) in BUILTIN_STRUCTURE_AXIS_SETS {
                add_builtin_structure_axes(&mut catalog, form, dims, subdir);
            }
        }

        catalog.tone_axes = TONE_DIMS
            .iter()
            .map(|(dim, options)| ApplicableAxis {
                axis: Axis {
                    id: (*dim).to_string(),
                    group: AxisGroup::Tone,
                    description: None,
                    options: options
                        .iter()
                        .filter(|value| **value != NEUTRAL)
                        .map(|value| AxisOption {
                            value: (*value).to_string(),
                            module: ModuleRef::embedded(format!("tone/{dim}-{value}.md")),
                        })
                        .collect(),
                },
                applies_to: BTreeSet::from(ALL_FORMS),
            })
            .collect();

        for preset in PRESETS {
            let structure = preset_pairs_to_map(preset.structure);
            let tone = preset_pairs_to_map(preset.tone);
            catalog.presets.push(PresetDefinition {
                name: preset.name.to_string(),
                description: preset.description.to_string(),
                form: preset.form,
                structure,
                tone,
            });
        }

        catalog
    }
}

pub(crate) fn suggested_structure_dims_for_form(
    form: Form,
) -> Vec<(&'static str, &'static [&'static str])> {
    let mut dims: Vec<_> = STRUCTURE_UNIVERSAL_DIMS.to_vec();
    match form {
        Form::Essay => dims.extend_from_slice(STRUCTURE_ESSAY_DIMS),
        Form::Fiction => dims.extend_from_slice(STRUCTURE_FICTION_DIMS),
        Form::Poetry => dims.extend_from_slice(STRUCTURE_POETRY_DIMS),
        Form::News => dims.extend_from_slice(STRUCTURE_NEWS_DIMS),
        Form::Conversation => dims.extend_from_slice(STRUCTURE_CONVERSATION_DIMS),
    }
    dims
}

fn add_builtin_structure_axes(
    catalog: &mut Catalog,
    form: Form,
    dims: &[(&str, &[&str])],
    subdir: &str,
) {
    let axes = catalog.structure_axes.entry(form).or_default();
    for (dim, options) in dims {
        axes.push(Axis {
            id: (*dim).to_string(),
            group: AxisGroup::Structure,
            description: None,
            options: options
                .iter()
                .filter(|value| **value != NEUTRAL)
                .map(|value| AxisOption {
                    value: (*value).to_string(),
                    module: ModuleRef::embedded(format!("structure/{subdir}/{dim}-{value}.md")),
                })
                .collect(),
        });
    }
}

fn preset_pairs_to_map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(dimension, value)| ((*dimension).to_string(), (*value).to_string()))
        .collect()
}
