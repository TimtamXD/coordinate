use chrono::{Datelike, Duration, NaiveDateTime};

use crate::chores::model::{Cadence, Chore};

const LINE_END: &str = "\r\n";
const ICS_TIME: &str = "%Y%m%dT%H%M%S";
const SHORTEST_MONTH_DAYS: u32 = 28;

pub fn calendar_feed(calendar_name: &str, chores: &[Chore]) -> String {
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//Coordinate//Household chores//EN".to_string(),
        format!("X-WR-CALNAME:{}", escape_text(calendar_name)),
    ];
    for chore in chores.iter().filter(|chore| belongs_in_calendar(chore)) {
        lines.extend(chore_event(chore));
    }
    lines.push("END:VCALENDAR".to_string());
    lines.join(LINE_END) + LINE_END
}

fn belongs_in_calendar(chore: &Chore) -> bool {
    let is_finished_one_off = chore.cadence == Cadence::Once && chore.done_at.is_some();
    chore.starts_at.is_some() && !is_finished_one_off
}

fn chore_event(chore: &Chore) -> Vec<String> {
    let starts_at = chore.starts_at.unwrap_or_default();
    let ends_at = starts_at + Duration::minutes(i64::from(chore.minutes));
    let mut event = vec![
        "BEGIN:VEVENT".to_string(),
        format!("UID:{}@coordinate", chore.id),
        format!("DTSTAMP:{}", ics_time(starts_at)),
        format!("DTSTART:{}", ics_time(starts_at)),
        format!("DTEND:{}", ics_time(ends_at)),
        format!("SUMMARY:{}", escape_text(&chore.title)),
    ];
    if let Some(rule) = repeat_rule(chore) {
        event.push(format!("RRULE:{rule}"));
    }
    event.push("END:VEVENT".to_string());
    event
}

fn repeat_rule(chore: &Chore) -> Option<String> {
    let rule = match chore.cadence {
        Cadence::Once => return None,
        Cadence::Daily => "FREQ=DAILY".to_string(),
        Cadence::Weekly => "FREQ=WEEKLY".to_string(),
        Cadence::Fortnightly => "FREQ=WEEKLY;INTERVAL=2".to_string(),
        Cadence::Monthly => monthly_rule(chore.first_starts_at.or(chore.starts_at)?.day()),
    };
    Some(rule)
}

fn monthly_rule(anchor_day: u32) -> String {
    if anchor_day <= SHORTEST_MONTH_DAYS {
        return "FREQ=MONTHLY".to_string();
    }
    let possible_days: Vec<String> = (SHORTEST_MONTH_DAYS..=anchor_day)
        .map(|day| day.to_string())
        .collect();
    format!(
        "FREQ=MONTHLY;BYMONTHDAY={};BYSETPOS=-1",
        possible_days.join(",")
    )
}

fn ics_time(moment: NaiveDateTime) -> String {
    moment.format(ICS_TIME).to_string()
}

fn escape_text(text: &str) -> String {
    text.replace('\\', r"\\")
        .replace(';', r"\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
}
