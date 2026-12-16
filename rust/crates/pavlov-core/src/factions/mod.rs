//! Faction ladders and the rules the roster files cannot express (`Core/Factions`).
//!
//! A custom set loaded from `FACTIONS_PATH` can replace the built-in Civil War factions.

mod activity;
mod definition;
mod membership;
mod registry;
#[cfg(feature = "testing")]
pub mod testing;

pub use activity::{FactionActivity, FactionReport, InactiveMember, MemberActivity};
pub use definition::{FactionDefinition, FactionSet};
pub use membership::{MembershipDecision, MembershipOutcome, MembershipRules};
pub use registry::FactionRegistry;
