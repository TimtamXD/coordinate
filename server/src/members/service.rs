use super::access::calendar_signature;
use super::model::{Actor, Member, MemberProfile, NewAgentKey};
use super::store::{member_in, members_of, replace_key};
use crate::household::Household;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::secrets::{fingerprint, random_token};

impl Household {
    pub async fn members(&self) -> HouseholdResult<Vec<Member>> {
        members_of(&*self.database.lock().await, &self.id).await
    }

    pub fn profile(&self, member: &Member) -> MemberProfile {
        MemberProfile {
            id: member.id.clone(),
            name: member.name.clone(),
            colour: member.colour.clone(),
            role: member.role,
            household_id: member.household_id.clone(),
            calendar_path: format!(
                "/calendar/{}.{}.ics",
                member.id,
                calendar_signature(self, member)
            ),
        }
    }

    pub async fn replace_key(&self, actor: &Actor) -> HouseholdResult<NewAgentKey> {
        let key = random_token();
        replace_key(
            &*self.database.lock().await,
            &actor.member.id,
            &fingerprint(&key),
        )
        .await?;
        Ok(NewAgentKey { key })
    }

    pub async fn ensure_member_exists(&self, member_id: &str) -> HouseholdResult<()> {
        match member_in(&*self.database.lock().await, &self.id, member_id).await? {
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
