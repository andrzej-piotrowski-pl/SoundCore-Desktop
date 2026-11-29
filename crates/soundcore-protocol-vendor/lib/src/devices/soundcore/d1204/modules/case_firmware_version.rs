use async_trait::async_trait;
use openscq30_lib_has::Has;

use crate::{
    api::settings::{CategoryId, Setting, SettingId, Value},
    devices::soundcore::{
        common::{
            modules::ModuleCollection,
            settings_manager::{SettingHandler, SettingHandlerError, SettingHandlerResult},
        },
        d1204::structures::CaseFirmwareVersion,
    },
};

/// Exposes the charging case's firmware (TLV tag 9) as a read-only row in
/// Device Information, alongside the earbuds' own versions and the serial.
///
/// There is no shared module for this: the a3954 equivalent is bound to that
/// model's own structures, and it also reports a case serial number, which the
/// D1204 does not send.
#[derive(Default)]
pub struct CaseFirmwareVersionSettingHandler;

#[async_trait]
impl<T> SettingHandler<T> for CaseFirmwareVersionSettingHandler
where
    T: Has<CaseFirmwareVersion> + Send,
{
    fn settings(&self) -> Vec<SettingId> {
        vec![SettingId::CaseFirmwareVersion]
    }

    fn get(&self, state: &T, setting_id: &SettingId) -> Option<Setting> {
        if *setting_id != SettingId::CaseFirmwareVersion {
            return None;
        }
        let case_firmware_version: &CaseFirmwareVersion = state.get();
        let value = case_firmware_version.0.to_string();
        Some(Setting::Information {
            translated_value: value.clone(),
            value,
        })
    }

    async fn set(
        &self,
        _state: &mut T,
        _setting_id: &SettingId,
        _value: Value,
    ) -> SettingHandlerResult<()> {
        Err(SettingHandlerError::ReadOnly)
    }
}

impl<T> ModuleCollection<T>
where
    T: Has<CaseFirmwareVersion> + Send,
{
    pub fn add_d1204_case_firmware_version(&mut self) {
        self.setting_manager.add_handler(
            CategoryId::DeviceInformation,
            CaseFirmwareVersionSettingHandler,
        );
    }
}
