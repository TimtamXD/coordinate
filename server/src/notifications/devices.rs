use super::delivery::deliver;
use super::device_store::{banner_reach_in, forget_device, remember_device};
use super::model::{
    BannerReach, DeviceRegistration, DeviceToForget, PushKey, SettingsChange, TestSent,
};
use super::push::checked_device_keys;
use super::rules::is_push_service;
use super::wording::test_notice;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdResult, invalid};
use crate::platform::rows::stored_time;

impl Household {
    pub fn push_key(&self) -> PushKey {
        PushKey {
            public_key: self.push.keys.public_key.clone(),
        }
    }

    pub async fn turn_on_banners(
        &self,
        actor: &Actor,
        device: DeviceRegistration,
    ) -> HouseholdResult<()> {
        if !is_push_service(&device.endpoint) {
            return invalid("This browser's push service isn't one Coordinate knows.");
        }
        checked_device_keys(&device.keys.p256dh, &device.keys.auth)?;
        if let Some(time_zone) = device.time_zone.clone() {
            let change = SettingsChange {
                time_zone: Some(time_zone),
                ..SettingsChange::default()
            };
            self.change_notification_settings(actor, change).await?;
        }
        remember_device(
            &*self.database.lock().await,
            &actor.member.id,
            &device,
            &stored_time(self.clock.now()),
        )
        .await
    }

    pub async fn turn_off_banners(
        &self,
        actor: &Actor,
        device: DeviceToForget,
    ) -> HouseholdResult<()> {
        forget_device(
            &*self.database.lock().await,
            &actor.member.id,
            &device.endpoint,
        )
        .await
    }

    pub async fn send_test_banner(&self, actor: &Actor) -> HouseholdResult<TestSent> {
        let reached = deliver(&self.database, &self.push, &actor.member.id, &test_notice()).await?;
        Ok(TestSent { reached })
    }

    pub async fn banner_reach(&self) -> HouseholdResult<Vec<BannerReach>> {
        banner_reach_in(&*self.database.lock().await, &self.id).await
    }
}
