//! Port of the access half of `OwnerGuardTests.cs`: the compiled-in owner and configured master names. The fingerprint half is in `pavlov-core`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use pavlov_core::data::{MemoryBackend, SerializedStore};
use pavlov_core::time::SystemClock;
use pavlov_discord::access::{Access, RequiredAccess};
use pavlov_discord::caller::Caller;
use pavlov_host::moderation::{MasterNames, StoredMasterNames};

const PINNED_SUPER_OWNER_ID: u64 = 678_362_059_905_171_471;

const ALL: [RequiredAccess; 5] = [
    RequiredAccess::Public,
    RequiredAccess::FactionLeader,
    RequiredAccess::Mod,
    RequiredAccess::Admin,
    RequiredAccess::Owner,
];

fn store() -> Arc<SerializedStore> {
    Arc::new(SerializedStore::new(Arc::new(MemoryBackend::new())))
}

fn unconfigured() -> Access {
    Access::new(store(), [], []).unwrap()
}

#[test]
fn the_built_in_is_a_master_owner_with_nothing_configured() {
    let access = unconfigured();
    let owner = Caller::user(PINNED_SUPER_OWNER_ID);

    assert!(access.is_master_owner(&owner));
    assert!(access.is_super_owner(&owner));
    assert!(access.is_owner(&owner));
    assert_eq!(access.describe_access(&owner), "MASTER OWNER");
}

#[test]
fn the_built_in_passes_every_gate_with_no_guild_member() {
    let access = unconfigured();
    let owner = Caller::user(PINNED_SUPER_OWNER_ID);
    for required in ALL {
        assert!(
            access.allows(required, &owner),
            "built-in owner refused {required}"
        );
    }
}

#[test]
fn adding_the_built_in_does_not_promote_anybody_else() {
    // The guard widens authority by exactly one id.
    let access = unconfigured();
    assert!(!access.is_super_owner(&Caller::member(PINNED_SUPER_OWNER_ID + 1, 0, &[])));
    assert!(!access.is_owner(&Caller::member(PINNED_SUPER_OWNER_ID - 1, 0, &[])));
    assert!(!access.is_owner(&Caller::member(0, 0, &[])));
}

#[test]
fn an_empty_configuration_grants_no_master_names() {
    let masters = StoredMasterNames::new([], store(), Arc::new(SystemClock)).unwrap();

    assert!(masters.masters().is_empty());
    assert!(!masters.is_master("Player"));
}

#[test]
fn configured_master_names_are_trimmed_and_deduplicated() {
    let masters = StoredMasterNames::new(
        ["  OwnerAlias  ", "", "   ", "owneralias"],
        store(),
        Arc::new(SystemClock),
    )
    .unwrap();

    assert!(masters.is_master("  OWNERALIAS "));
    assert_eq!(masters.masters().len(), 1);
}

#[test]
fn nobody_else_becomes_a_master_owner() {
    let access = Access::new(store(), [42], [43]).unwrap();
    for id in [42, 43, PINNED_SUPER_OWNER_ID + 1] {
        assert!(!access.is_master_owner(&Caller::user(id)), "{id}");
    }
}
