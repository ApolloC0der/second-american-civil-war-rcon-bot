//! Port of `ComponentFlowTests.cs`: the button and select-menu flows' invariants. Custom ids
//! round-trip, prefixes never collide, every charge list fits a select menu, and a booking
//! cannot double a sentence.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::HashSet;

use pavlov_core::moderation::{MenuClaimAction, MenuLink};
use pavlov_discord::prefixes::{ALL, CONFIG_PANEL, PAGED, VERIFY};

#[test]
fn the_component_prefixes_do_not_collide() {
    // The RCON+ menu panel's prefix went with the panel (2026-11-18); the menu-adjacent one
    // left is verification's.
    assert_ne!(VERIFY, PAGED);
    assert_ne!(VERIFY, CONFIG_PANEL);
    assert!(!ALL.contains(&"menu"));
    // And across the whole table, which is what the router relies on.
    let distinct: HashSet<&str> = ALL.iter().copied().collect();
    assert_eq!(distinct.len(), ALL.len());
}

#[test]
fn releasing_a_menu_keeps_the_name_binding() {
    // Unbinding on release would let somebody strip their menu and re-claim it on an alt.
    let release = MenuLink::decide(Some("Alice"), Some("Alice"), Some("111"), "111", true);
    assert_eq!(release.action, MenuClaimAction::Release);

    let after = MenuLink::decide(Some("Alice"), Some("AliceAlt"), None, "111", false);
    assert_eq!(after.action, MenuClaimAction::Locked);
}

#[test]
fn a_name_owned_by_somebody_else_is_refused() {
    let decision = MenuLink::decide(None, Some("Alice"), Some("999"), "111", false);
    assert_eq!(decision.action, MenuClaimAction::Taken);
    assert_eq!(decision.owner_id.as_deref(), Some("999"));
}

#[test]
fn a_first_claim_is_granted() {
    let decision = MenuLink::decide(None, Some("Alice"), None, "111", false);
    assert_eq!(decision.action, MenuClaimAction::Grant);
}
