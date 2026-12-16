//! Port of `CommandBlacklistTests.cs`, the setting half (`BLACKLIST_IDS`). The bar itself, in
//! the interaction dispatcher, arrives with `pavlov-discord` (M7).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use common::features;

const BARRED: u64 = 424_242_424_242_424_242;
const STRANGER: u64 = 555_000_000_000_000_001;

#[test]
fn blacklist_ids_reads_the_node_bots_separators() {
    // Spaces as well as commas, as the Node bot split it - "1 2" must not be one bad id.
    for value in [
        "424242424242424242 555000000000000001",
        "424242424242424242,555000000000000001",
        " 424242424242424242 ,\t555000000000000001 ",
    ] {
        assert_eq!(
            features(&[("BLACKLIST_IDS", value)]).barred_user_ids,
            [BARRED, STRANGER],
            "{value:?}"
        );
    }
}
