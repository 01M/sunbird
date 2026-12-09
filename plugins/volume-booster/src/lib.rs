pub mod native_scale;
pub mod volume;

use sunbird::plugin::{settings, ui};

const STATUS_KEY: &str = "voiceBoostStatus";
const STATUS: &str = "Voice boost is unavailable. Native voice gain is pending validation.";

struct VolumeBooster;

#[sunbird_sdk::plugin(
   platform: "windows-x86_64",
   grants: [],
   description: "VolumeBooster for voice calls on Windows x86-64. Voice boost is unavailable.",
   version: "0.1.0",
   author: "Sunbird contributors",
   enabled: false,
   unlisted: true,
)]
impl Plugin for VolumeBooster {
   async fn init() -> Result<(), String> {
      settings::define(&[settings::Spec {
         key: STATUS_KEY.to_owned(),
         title: "Voice boost status".to_owned(),
         description: Some(STATUS.to_owned()),
         kind: settings::Kind::Button(None),
      }]);
      Ok(())
   }

   async fn setting_pressed(key: String) {
      if key == STATUS_KEY {
         ui::toast(STATUS);
      }
   }
}
