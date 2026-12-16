//! Custom faction fixtures for roster, rename, spawn and sub-class tests.

use std::sync::LazyLock;

use indexmap::IndexMap;

use super::{FactionDefinition, FactionSet};

fn files(pairs: &[(&str, &str)]) -> IndexMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

fn with_subclasses() -> FactionDefinition {
    FactionDefinition {
        name: "Sentinels".to_owned(),
        former_names: vec!["Vanguard".to_owned()],
        order: [
            "Cadet",
            "Scout",
            "Corporal",
            "Sergeant",
            "Lieutenant",
            "Captain",
            "Deputy Commander",
            "Commander",
        ]
        .map(str::to_owned)
        .to_vec(),
        default: "Cadet".to_owned(),
        spawn_file: "guardspawn.txt".to_owned(),
        rank_files: files(&[
            ("Cadet", "guardcadet.txt"),
            ("Scout", "guardscout.txt"),
            ("Corporal", "guardcorporal.txt"),
            ("Sergeant", "guardsergeant.txt"),
            ("Lieutenant", "guardlieutenant.txt"),
            ("Captain", "guardcaptain.txt"),
            ("Deputy Commander", "guarddeputychief.txt"),
            ("Commander", "guardchief.txt"),
        ]),
        subclasses: files(&[
            ("Medic", "guardmedic.txt"),
            ("Engineer", "guardengineer.txt"),
            ("Logistics", "guardlogistics.txt"),
            ("Signals", "guardsignals.txt"),
        ]),
    }
}

static LADDER: LazyLock<FactionSet> = LazyLock::new(|| FactionSet::of([with_subclasses()]));

/// The full-featured ladder: eight ranks, four sub-classes, a spawn file.
#[must_use]
pub fn ladder() -> &'static FactionSet {
    &LADDER
}

/// One faction of it, by name or former name.
#[must_use]
pub fn faction(name: Option<&str>) -> Option<&'static FactionDefinition> {
    LADDER.get(name)
}

fn legacy_guard() -> FactionDefinition {
    FactionDefinition {
        name: "Sentinels".to_owned(),
        former_names: vec!["Vanguard".to_owned()],
        order: [
            "Specialist",
            "Corporal",
            "Sergeant",
            "Lieutenant",
            "Captain",
            "Deputy Commander",
            "Commander",
        ]
        .map(str::to_owned)
        .to_vec(),
        default: "Specialist".to_owned(),
        spawn_file: String::new(),
        rank_files: files(&[
            ("Specialist", "specialist.txt"),
            ("Corporal", "corporal.txt"),
            ("Sergeant", "sergeant.txt"),
            ("Lieutenant", "lieutenant.txt"),
            ("Captain", "captain.txt"),
            ("Deputy Commander", "deputycommander.txt"),
            ("Commander", "commander.txt"),
        ]),
        subclasses: IndexMap::new(),
    }
}

static LEGACY_GUARD: LazyLock<FactionSet> = LazyLock::new(|| FactionSet::of([legacy_guard()]));

/// A rank-only custom faction using the previous ServerRoles file layout.
#[must_use]
pub fn legacy_guard_set() -> &'static FactionSet {
    &LEGACY_GUARD
}
