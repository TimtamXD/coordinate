use std::sync::LazyLock;

use super::model::AvatarChoices;
use crate::platform::errors::{HouseholdError, HouseholdResult};

static CHOICES: LazyLock<AvatarChoices> = LazyLock::new(|| {
    serde_json::from_str(include_str!("choices.json")).expect("choices.json is valid")
});

fn stable_number(seed: &str) -> usize {
    seed.bytes().fold(2_166_136_261_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(16_777_619)
    }) as usize
}

fn chosen_or_default(choices: &[String], seed: &str, chosen: Option<String>) -> String {
    chosen
        .filter(|avatar| choices.contains(avatar))
        .unwrap_or_else(|| choices[stable_number(seed) % choices.len()].clone())
}

pub fn person_avatar(member_id: &str, chosen: Option<String>) -> String {
    chosen_or_default(&CHOICES.people, member_id, chosen)
}

pub fn agent_avatar(agent_name: &str, chosen: Option<String>) -> String {
    chosen_or_default(&CHOICES.agents, &agent_name.to_lowercase(), chosen)
}

fn checked(choices: &[String], avatar: &str, kind: &str) -> HouseholdResult<String> {
    if choices.iter().any(|choice| choice == avatar) {
        return Ok(avatar.to_string());
    }
    Err(HouseholdError::Invalid(format!(
        "{kind} avatars are {}.",
        choices.join(", ")
    )))
}

pub fn checked_person_avatar(avatar: &str) -> HouseholdResult<String> {
    checked(&CHOICES.people, avatar, "Person")
}

pub fn checked_agent_avatar(avatar: &str) -> HouseholdResult<String> {
    checked(&CHOICES.agents, avatar, "Agent")
}

pub fn person_choices() -> &'static [String] {
    &CHOICES.people
}

pub fn agent_choices() -> &'static [String] {
    &CHOICES.agents
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_person_always_gets_the_same_starting_avatar() {
        assert_eq!(
            person_avatar("member-1", None),
            person_avatar("member-1", None)
        );
    }

    #[test]
    fn a_saved_avatar_wins_over_the_starting_one() {
        assert_eq!(person_avatar("member-1", Some("cloudy".into())), "cloudy");
    }

    #[test]
    fn a_saved_avatar_that_no_longer_exists_falls_back_to_the_starting_one() {
        assert_eq!(
            person_avatar("member-1", Some("dragon".into())),
            person_avatar("member-1", None)
        );
    }

    #[test]
    fn an_agent_looks_the_same_however_its_name_is_written() {
        assert_eq!(agent_avatar("Grok", None), agent_avatar("grok", None));
    }

    #[test]
    fn an_agent_starts_with_the_same_robot_the_dashboard_draws_for_it() {
        assert_eq!(
            [
                agent_avatar("Gemini", None),
                agent_avatar("Grok", None),
                agent_avatar("Claude", None)
            ],
            ["beep", "beep", "orbit"]
        );
    }

    #[test]
    fn starting_avatars_are_spread_across_the_choices() {
        let ids = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];
        let distinct: std::collections::HashSet<String> =
            ids.iter().map(|id| person_avatar(id, None)).collect();
        assert!(distinct.len() >= 3, "{distinct:?}");
    }
}
