use libsql::Connection;

use super::connection_store::{
    connected_apps_of, connection_with_access, forget_connection, forget_connections_of_account,
    note_connection_used,
};
use super::model::ConnectedApp;
use super::store::app_with_id;
use crate::accounts::model::Account;
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::members::model::{Access, Actor};
use crate::members::store::member_with_id;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::secrets::fingerprint;

impl Coordinate {
    pub(crate) async fn app_access(&self, token: &str) -> HouseholdResult<HouseholdAccess> {
        let now = self.clock.now();
        let connection = self.database.lock().await;
        let app_connection = connection_with_access(&connection, &fingerprint(token), now)
            .await?
            .ok_or(HouseholdError::Unauthorised)?;
        let member = member_with_id(&connection, &app_connection.member_id)
            .await?
            .ok_or(HouseholdError::Unauthorised)?;
        let app_name = app_with_id(&connection, &app_connection.client_id)
            .await?
            .map(|app| app.name);
        note_connection_used(&connection, &app_connection.id, now).await?;
        Ok(HouseholdAccess {
            household: self.household(&member.household_id),
            actor: Actor {
                member,
                agent: app_name,
                access: Access::Agent,
            },
        })
    }

    pub async fn connected_apps(&self, actor: &Actor) -> HouseholdResult<Vec<ConnectedApp>> {
        connected_apps_of(&*self.database.lock().await, &actor.member.id).await
    }

    pub async fn disconnect_app(&self, actor: &Actor, connection_id: &str) -> HouseholdResult<()> {
        let removed = forget_connection(
            &*self.database.lock().await,
            &actor.member.id,
            connection_id,
        )
        .await?;
        if removed == 0 {
            return Err(HouseholdError::NotFound("That connected app".into()));
        }
        Ok(())
    }

    pub(crate) async fn disconnect_apps_of_account(
        &self,
        connection: &Connection,
        account: &Account,
    ) -> HouseholdResult<()> {
        forget_connections_of_account(connection, &account.id).await
    }
}
