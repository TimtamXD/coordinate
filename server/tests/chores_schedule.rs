use chrono::NaiveDateTime;
use coordinate::chores::model::Cadence;
use coordinate::chores::model::Chore;
use coordinate::chores::schedule::{fair_share, next_monthly, next_occurrence};

fn moment(text: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").expect("test time")
}

fn chore_for(assignee: &str, minutes: u32) -> Chore {
    Chore {
        id: format!("chore-{assignee}-{minutes}"),
        title: "Vacuum the lounge".into(),
        assignee_id: Some(assignee.into()),
        cadence: Cadence::Once,
        minutes,
        starts_at: Some(moment("2026-12-05 09:00")),
        done_at: None,
        created_by: "alex".into(),
        first_starts_at: None,
    }
}

#[test]
fn a_one_off_chore_does_not_come_back() {
    let next = next_occurrence(Cadence::Once, moment("2026-12-05 09:00"));

    assert_eq!(next, None);
}

#[test]
fn a_weekly_chore_comes_back_seven_days_later_at_the_same_time() {
    let next = next_occurrence(Cadence::Weekly, moment("2026-12-05 09:00"));

    assert_eq!(next, Some(moment("2026-12-12 09:00")));
}

#[test]
fn a_fortnightly_chore_comes_back_fourteen_days_later() {
    let next = next_occurrence(Cadence::Fortnightly, moment("2026-12-05 09:00"));

    assert_eq!(next, Some(moment("2026-12-19 09:00")));
}

#[test]
fn a_monthly_chore_on_the_31st_lands_on_the_last_day_of_a_shorter_month() {
    let next = next_occurrence(Cadence::Monthly, moment("2027-01-31 18:00"));

    assert_eq!(next, Some(moment("2027-02-28 18:00")));
}

#[test]
fn a_daily_chore_comes_back_tomorrow() {
    let next = next_occurrence(Cadence::Daily, moment("2026-12-31 19:00"));

    assert_eq!(next, Some(moment("2027-01-01 19:00")));
}

#[test]
fn fair_share_counts_each_persons_chores_and_minutes() {
    let chores = vec![
        chore_for("alex", 30),
        chore_for("alex", 20),
        chore_for("sam", 45),
    ];

    let shares = fair_share(&chores);

    let alex = shares
        .iter()
        .find(|share| share.member_id == "alex")
        .expect("alex share");
    let sam = shares
        .iter()
        .find(|share| share.member_id == "sam")
        .expect("sam share");
    assert_eq!(
        (alex.chores, alex.minutes, sam.chores, sam.minutes),
        (2, 50, 1, 45)
    );
}

#[test]
fn unassigned_chores_are_left_out_of_the_fair_share() {
    let mut unassigned = chore_for("alex", 30);
    unassigned.assignee_id = None;

    let shares = fair_share(&[unassigned]);

    assert!(shares.is_empty());
}

#[test]
fn a_monthly_chore_from_the_31st_goes_back_to_the_31st_after_a_short_month() {
    let first = moment("2027-01-31 18:00");

    let february = next_monthly(first, moment("2027-01-31 18:00"));
    let march = next_monthly(first, february);

    assert_eq!(
        (february, march),
        (moment("2027-02-28 18:00"), moment("2027-03-31 18:00"))
    );
}
