//! Workload registry: families, names, defaults, and deterministic generators.

/// A 64-slot block is the unit used by block iteration workloads.
pub const BLOCK_SLOTS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Dense,
    Modular,
    Sparse,
    Random,
    Grouped,
}

impl Layout {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "dense" => Some(Self::Dense),
            "modular" => Some(Self::Modular),
            "sparse" => Some(Self::Sparse),
            "random" => Some(Self::Random),
            "grouped" => Some(Self::Grouped),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dense => "dense",
            Self::Modular => "modular",
            Self::Sparse => "sparse",
            Self::Random => "random",
            Self::Grouped => "grouped",
        }
    }

    /// Default fragmentation fraction for sparse/random layouts.
    pub fn density(self) -> f32 {
        match self {
            Self::Dense | Self::Modular | Self::Grouped => 1.0,
            Self::Sparse | Self::Random => 0.5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkloadKind {
    SpawnEmpty,
    SpawnBundle,
    SpawnBatch,
    SpawnMixed,
    AddComponents,
    RemoveComponents,
    AddRemoveC2,
    DespawnAllEntities,
    DespawnFiltered50Pct,
    ReadComponents,
    ReadComponentsBlock,
    ReadFragmented,
    ReadFragmentedBlock,
    ReadFiltered,
    ReadOptional,
    ReadChanged,
    UnusedQuery,
    MultiQuery,
    WriteComponents,
    WriteComponentsBlock,
    IterDespawn10Pct,
    UpdateAndReap,
    ParWriteComponents,
    ParWriteHeavy,
    ParWriteHeavyBlock,
    ParReadHeavy,
    RandomEntityGet,
    RandomEntityWrite,
}

impl WorkloadKind {
    pub fn supports_types(self) -> bool {
        matches!(
            self,
            Self::SpawnBundle
                | Self::DespawnAllEntities
                | Self::ReadComponents
                | Self::ReadComponentsBlock
                | Self::WriteComponents
                | Self::WriteComponentsBlock
                | Self::ParWriteHeavy
                | Self::ParReadHeavy
        )
    }

    /// Fixed component arity, or `None` for variable-arity workloads.
    pub fn fixed_components(self) -> Option<usize> {
        match self {
            Self::SpawnEmpty => Some(0),
            Self::SpawnMixed => Some(4),
            Self::DespawnFiltered50Pct => Some(3),
            Self::AddRemoveC2
            | Self::DespawnAllEntities
            | Self::ReadFragmented
            | Self::ReadFragmentedBlock
            | Self::ReadFiltered
            | Self::ReadOptional
            | Self::ReadChanged
            | Self::MultiQuery
            | Self::IterDespawn10Pct
            | Self::UpdateAndReap
            | Self::RandomEntityGet
            | Self::RandomEntityWrite
            | Self::ReadComponentsBlock
            | Self::WriteComponentsBlock
            | Self::ParWriteComponents
            | Self::ParWriteHeavy
            | Self::ParWriteHeavyBlock
            | Self::ParReadHeavy => Some(2),
            Self::UnusedQuery => Some(1),
            _ => None,
        }
    }

    /// Supported component arities for variable-arity workloads.
    pub fn component_arities(self) -> Option<&'static [usize]> {
        match self {
            Self::SpawnBundle
            | Self::SpawnBatch
            | Self::AddComponents
            | Self::RemoveComponents
            | Self::ReadComponents => Some(C_1_2_4_8),
            Self::WriteComponents => Some(C_2_4_8),
            _ => None,
        }
    }

    pub fn is_block(self) -> bool {
        matches!(
            self,
            Self::ReadComponentsBlock
                | Self::ReadFragmentedBlock
                | Self::WriteComponentsBlock
                | Self::ParWriteHeavyBlock
        )
    }

    pub fn is_parallel(self) -> bool {
        matches!(
            self,
            Self::ParWriteComponents
                | Self::ParWriteHeavy
                | Self::ParWriteHeavyBlock
                | Self::ParReadHeavy
        )
    }

    pub fn supports_layout(self) -> bool {
        matches!(self, Self::ReadFragmented | Self::ReadFragmentedBlock)
    }
}

#[derive(Debug)]
pub struct WorkloadDef {
    pub family: &'static str,
    pub name: &'static str,
    pub kind: WorkloadKind,
    pub default_components: &'static [usize],
}

const C_ZERO: &[usize] = &[0];
const C_ONE: &[usize] = &[1];
const C_TWO: &[usize] = &[2];
const C_THREE: &[usize] = &[3];
const C_FOUR: &[usize] = &[4];
const C_1_2_4_8: &[usize] = &[1, 2, 4, 8];
const C_2_4_8: &[usize] = &[2, 4, 8];

macro_rules! def {
    ($family:literal, $name:literal, $kind:expr, $components:expr) => {
        WorkloadDef {
            family: $family,
            name: $name,
            kind: $kind,
            default_components: $components,
        }
    };
}

pub const WORKLOADS: &[WorkloadDef] = &[
    def!("creation", "spawn_empty", WorkloadKind::SpawnEmpty, C_ZERO),
    def!("creation", "spawn_bundle", WorkloadKind::SpawnBundle, C_1_2_4_8),
    def!("creation", "spawn_batch", WorkloadKind::SpawnBatch, C_1_2_4_8),
    def!("creation", "spawn_mixed", WorkloadKind::SpawnMixed, C_FOUR),
    def!("mutation", "add_components", WorkloadKind::AddComponents, C_1_2_4_8),
    def!("mutation", "remove_components", WorkloadKind::RemoveComponents, C_1_2_4_8),
    def!("mutation", "add_remove_c2", WorkloadKind::AddRemoveC2, C_TWO),
    def!("despawn", "despawn_all_entities", WorkloadKind::DespawnAllEntities, C_TWO),
    def!("despawn", "despawn_filtered_50pct", WorkloadKind::DespawnFiltered50Pct, C_THREE),
    def!("read", "read_components", WorkloadKind::ReadComponents, C_1_2_4_8),
    def!("read", "read_components_block", WorkloadKind::ReadComponentsBlock, C_TWO),
    def!("write", "write_components", WorkloadKind::WriteComponents, C_2_4_8),
    def!("write", "write_components_block", WorkloadKind::WriteComponentsBlock, C_TWO),
    def!("query", "read_fragmented", WorkloadKind::ReadFragmented, C_TWO),
    def!("query", "read_fragmented_block", WorkloadKind::ReadFragmentedBlock, C_TWO),
    def!("query", "read_filtered", WorkloadKind::ReadFiltered, C_TWO),
    def!("query", "read_optional", WorkloadKind::ReadOptional, C_TWO),
    def!("query", "unused_query", WorkloadKind::UnusedQuery, C_ONE),
    def!("query", "multi_query", WorkloadKind::MultiQuery, C_TWO),
    def!("tracking", "read_changed", WorkloadKind::ReadChanged, C_TWO),
    def!("structural_iter", "iter_despawn_10pct", WorkloadKind::IterDespawn10Pct, C_TWO),
    def!("structural_iter", "update_and_reap", WorkloadKind::UpdateAndReap, C_TWO),
    def!("parallel", "par_write_components", WorkloadKind::ParWriteComponents, C_TWO),
    def!("parallel", "par_write_heavy", WorkloadKind::ParWriteHeavy, C_TWO),
    def!("parallel", "par_write_heavy_block", WorkloadKind::ParWriteHeavyBlock, C_TWO),
    def!("parallel", "par_read_heavy", WorkloadKind::ParReadHeavy, C_TWO),
    def!("lookup", "random_entity_get", WorkloadKind::RandomEntityGet, C_TWO),
    def!("lookup", "random_entity_write", WorkloadKind::RandomEntityWrite, C_TWO),
];

pub fn families() -> Vec<&'static str> {
    let mut out = Vec::new();
    for def in WORKLOADS {
        if !out.contains(&def.family) {
            out.push(def.family);
        }
    }
    out
}

pub fn names(family: Option<&str>) -> Vec<&'static str> {
    WORKLOADS
        .iter()
        .filter(|def| family.is_none_or(|f| def.family == f))
        .map(|def| def.name)
        .collect()
}

/// Resolves `--family` / `--workload` against the registry.
pub fn select(
    family: Option<&str>,
    workload: Option<&str>,
) -> Result<Vec<&'static WorkloadDef>, String> {
    if let Some(family) = family
        && !families().contains(&family)
    {
        return Err(format!(
            "unknown family `{family}`; expected one of {}",
            families().join(", ")
        ));
    }

    if let Some(workload) = workload {
        let found = WORKLOADS
            .iter()
            .find(|def| def.name == workload)
            .ok_or_else(|| {
                format!(
                    "unknown workload `{workload}`; known names: {}",
                    names(family).join(", ")
                )
            })?;
        if let Some(family) = family
            && found.family != family
        {
            return Err(format!(
                "workload `{workload}` belongs to family `{}`, not `{family}`",
                found.family
            ));
        }
        return Ok(vec![found]);
    }

    Ok(WORKLOADS
        .iter()
        .filter(|def| family.is_none_or(|f| def.family == f))
        .collect())
}

pub fn find(name: &str) -> Option<&'static WorkloadDef> {
    WORKLOADS.iter().find(|def| def.name == name)
}

// --------------------------------------------------------------- generators

pub fn value(i: usize, k: usize) -> [f32; 2] {
    [i as f32, k as f32]
}

pub fn rand01(x: u64) -> f32 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z >> 40) as f32) / ((1u64 << 24) as f32)
}

pub fn present(layout: Layout, i: usize, k: usize, density: f32) -> bool {
    match layout {
        Layout::Dense => true,
        Layout::Modular => k == 0 || i.is_multiple_of(k + 1),
        Layout::Sparse => k == 0 || rand01((i as u64) << 8 | k as u64) < density,
        Layout::Random => rand01((i as u64) << 8 | k as u64) < density,
        Layout::Grouped => unreachable!("grouped layout is only for type-lane despawn"),
    }
}

pub fn shuffled(n: usize) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).collect();
    let mut s = 0x1234_5678_9ABC_DEF0u64;
    for i in (1..n).rev() {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let j = (s >> 33) as usize % (i + 1);
        v.swap(i, j);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_and_names_match_expected_set() {
        assert_eq!(
            families(),
            vec![
                "creation",
                "mutation",
                "despawn",
                "read",
                "write",
                "query",
                "tracking",
                "structural_iter",
                "parallel",
                "lookup",
            ]
        );
        assert_eq!(
            names(Some("parallel")),
            vec![
                "par_write_components",
                "par_write_heavy",
                "par_write_heavy_block",
                "par_read_heavy"
            ]
        );
        assert_eq!(
            names(Some("mutation")),
            vec![
                "add_components",
                "remove_components",
                "add_remove_c2",
            ]
        );
        assert_eq!(
            names(Some("despawn")),
            vec!["despawn_all_entities", "despawn_filtered_50pct"]
        );
        assert_eq!(
            names(Some("read")),
            vec!["read_components", "read_components_block"]
        );
        assert_eq!(
            names(Some("structural_iter")),
            vec!["iter_despawn_10pct", "update_and_reap"]
        );
        assert_eq!(
            names(Some("lookup")),
            vec!["random_entity_get", "random_entity_write"]
        );
    }

    #[test]
    fn family_filter_selects_only_that_family() {
        let selected = select(Some("write"), None).unwrap();
        assert_eq!(selected.len(), 2);
        assert!(selected.iter().all(|def| def.family == "write"));
    }

    #[test]
    fn workload_filter_selects_exactly_one() {
        let selected = select(Some("read"), Some("read_components")).unwrap();
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].kind, WorkloadKind::ReadComponents);
    }

    #[test]
    fn wrong_family_for_workload_is_an_error() {
        let error = select(Some("mutation"), Some("read_components")).unwrap_err();
        assert!(error.contains("belongs to family `read`"), "{error}");
    }

    #[test]
    fn unknown_family_is_an_error() {
        let error = select(Some("nope"), None).unwrap_err();
        assert!(error.contains("unknown family"), "{error}");
    }

    #[test]
    fn component_arities_match_definitions() {
        let c_1_2_4_8 = &[1usize, 2, 4, 8][..];
        let c_2_4_8 = &[2usize, 4, 8][..];
        for kind in [
            WorkloadKind::SpawnBundle,
            WorkloadKind::SpawnBatch,
            WorkloadKind::AddComponents,
            WorkloadKind::RemoveComponents,
            WorkloadKind::ReadComponents,
        ] {
            assert_eq!(kind.component_arities(), Some(c_1_2_4_8));
        }
        assert_eq!(WorkloadKind::WriteComponents.component_arities(), Some(c_2_4_8));
        for kind in [
            WorkloadKind::SpawnEmpty,
            WorkloadKind::SpawnMixed,
            WorkloadKind::AddRemoveC2,
            WorkloadKind::DespawnAllEntities,
            WorkloadKind::DespawnFiltered50Pct,
            WorkloadKind::ReadComponentsBlock,
            WorkloadKind::ReadFragmented,
            WorkloadKind::ReadFragmentedBlock,
            WorkloadKind::ReadFiltered,
            WorkloadKind::ReadOptional,
            WorkloadKind::ReadChanged,
            WorkloadKind::UnusedQuery,
            WorkloadKind::MultiQuery,
            WorkloadKind::WriteComponentsBlock,
            WorkloadKind::IterDespawn10Pct,
            WorkloadKind::UpdateAndReap,
            WorkloadKind::RandomEntityGet,
            WorkloadKind::RandomEntityWrite,
        ] {
            assert_eq!(kind.component_arities(), None);
        }
    }

    #[test]
    fn generator_is_deterministic() {
        let a = shuffled(32);
        let b = shuffled(32);
        assert_eq!(a, b);
        assert_eq!(a.len(), 32);
        assert!(present(Layout::Dense, 3, 2, 0.0));
        assert!(present(Layout::Dense, 3, 2, 1.0));
    }
}
