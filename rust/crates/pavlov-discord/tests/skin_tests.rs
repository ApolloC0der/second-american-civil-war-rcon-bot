//! Port of `SkinTests.cs`, the Discord half: the boards and the money commands in the guard
//! skin's words. The vocabulary itself is pinned in `pavlov-core`, `THEME` in `pavlov-config`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use pavlov_core::embed::palette;
use pavlov_core::skin::theme::brand_name;
use pavlov_core::skin::{civil_war, lore, theme};
use pavlov_discord::boards::cash_table;

#[test]
fn the_civil_war_skin_uses_the_new_brand() {
    assert_eq!(brand_name(), "Second American Civil War RCON bot");
    assert_eq!(
        theme::notice("x", None).brand(None).footer.as_deref(),
        Some("📡 Second American Civil War RCON bot")
    );
    assert_eq!(lore::amount(1250), "$1,250");
    assert_eq!(lore::head_count(12), "12 players");
    assert_eq!(lore::richest_heading(10), "Top 10 richest players");
    assert_eq!(palette::BLUE, 0x60_A5_FA);
}

#[test]
fn the_cash_table_is_headed_in_the_skins_words() {
    assert!(
        cash_table(&[("Alice".into(), 5)], 1000)
            .0
            .contains("Balance")
    );
}

#[test]
fn the_guard_bot_types_give_money_not_give_caps() {
    // The money commands take their names from the skin (the M8 commands read these).
    assert_eq!(civil_war().words.give_money_command, "givemoney");
    assert_eq!(civil_war().words.adjust_money_command, "adjustmoney");
}
