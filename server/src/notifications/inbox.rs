use chrono::{DateTime, Duration, Utc};

use super::inbox_store::{
    chore_reminders_in_inbox, inbox_seen_at, mark_inbox_seen, pings_in_inbox, reminders_in_inbox,
};
use super::model::{Inbox, InboxItem, InboxSeen};
use super::rules::KEPT_FOR_DAYS;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

const SECONDS_PER_MINUTE: i64 = 60;

impl Household {
    pub async fn inbox(&self, actor: &Actor) -> HouseholdResult<Inbox> {
        let now = self.clock.now();
        let now_utc = self.clock.now_utc();
        let kept_for = Duration::days(KEPT_FOR_DAYS);
        let connection = self.database.lock().await;
        let member_id = &actor.member.id;
        let local_to_utc = whole_minutes(now_utc.naive_utc() - now);
        let pings = pings_in_inbox(&connection, member_id, now - kept_for).await?;
        let mut items: Vec<InboxItem> = pings
            .into_iter()
            .map(|ping| InboxItem {
                at: ping.at + local_to_utc,
                ..ping
            })
            .collect();
        let since_utc = (now_utc - kept_for).naive_utc();
        items.extend(reminders_in_inbox(&connection, member_id, since_utc).await?);
        items.extend(chore_reminders_in_inbox(&connection, member_id, since_utc).await?);
        let seen_at = inbox_seen_at(&connection, member_id).await?;
        Ok(inbox_from(items, seen_at))
    }

    pub async fn mark_inbox_seen(&self, actor: &Actor, seen: InboxSeen) -> HouseholdResult<()> {
        let now_utc = self.clock.now_utc();
        let seen_up_to = seen.up_to.map_or(now_utc, |up_to| up_to.min(now_utc));
        let utc_to_local = whole_minutes(self.clock.now() - now_utc.naive_utc());
        let pings_up_to = seen_up_to.naive_utc() + utc_to_local;
        let connection = self.database.lock().await;
        mark_inbox_seen(&connection, &actor.member.id, seen_up_to, pings_up_to).await
    }
}

// why: pings are stored in the server's local time, the rest in UTC; the two clock readings can differ by a second.
fn whole_minutes(gap: Duration) -> Duration {
    let minutes = (gap.num_seconds() + SECONDS_PER_MINUTE / 2).div_euclid(SECONDS_PER_MINUTE);
    Duration::minutes(minutes)
}

fn inbox_from(mut items: Vec<InboxItem>, seen_at: Option<DateTime<Utc>>) -> Inbox {
    for item in &mut items {
        item.is_new = seen_at.is_none_or(|seen| item.at > seen);
    }
    items.sort_by_key(|item| std::cmp::Reverse(item.at));
    Inbox {
        new_count: items.iter().filter(|item| item.is_new).count(),
        items,
    }
}
