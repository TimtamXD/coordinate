use super::model::{Actor, HomeSetup, HomeStatus, Invitation, Member, MemberProfile, NewMember};
use super::store;
use crate::household::Household;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::ids::{new_id, new_secret};

const PERSON_COLOURS: [&str; 6] = ["sky", "salmon", "pink", "butter", "mint", "lilac"];

impl Household {
    pub fn home_status(&self) -> HouseholdResult<HomeStatus> {
        let home_name = store::home_name(&self.database.lock())?;
        Ok(HomeStatus {
            is_set_up: home_name.is_some(),
            home_name,
            public_address: self.public_address(),
        })
    }

    pub fn set_up_home(&self, setup: HomeSetup) -> HouseholdResult<Invitation> {
        let home_name = required_text(&setup.home_name, "Give your home a name")?;
        let your_name = required_text(&setup.your_name, "Tell us your name")?;
        if self.home_status()?.is_set_up {
            return Err(HouseholdError::Conflict(
                "This home is already set up".into(),
            ));
        }
        store::save_home_name(&self.database.lock(), &home_name)?;
        self.add_member(your_name)
    }

    pub fn invite(&self, new_member: NewMember) -> HouseholdResult<Invitation> {
        let name = required_text(&new_member.name, "Tell us their name")?;
        self.add_member(name)
    }

    fn add_member(&self, name: String) -> HouseholdResult<Invitation> {
        let connection = self.database.lock();
        let colour = PERSON_COLOURS[store::all_members(&connection)?.len() % PERSON_COLOURS.len()];
        let key = new_secret();
        let member = Member {
            id: new_id(),
            name,
            colour: colour.into(),
            key: key.clone(),
            calendar_token: new_secret(),
        };
        store::insert_member(&connection, &member, &self.clock.now().to_string())?;
        Ok(Invitation { member, key })
    }

    pub fn members(&self) -> HouseholdResult<Vec<Member>> {
        store::all_members(&self.database.lock())
    }

    pub fn profile(&self, member: &Member) -> MemberProfile {
        MemberProfile {
            id: member.id.clone(),
            name: member.name.clone(),
            colour: member.colour.clone(),
            calendar_path: format!("/calendar/{}.ics", member.calendar_token),
        }
    }

    pub fn replace_key(&self, member: &Member) -> HouseholdResult<Invitation> {
        let key = new_secret();
        store::replace_key(&self.database.lock(), &member.id, &key)?;
        Ok(Invitation {
            member: member.clone(),
            key,
        })
    }

    pub fn actor_for_key(&self, key: &str, agent: Option<String>) -> HouseholdResult<Actor> {
        let member = store::member_by_key(&self.database.lock(), key)?
            .ok_or(HouseholdError::Unauthorised)?;
        Ok(Actor { member, agent })
    }

    pub fn member_for_calendar(&self, token: &str) -> HouseholdResult<Member> {
        store::member_by_calendar_token(&self.database.lock(), token)?
            .ok_or_else(|| HouseholdError::NotFound("That calendar".into()))
    }

    pub fn ensure_member_exists(&self, member_id: &str) -> HouseholdResult<()> {
        match store::member_by_id(&self.database.lock(), member_id)? {
            Some(_) => Ok(()),
            None => invalid("That person isn't in this home"),
        }
    }

    pub fn member_named(&self, name: &str) -> HouseholdResult<Member> {
        let wanted = name.trim().to_lowercase();
        self.members()?
            .into_iter()
            .find(|member| member.name.to_lowercase() == wanted)
            .ok_or_else(|| HouseholdError::Invalid(format!("Nobody called {name} lives here")))
    }
}

pub fn required_text(text: &str, message: &str) -> HouseholdResult<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return invalid(message);
    }
    Ok(trimmed.to_string())
}
