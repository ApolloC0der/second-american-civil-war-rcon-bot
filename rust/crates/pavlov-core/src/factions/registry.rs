//! The built-in factions and starter ranks for the Second American Civil War server.

use std::sync::LazyLock;

use indexmap::IndexMap;

use super::{FactionDefinition, FactionSet};

const STARTER_RANKS: [(&str, &str); 3] = [
    ("Recruit", "recruit"),
    ("Member", "member"),
    ("Leader", "leader"),
];

fn faction(name: &str, prefix: &str) -> FactionDefinition {
    FactionDefinition {
        name: name.to_owned(),
        order: STARTER_RANKS.map(|(rank, _)| rank.to_owned()).to_vec(),
        default: STARTER_RANKS[0].0.to_owned(),
        rank_files: STARTER_RANKS
            .into_iter()
            .map(|(rank, file)| (rank.to_owned(), format!("{prefix}_{file}.txt")))
            .collect(),
        spawn_file: String::new(),
        subclasses: IndexMap::new(),
        former_names: Vec::new(),
    }
}

static CIVIL_WAR: LazyLock<FactionSet> = LazyLock::new(|| {
    FactionSet::of([
        faction(FactionRegistry::FEDERAL_GOVERNMENT, "federal_government"),
        faction("Western Forces", "western_forces"),
        faction("Florida Alliance", "florida_alliance"),
        faction("New People's Army", "new_peoples_army"),
    ])
});

/// Namespace for the built-in faction set.
#[derive(Debug)]
pub struct FactionRegistry;

impl FactionRegistry {
    pub const FEDERAL_GOVERNMENT: &'static str = "Federal Government";
    pub const PRESET_NAMES: [&'static str; 1] = ["civil-war"];

    #[must_use]
    pub fn default_set() -> &'static FactionSet {
        &CIVIL_WAR
    }

    /// Resolve a configured preset. Unknown names are rejected at startup.
    #[must_use]
    pub fn preset(name: Option<&str>) -> Option<&'static FactionSet> {
        match name?.trim().to_ascii_lowercase().as_str() {
            "civil-war" | "default" | "builtin" | "built-in" => Some(Self::default_set()),
            _ => None,
        }
    }

    /// Whether the name selects the removed Fallout preset.
    #[must_use]
    pub fn is_removed_preset(name: Option<&str>) -> bool {
        name.is_some_and(|n| n.trim().eq_ignore_ascii_case("fallout"))
    }

    /// Look up one built-in faction by name.
    #[must_use]
    pub fn get(faction: Option<&str>) -> Option<&'static FactionDefinition> {
        Self::default_set().get(faction)
    }
}
