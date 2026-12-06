//! Benchmark matrix manifest (`matrix.toml`).

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    pub checklist_revision: String,
    pub protocol: Protocol,
    pub profile: Profile,
    pub environment: Environment,
    pub arms: Vec<Arm>,
}

/// Gate protocol sampling parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Protocol {
    pub samples: usize,
    pub min_samples: Option<usize>,
    pub warmup: usize,
    pub rounds: usize,
    pub max_round_ms: Option<u64>,
    pub slow_warmup_ms: Option<u64>,
}

/// Build profile recorded with the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    pub opt_level: u8,
    pub lto: bool,
    pub codegen_units: u16,
    pub target_cpu: String,
}

/// Host and allocator conditions recorded with the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Environment {
    pub allocator: String,
    pub pinned_core: usize,
}

/// One comparator or subject arm, pinned by version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arm {
    pub name: String,
    pub version: String,
    /// `subject` is under test; `gate` arms are denominator candidates;
    /// `reference` arms are reported without setting a denominator.
    pub role: String,
    pub capabilities: Capabilities,
}

pub const FROZEN_REVISIONS: &[&str] = &["v1", "v2"];

pub const ROLES: [&str; 3] = ["subject", "gate", "reference"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capabilities {
    pub storage_model: String,
    pub per_entity_add_remove: String,
    pub batch_operations: String,
    pub prepared_queries: String,
    pub filters: String,
    pub change_detection: String,
    pub sparse_support: String,
    pub entity_id_width: String,
    pub last_component_deletion: String,
    pub parallelism: String,
}

pub const CAPABILITY_KEYS: [&str; 10] = [
    "storage_model",
    "per_entity_add_remove",
    "batch_operations",
    "prepared_queries",
    "filters",
    "change_detection",
    "sparse_support",
    "entity_id_width",
    "last_component_deletion",
    "parallelism",
];

impl Capabilities {
    pub fn get(&self, key: &str) -> Option<&str> {
        Some(match key {
            "storage_model" => &self.storage_model,
            "per_entity_add_remove" => &self.per_entity_add_remove,
            "batch_operations" => &self.batch_operations,
            "prepared_queries" => &self.prepared_queries,
            "filters" => &self.filters,
            "change_detection" => &self.change_detection,
            "sparse_support" => &self.sparse_support,
            "entity_id_width" => &self.entity_id_width,
            "last_component_deletion" => &self.last_component_deletion,
            "parallelism" => &self.parallelism,
            _ => return None,
        })
    }

    pub fn csv(&self) -> String {
        CAPABILITY_KEYS
            .iter()
            .map(|key| format!("{key}={}", self.get(key).expect("known capability key")))
            .collect::<Vec<_>>()
            .join(";")
    }
}

fn parse_capabilities(
    table: &BTreeMap<String, Value>,
    index: usize,
) -> Result<Capabilities, String> {
    let value = |key: &str| {
        str_field(table, key).map_err(|e| format!("[[arms]] #{index}: capability {key}: {e}"))
    };
    Ok(Capabilities {
        storage_model: value("storage_model")?,
        per_entity_add_remove: value("per_entity_add_remove")?,
        batch_operations: value("batch_operations")?,
        prepared_queries: value("prepared_queries")?,
        filters: value("filters")?,
        change_detection: value("change_detection")?,
        sparse_support: value("sparse_support")?,
        entity_id_width: value("entity_id_width")?,
        last_component_deletion: value("last_component_deletion")?,
        parallelism: value("parallelism")?,
    })
}

impl Manifest {
    pub fn load(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read manifest {path}: {e}"))?;
        Self::parse(&text).map_err(|e| format!("{path}: {e}"))
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let doc = parse_document(text)?;

        let checklist_revision = root_str(&doc, "checklist_revision")?;

        let protocol = {
            let t = doc
                .tables
                .get("protocol")
                .ok_or_else(|| "missing [protocol] section".to_string())?;
            let protocol = Protocol {
                samples: usize_field(t, "samples")?,
                min_samples: opt_usize_field(t, "min_samples")?,
                warmup: usize_field(t, "warmup")?,
                rounds: usize_field(t, "rounds")?,
                max_round_ms: opt_u64_field(t, "max_round_ms")?,
                slow_warmup_ms: opt_u64_field(t, "slow_warmup_ms")?,
            };
            if protocol.samples == 0 {
                return Err("[protocol] samples must be >= 1".into());
            }
            if let Some(min_samples) = protocol.min_samples
                && (min_samples == 0 || min_samples > protocol.samples)
            {
                return Err("[protocol] min_samples must be in 1..=samples".into());
            }
            if let Some(ms) = protocol.max_round_ms
                && ms == 0
            {
                return Err("[protocol] max_round_ms must be >= 1".into());
            }
            if let Some(ms) = protocol.slow_warmup_ms
                && ms == 0
            {
                return Err("[protocol] slow_warmup_ms must be >= 1".into());
            }
            if protocol.rounds < 2 {
                return Err("[protocol] rounds must be >= 2 (one discarded warmup + measured)".into());
            }
            protocol
        };

        let profile = {
            let t = doc
                .tables
                .get("profile")
                .ok_or_else(|| "missing [profile] section".to_string())?;
            Profile {
                name: str_field(t, "name")?,
                opt_level: u8::try_from(int_field(t, "opt_level")?)
                    .map_err(|_| "[profile] opt_level out of range".to_string())?,
                lto: bool_field(t, "lto")?,
                codegen_units: u16::try_from(int_field(t, "codegen_units")?)
                    .map_err(|_| "[profile] codegen_units out of range".to_string())?,
                target_cpu: str_field(t, "target_cpu")?,
            }
        };

        let environment = {
            let t = doc
                .tables
                .get("environment")
                .ok_or_else(|| "missing [environment] section".to_string())?;
            Environment {
                allocator: str_field(t, "allocator")?,
                pinned_core: usize_field(t, "pinned_core")?,
            }
        };

        let mut arms = Vec::with_capacity(doc.arms.len());
        for (i, table) in doc.arms.iter().enumerate() {
            let name = str_field(table, "name").map_err(|e| format!("[[arms]] #{i}: {e}"))?;
            let version =
                str_field(table, "version").map_err(|e| format!("[[arms]] #{i}: {e}"))?;
            let role = match table.get("role") {
                Some(v) => v.as_str()?.to_string(),
                None => "gate".to_string(),
            };
            arms.push(Arm {
                name,
                version,
                role,
                capabilities: parse_capabilities(table, i)?,
            });
        }
        if arms.is_empty() {
            return Err("manifest has no [[arms]]".into());
        }

        let mut subjects = 0usize;
        let mut gates = 0usize;
        for (i, arm) in arms.iter().enumerate() {
            match arm.role.as_str() {
                "subject" => subjects += 1,
                "gate" => gates += 1,
                "reference" => {}
                other => {
                    return Err(format!(
                        "[[arms]] #{i} `{}` has unknown role `{other}`; expected one of {}",
                        arm.name,
                        ROLES.join(", ")
                    ));
                }
            }
        }
        match subjects {
            1 => {}
            0 => return Err("manifest must have exactly one `subject` arm; found none".into()),
            n => {
                return Err(format!(
                    "manifest must have exactly one `subject` arm; found {n}"
                ));
            }
        }
        if gates == 0 {
            return Err(
                "manifest must have at least one `gate` arm; only `gate` arms are denominator candidates"
                    .into(),
            );
        }

        Ok(Manifest {
            checklist_revision,
            protocol,
            profile,
            environment,
            arms,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Array(Vec<Value>),
}

impl Value {
    fn as_str(&self) -> Result<&str, String> {
        match self {
            Value::Str(s) => Ok(s),
            other => Err(format!("expected a string, found {other:?}")),
        }
    }

    fn as_i64(&self) -> Result<i64, String> {
        match self {
            Value::Int(i) => Ok(*i),
            other => Err(format!("expected an integer, found {other:?}")),
        }
    }

    fn as_bool(&self) -> Result<bool, String> {
        match self {
            Value::Bool(b) => Ok(*b),
            other => Err(format!("expected a boolean, found {other:?}")),
        }
    }
}

#[derive(Default)]
struct Document {
    root: BTreeMap<String, Value>,
    tables: BTreeMap<String, BTreeMap<String, Value>>,
    arms: Vec<BTreeMap<String, Value>>,
}

enum Section {
    Root,
    Table(String),
    Arm(usize),
}

fn parse_document(src: &str) -> Result<Document, String> {
    let mut doc = Document::default();
    let mut section = Section::Root;
    let mut lines = src.lines().enumerate();

    while let Some((lineno, raw)) = lines.next() {
        let line_no = lineno + 1;
        let line = strip_comment(raw).trim().to_string();
        if line.is_empty() {
            continue;
        }

        if line.starts_with("[[") {
            if !line.ends_with("]]") {
                return Err(format!("line {line_no}: malformed array table"));
            }
            let name = line[2..line.len() - 2].trim();
            if name != "arms" {
                return Err(format!("line {line_no}: unsupported array table [[{name}]]"));
            }
            doc.arms.push(BTreeMap::new());
            section = Section::Arm(doc.arms.len() - 1);
            continue;
        }

        if line.starts_with('[') {
            if !line.ends_with(']') {
                return Err(format!("line {line_no}: malformed section header"));
            }
            let name = line[1..line.len() - 1].trim().to_string();
            if name.is_empty() {
                return Err(format!("line {line_no}: empty section name"));
            }
            doc.tables.entry(name.clone()).or_default();
            section = Section::Table(name);
            continue;
        }

        let (key, rest) = line
            .split_once('=')
            .ok_or_else(|| format!("line {line_no}: expected `key = value`"))?;
        let key = key.trim().to_string();
        if key.is_empty() {
            return Err(format!("line {line_no}: empty key"));
        }

        let mut value_text = rest.trim().to_string();
        while !value_complete(&value_text) {
            let Some((_, next)) = lines.next() else {
                return Err(format!("line {line_no}: unterminated value for `{key}`"));
            };
            value_text.push(' ');
            value_text.push_str(strip_comment(next).trim());
        }
        let value =
            parse_value(&value_text).map_err(|e| format!("line {line_no}, `{key}`: {e}"))?;

        let table = match &section {
            Section::Root => &mut doc.root,
            Section::Table(name) => doc
                .tables
                .get_mut(name)
                .expect("section table was inserted above"),
            Section::Arm(i) => &mut doc.arms[*i],
        };
        if table.insert(key.clone(), value).is_some() {
            return Err(format!("line {line_no}: duplicate key `{key}`"));
        }
    }

    Ok(doc)
}

fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    for (i, ch) in line.char_indices() {
        match ch {
            '"' => in_string = !in_string,
            '#' if !in_string => return &line[..i],
            _ => {}
        }
    }
    line
}

fn value_complete(value: &str) -> bool {
    let mut in_string = false;
    let mut depth = 0usize;
    for ch in value.chars() {
        match ch {
            '"' => in_string = !in_string,
            '[' if !in_string => depth += 1,
            ']' if !in_string => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    !in_string && depth == 0
}

fn parse_value(text: &str) -> Result<Value, String> {
    let text = text.trim();
    if text.starts_with('[') {
        if !text.ends_with(']') {
            return Err("unterminated array".into());
        }
        let inner = &text[1..text.len() - 1];
        let mut items = Vec::new();
        for item in split_items(inner)? {
            if item.is_empty() {
                continue;
            }
            items.push(parse_scalar(&item)?);
        }
        Ok(Value::Array(items))
    } else {
        parse_scalar(text)
    }
}

fn split_items(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut in_string = false;
    for (i, ch) in text.char_indices() {
        match ch {
            '"' => in_string = !in_string,
            ',' if !in_string => {
                out.push(text[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    if in_string {
        return Err("unterminated string in array".into());
    }
    out.push(text[start..].trim().to_string());
    Ok(out)
}

fn parse_scalar(text: &str) -> Result<Value, String> {
    let text = text.trim();
    if text.starts_with('"') {
        if !text.ends_with('"') || text.len() < 2 {
            return Err("unterminated string".into());
        }
        return Ok(Value::Str(text[1..text.len() - 1].to_string()));
    }
    if text == "true" {
        return Ok(Value::Bool(true));
    }
    if text == "false" {
        return Ok(Value::Bool(false));
    }
    if let Ok(i) = text.parse::<i64>() {
        return Ok(Value::Int(i));
    }
    if let Ok(f) = text.parse::<f64>() {
        return Ok(Value::Float(f));
    }
    Err(format!("unsupported value `{text}`"))
}

fn root_value<'a>(doc: &'a Document, key: &str) -> Result<&'a Value, String> {
    doc.root
        .get(key)
        .ok_or_else(|| format!("missing root key `{key}`"))
}

fn root_str(doc: &Document, key: &str) -> Result<String, String> {
    root_value(doc, key)?.as_str().map(str::to_string)
}

fn field<'a>(table: &'a BTreeMap<String, Value>, key: &str) -> Result<&'a Value, String> {
    table
        .get(key)
        .ok_or_else(|| format!("missing key `{key}`"))
}

fn str_field(table: &BTreeMap<String, Value>, key: &str) -> Result<String, String> {
    field(table, key)?.as_str().map(str::to_string)
}

fn int_field(table: &BTreeMap<String, Value>, key: &str) -> Result<i64, String> {
    field(table, key)?.as_i64()
}

fn usize_field(table: &BTreeMap<String, Value>, key: &str) -> Result<usize, String> {
    usize::try_from(int_field(table, key)?)
        .map_err(|_| format!("key `{key}` must be a non-negative integer"))
}

fn opt_usize_field(table: &BTreeMap<String, Value>, key: &str) -> Result<Option<usize>, String> {
    let Some(value) = table.get(key) else {
        return Ok(None);
    };
    usize::try_from(value.as_i64()?)
        .map(Some)
        .map_err(|_| format!("key `{key}` must be a non-negative integer"))
}

fn opt_u64_field(table: &BTreeMap<String, Value>, key: &str) -> Result<Option<u64>, String> {
    let Some(value) = table.get(key) else {
        return Ok(None);
    };
    u64::try_from(value.as_i64()?)
        .map(Some)
        .map_err(|_| format!("key `{key}` must be a non-negative integer"))
}

fn bool_field(table: &BTreeMap<String, Value>, key: &str) -> Result<bool, String> {
    field(table, key)?.as_bool()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
checklist_revision = "v1"

[protocol]
samples = 30
warmup = 5
rounds = 4

[profile]
name = "release"
opt_level = 3
lto = false
codegen_units = 16
target_cpu = "generic"

[environment]
allocator = "system"
pinned_core = 2

[[arms]]
name = "nagara_ecs"
version = "0.1.0"
role = "subject"
storage_model = "IBH"
per_entity_add_remove = "yes"
batch_operations = "yes"
prepared_queries = "yes"
filters = "yes"
change_detection = "yes"
sparse_support = "yes"
entity_id_width = "64-bit"
last_component_deletion = "keeps empty entity"
parallelism = "yes"

[[arms]]
name = "hecs"
version = "0.11.2"
storage_model = "archetype"
per_entity_add_remove = "yes"
batch_operations = "yes"
prepared_queries = "yes"
filters = "yes"
change_detection = "yes"
sparse_support = "no"
entity_id_width = "64-bit"
last_component_deletion = "keeps empty entity"
parallelism = "no"
"#;

    #[test]
    fn parses_the_matrix_contract() {
        let m = Manifest::parse(SAMPLE).expect("manifest parses");
        assert_eq!(m.checklist_revision, "v1");
        assert_eq!(
            m.protocol,
            Protocol {
                samples: 30,
                min_samples: None,
                warmup: 5,
                rounds: 4,
                max_round_ms: None,
                slow_warmup_ms: None,
            }
        );
        assert_eq!(m.profile.name, "release");
        assert_eq!(m.environment.pinned_core, 2);
        assert_eq!(m.arms.len(), 2);
        assert_eq!(m.arms[0].name, "nagara_ecs");
        assert_eq!(m.arms[0].role, "subject");
        assert_eq!(m.arms[1].role, "gate");
    }

    #[test]
    fn requires_exactly_one_subject() {
        let none = SAMPLE.replace("role = \"subject\"", "role = \"gate\"");
        let err = Manifest::parse(&none).unwrap_err();
        assert!(err.contains("exactly one `subject`"), "{err}");

        let multiple = SAMPLE.replace(
            "name = \"hecs\"\nversion = \"0.11.2\"",
            "name = \"hecs\"\nversion = \"0.11.2\"\nrole = \"subject\"",
        );
        let err = Manifest::parse(&multiple).unwrap_err();
        assert!(err.contains("found 2"), "{err}");
    }

    #[test]
    fn rejects_unknown_roles() {
        let bad = SAMPLE.replace("role = \"subject\"", "role = \"denominator\"");
        let err = Manifest::parse(&bad).unwrap_err();
        assert!(err.contains("unknown role"), "{err}");
    }

    #[test]
    fn rejects_a_manifest_without_a_gate_denominator() {
        let no_gate = SAMPLE.replace(
            "name = \"hecs\"\nversion = \"0.11.2\"",
            "name = \"hecs\"\nversion = \"0.11.2\"\nrole = \"reference\"",
        );
        let err = Manifest::parse(&no_gate).unwrap_err();
        assert!(err.contains("at least one `gate`"), "{err}");
    }

    #[test]
    fn repository_manifest_parses() {
        let m = Manifest::parse(include_str!("../matrix.toml")).expect("matrix.toml parses");
        assert!(
            FROZEN_REVISIONS.contains(&m.checklist_revision.as_str()),
            "matrix.toml checklist_revision {:?} is not a frozen revision",
            m.checklist_revision
        );
        assert_eq!(m.checklist_revision, "v2");
        assert_eq!(m.protocol.samples, 30);
        assert_eq!(m.protocol.min_samples, Some(5));
        assert_eq!(m.protocol.warmup, 5);
        assert_eq!(m.protocol.rounds, 4);
        assert_eq!(m.protocol.max_round_ms, Some(1500));
        assert_eq!(m.protocol.slow_warmup_ms, Some(100));
        assert_eq!(
            m.arms.iter().map(|arm| arm.name.as_str()).collect::<Vec<_>>(),
            vec!["nagara_ecs", "hecs", "bevy_ecs", "shipyard", "flecs"]
        );
        let subjects: Vec<&str> = m
            .arms
            .iter()
            .filter(|arm| arm.role == "subject")
            .map(|arm| arm.name.as_str())
            .collect();
        assert_eq!(subjects, vec!["nagara_ecs"]);
        for arm in &m.arms {
            assert!(ROLES.contains(&arm.role.as_str()), "{} role", arm.name);
            let csv = arm.capabilities.csv();
            for key in CAPABILITY_KEYS {
                assert!(csv.contains(&format!("{key}=")), "{} missing {key}", arm.name);
            }
        }
    }

    #[test]
    fn rejects_missing_protocol_values() {
        let text = r#"
checklist_revision = "v1"
[protocol]
samples = 30
warmup = 5
[profile]
name = "release"
opt_level = 3
lto = false
codegen_units = 16
target_cpu = "generic"
[environment]
allocator = "system"
pinned_core = 2
[[arms]]
name = "hecs"
version = "0.11.2"
"#;
        let err = Manifest::parse(text).unwrap_err();
        assert!(err.contains("rounds"), "{err}");
    }

    #[test]
    fn rejects_arm_without_capability() {
        let text = r#"
checklist_revision = "v1"
[protocol]
samples = 1
warmup = 0
rounds = 4
[profile]
name = "release"
opt_level = 3
lto = false
codegen_units = 16
target_cpu = "generic"
[environment]
allocator = "system"
pinned_core = 2
[[arms]]
name = "hecs"
version = "0.11.2"
storage_model = "archetype"
per_entity_add_remove = "yes"
batch_operations = "yes"
prepared_queries = "yes"
filters = "yes"
change_detection = "yes"
sparse_support = "no"
entity_id_width = "64-bit"
last_component_deletion = "keeps empty entity"
"#;
        let err = Manifest::parse(text).unwrap_err();
        assert!(err.contains("parallelism"), "{err}");
    }

    #[test]
    fn rejects_duplicate_keys() {
        let text = r#"
checklist_revision = "a"
checklist_revision = "b"
"#;
        let err = Manifest::parse(text).unwrap_err();
        assert!(err.contains("duplicate"), "{err}");
    }

    #[test]
    fn rejects_invalid_min_samples() {
        let zero = SAMPLE.replace("samples = 30", "samples = 30\nmin_samples = 0");
        let err = Manifest::parse(&zero).unwrap_err();
        assert!(err.contains("min_samples"), "{err}");

        let too_high = SAMPLE.replace("samples = 30", "samples = 30\nmin_samples = 31");
        let err = Manifest::parse(&too_high).unwrap_err();
        assert!(err.contains("min_samples"), "{err}");
    }
}
