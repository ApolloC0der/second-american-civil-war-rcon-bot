//! Staff actions posted into Discord channels by id (C# `ChannelStaffLog.cs`): the channel
//! counterpart to `STAFF_WEBHOOK_URL`. Both can be set; a webhook works without the gateway,
//! a channel posts as the bot and moves without reissuing a URL.
//!

use std::sync::Arc;

use futures_util::future::BoxFuture;
use pavlov_core::embed::Embed;
use pavlov_core::skin::theme;
use pavlov_core::text::Sanitize;
use pavlov_core::time::EasternTime;
use pavlov_host::moderation::{ModAction, StaffLogSink};

use crate::post::ChannelPoster;

/// Where staff actions are published.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StaffLogChannels {
    /// General actions, and the fallback for everything else.
    pub moderation: Option<u64>,
    /// Bans, temp bans, unbans, auto bans.
    pub ban: Option<u64>,
}

impl StaffLogChannels {
    #[must_use]
    pub fn new(moderation: Option<u64>, ban: Option<u64>) -> Self {
        Self { moderation, ban }
    }

    #[must_use]
    pub fn any(&self) -> bool {
        self.moderation.is_some() || self.ban.is_some()
    }
}

/// By SUBSTRING, so a ban variant added later routes without anybody extending a list. The cost
/// of being wrong is a line in the wrong channel, which is why a substring is acceptable here.
#[must_use]
pub fn is_ban_action(action: &str) -> bool {
    action.to_ascii_lowercase().contains("ban")
}

/// The channel an action goes to, with the other staff channel as fallback.
#[must_use]
pub fn channel_for(action: &str, channels: &StaffLogChannels) -> Option<u64> {
    if is_ban_action(action) {
        channels.ban.or(channels.moderation)
    } else {
        channels.moderation.or(channels.ban)
    }
}

/// The embed one action becomes. Every field is attacker-influenced somewhere, so names go in
/// code spans (a player called "everyone" cannot read as a mention) and the reason is
/// flattened to one line (a newline cannot forge a field).
#[must_use]
pub fn build(action: &ModAction) -> Embed {
    let kind = Sanitize::message(Some(&action.action)).to_uppercase();
    let embed = if is_ban_action(&action.action) {
        if action.action.to_ascii_lowercase().starts_with("un") {
            theme::success(&kind, None)
        } else {
            theme::punishment(&format!("{} {kind}", theme::DENY), None)
        }
    } else {
        theme::notice(&kind, None)
    };
    let mut embed = embed
        .field(
            "Target",
            format!("`{}`", Sanitize::code(Some(&action.player))),
            true,
        )
        .field(
            "Staff",
            format!("`{}`", Sanitize::code(Some(&action.moderator))),
            true,
        );
    if let Some(reason) = action.reason.as_deref().filter(|r| !r.is_empty()) {
        embed = embed.field("Reason", Sanitize::message(Some(reason)), false);
    }
    embed.brand(Some(&format!(
        "{} Eastern",
        EasternTime::stamp(Some(action.at))
    )))
}

/// The sink.
pub struct ChannelStaffLog {
    target: Arc<dyn ChannelPoster>,
    channels: StaffLogChannels,
}

impl std::fmt::Debug for ChannelStaffLog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelStaffLog")
            .field("channels", &self.channels)
            .finish_non_exhaustive()
    }
}

impl ChannelStaffLog {
    #[must_use]
    pub fn new(target: Arc<dyn ChannelPoster>, channels: StaffLogChannels) -> Self {
        Self { target, channels }
    }

    /// At least one channel is configured.
    #[must_use]
    pub fn enabled(&self) -> bool {
        self.channels.any()
    }

    /// Post one action. NEVER FAILS: the audit record is already written, and a delivery
    /// problem must not read as a lost ban.
    pub async fn post_action(&self, action: &ModAction) {
        let Some(channel) = channel_for(&action.action, &self.channels) else {
            return;
        };
        if let Err(error) = self.target.send(channel, build(action), Vec::new()).await {
            tracing::warn!(action = %action.action, channel, %error, "could not post to the staff log channel");
        }
    }
}

impl StaffLogSink for ChannelStaffLog {
    fn post(&self, action: ModAction) -> BoxFuture<'_, ()> {
        Box::pin(async move { self.post_action(&action).await })
    }
}
