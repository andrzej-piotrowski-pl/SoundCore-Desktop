mod state_modifier;

use std::sync::Arc;

use openscq30_lib_has::Has;
use tokio::sync::watch;

use crate::{
    DeviceModel,
    devices::soundcore::{
        common::{
            modules::{
                ModuleCollection,
                equalizer::{
                    EqualizerModuleSettings, EqualizerPreset, common_settings_with_presets,
                },
            },
            structures::{EqualizerConfiguration, TwsStatus, VolumeAdjustments},
        },
        d1204::packets::outbound::CUSTOM_EQ_ID,
    },
    i18n::fl,
    storage::OpenSCQ30Database,
};

pub fn eq_settings() -> EqualizerModuleSettings<8, 8, -120, 134, 1> {
    // Canonical Soundcore preset table, shared with ~20 other models.
    //
    // The previous D1204 list was a four-entry stub with two problems. The ids
    // were wrong past BassBooster -- Classical sat at 3, which every other
    // device uses for BassReducer, so picking "Classical" asked the earbuds
    // for a bass cut. And the gains were placeholders: Acoustic was
    // [10, 40, 0, 0, 0, 0, 0, 0] against a canonical
    // [40, 10, 20, 20, 40, 40, 40, 20] -- first two swapped, rest flat.
    //
    // Canonical arrays are 8 real bands plus a [0, -120] tail on 10-band
    // devices, so truncating to 8 is lossless for this model.
    //
    // BassBooster keeps D1204's existing id 2. The Space-series models write
    // 0x7e7e for it, but that is a per-model quirk verified on that hardware,
    // not a general rule, so it is not assumed here.
    //
    // Ids 0-4 are corroborated: a live capture caught this device reporting
    // preset id 4 while the app only defined 0-3. Ids 5-21 follow the shared
    // table but are not individually verified on a Liberty 5 Pro Max.
    let presets = vec![
        EqualizerPreset {
            name: "SoundcoreSignature",
            localized_name: || fl!("soundcore-signature"),
            id: 0,
            volume_adjustments: VolumeAdjustments::new([0, 0, 0, 0, 0, 0, 0, 0]),
        },
        EqualizerPreset {
            name: "Acoustic",
            localized_name: || fl!("acoustic"),
            id: 1,
            volume_adjustments: VolumeAdjustments::new([40, 10, 20, 20, 40, 40, 40, 20]),
        },
        EqualizerPreset {
            name: "BassBooster",
            localized_name: || fl!("bass-booster"),
            id: 2,
            volume_adjustments: VolumeAdjustments::new([40, 30, 10, 0, 0, 0, 0, 0]),
        },
        EqualizerPreset {
            name: "BassReducer",
            localized_name: || fl!("bass-reducer"),
            id: 3,
            volume_adjustments: VolumeAdjustments::new([-40, -30, -10, 0, 0, 0, 0, 0]),
        },
        EqualizerPreset {
            name: "Classical",
            localized_name: || fl!("classical"),
            id: 4,
            volume_adjustments: VolumeAdjustments::new([30, 30, -20, -20, 0, 20, 30, 40]),
        },
        EqualizerPreset {
            name: "Podcast",
            localized_name: || fl!("podcast"),
            id: 5,
            volume_adjustments: VolumeAdjustments::new([-30, 20, 40, 40, 30, 20, 0, -20]),
        },
        EqualizerPreset {
            name: "Dance",
            localized_name: || fl!("dance"),
            id: 6,
            volume_adjustments: VolumeAdjustments::new([20, -30, -10, 10, 20, 20, 10, -30]),
        },
        EqualizerPreset {
            name: "Deep",
            localized_name: || fl!("deep"),
            id: 7,
            volume_adjustments: VolumeAdjustments::new([20, 10, 30, 30, 20, -20, -40, -50]),
        },
        EqualizerPreset {
            name: "Electronic",
            localized_name: || fl!("electronic"),
            id: 8,
            volume_adjustments: VolumeAdjustments::new([30, 20, -20, 20, 10, 20, 30, 30]),
        },
        EqualizerPreset {
            name: "Flat",
            localized_name: || fl!("flat"),
            id: 9,
            volume_adjustments: VolumeAdjustments::new([-20, -20, -10, 0, 0, 0, -20, -20]),
        },
        EqualizerPreset {
            name: "HipHop",
            localized_name: || fl!("hip-hop"),
            id: 10,
            volume_adjustments: VolumeAdjustments::new([20, 30, -10, -10, 20, -10, 20, 30]),
        },
        EqualizerPreset {
            name: "Jazz",
            localized_name: || fl!("jazz"),
            id: 11,
            volume_adjustments: VolumeAdjustments::new([20, 20, -20, -20, 0, 20, 30, 40]),
        },
        EqualizerPreset {
            name: "Latin",
            localized_name: || fl!("latin"),
            id: 12,
            volume_adjustments: VolumeAdjustments::new([0, 0, -20, -20, -20, 0, 30, 50]),
        },
        EqualizerPreset {
            name: "Lounge",
            localized_name: || fl!("lounge"),
            id: 13,
            volume_adjustments: VolumeAdjustments::new([-10, 20, 40, 30, 0, -20, 20, 10]),
        },
        EqualizerPreset {
            name: "Piano",
            localized_name: || fl!("piano"),
            id: 14,
            volume_adjustments: VolumeAdjustments::new([0, 30, 30, 20, 40, 50, 30, 40]),
        },
        EqualizerPreset {
            name: "Pop",
            localized_name: || fl!("pop"),
            id: 15,
            volume_adjustments: VolumeAdjustments::new([-10, 10, 30, 30, 10, -10, -20, -30]),
        },
        EqualizerPreset {
            name: "RnB",
            localized_name: || fl!("rnb"),
            id: 16,
            volume_adjustments: VolumeAdjustments::new([60, 20, -20, -20, 20, 30, 30, 40]),
        },
        EqualizerPreset {
            name: "Rock",
            localized_name: || fl!("rock"),
            id: 17,
            volume_adjustments: VolumeAdjustments::new([30, 20, -10, -10, 10, 30, 40, 50]),
        },
        EqualizerPreset {
            name: "SmallSpeakers",
            localized_name: || fl!("small-speakers"),
            id: 18,
            volume_adjustments: VolumeAdjustments::new([40, 30, 10, 0, -20, -30, -40, -40]),
        },
        EqualizerPreset {
            name: "SpokenWord",
            localized_name: || fl!("spoken-word"),
            id: 19,
            volume_adjustments: VolumeAdjustments::new([-30, -20, 10, 20, 20, 10, 0, -30]),
        },
        EqualizerPreset {
            name: "TrebleBooster",
            localized_name: || fl!("treble-booster"),
            id: 20,
            volume_adjustments: VolumeAdjustments::new([-20, -20, -20, -10, 10, 20, 20, 40]),
        },
        EqualizerPreset {
            name: "TrebleReducer",
            localized_name: || fl!("treble-reducer"),
            id: 21,
            volume_adjustments: VolumeAdjustments::new([0, 0, 0, -20, -30, -40, -40, -60]),
        },
    ];
    let mut settings = common_settings_with_presets(presets);
    settings.custom_preset_id = Some(CUSTOM_EQ_ID);
    settings
}

impl<T> ModuleCollection<T>
where
    T: Has<EqualizerConfiguration<1, 8, -120, 134, 1>>
        + Has<TwsStatus>
        + Clone
        + Send
        + Sync
        + 'static,
{
    pub async fn add_d1204_equalizer(
        &mut self,
        packet_io: Arc<crate::devices::soundcore::common::packet::PacketIOController>,
        database: Arc<OpenSCQ30Database>,
        device_model: DeviceModel,
        change_notify: watch::Sender<()>,
        settings: EqualizerModuleSettings<8, 8, -120, 134, 1>,
    ) {
        self.add_equalizer_with_custom_state_modifier_tws(
            database,
            device_model,
            change_notify,
            Box::new(state_modifier::EqualizerStateModifier::new(packet_io)),
            settings,
        )
        .await;
    }
}

