use super::model::{Actor, HomeSetup, HomeStatus, Invitation, Member, MemberProfile, NewMember};
use super::store;
use crate::household::Household;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::ids::{new_id, new_secret};
use crate::platform::rows::stored_time;

const PERSON_COLOURS: [&str; 6] = ["sky", "salmon", "pink", "butter", "mint", "lilac"];

impl Household {
    pub async fn home_status(&self) -> HouseholdResult<HomeStatus> {
        let home_name = store::home_name(&*self.database.lock().await).await?;
        Ok(HomeStatus {
            is_set_up: home_name.is_some(),
            home_name,
            tunnel: self.tunnel(),
        })
    }

    pub async fn set_up_home(&self, setup: HomeSetup) -> HouseholdResult<Invitation> {
        let home_name = required_text(&setup.home_name, "Give your home a name")?;
        let your_name = required_text(&setup.your_name, "Tell us your name")?;
        if self.home_status().await?.is_set_up {
            return Err(HouseholdError::Conflict(
                "This home is already set up".into(),
            ));
        }
        store::save_home_name(&*self.database.lock().await, &home_name).await?;
        self.add_member(your_name).await
    }

    pub async fn invite(&self, new_member: NewMember) -> HouseholdResult<Invitation> {
        let name = required_text(&new_member.name, "Tell us their name")?;
        self.add_member(name).await
    }

    async fn add_member(&self, name: String) -> HouseholdResult<Invitation> {
        let connection = self.database.lock().await;
        let colour =
            PERSON_COLOURS[store::all_members(&connection).await?.len() % PERSON_COLOURS.len()];
        let key = new_secret();
        let member = Member {
            id: new_id(),
            name,
            colour: colour.into(),
            key: key.clone(),
            calendar_token: new_secret(),
        };
        store::insert_member(&connection, &member, &stored_time(self.clock.now())).await?;
        Ok(Invitation { member, key })
    }

    pub async fn members(&self) -> HouseholdResult<Vec<Member>> {
        store::all_members(&*self.database.lock().await).await
    }

    pub fn profile(&self, member: &Member) -> MemberProfile {
        MemberProfile {
            id: member.id.clone(),
            name: member.name.clone(),
            colour: member.colour.clone(),
            calendar_path: format!("/calendar/{}.ics", member.calendar_token),
        }
    }

    pub async fn replace_key(&self, member: &Member) -> HouseholdResult<Invitation> {
        let key = new_secret();
        store::replace_key(&*self.database.lock().await, &member.id, &key).await?;
        Ok(Invitation {
            member: member.clone(),
            key,
        })
    }

    pub async fn actor_for_key(&self, key: &str, agent: Option<String>) -> HouseholdResult<Actor> {
        let member = store::member_by_key(&*self.database.lock().await, key)
            .await?
            .ok_or(HouseholdError::Unauthorised)?;
        Ok(Actor { member, agent })
    }

    pub async fn member_for_calendar(&self, token: &str) -> HouseholdResult<Member> {
        store::member_by_calendar_token(&*self.database.lock().await, token)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That calendar".into()))
    }

    pub async fn ensure_member_exists(&self, member_id: &str) -> HouseholdResult<()> {
        match store::member_by_id(&*self.database.lock().await, member_id).await? {
            Some(_) => Ok(()),
            None => invalid("That person isn't in this home"),
        }
    }

    pub async fn member_named(&self, name: &str) -> HouseholdResult<Member> {
        let wanted = name.trim().to_lowercase();
        self.members()
            .await?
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
