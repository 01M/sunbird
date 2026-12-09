use sunbird::plugin::{log, native};

struct Contract;

#[sunbird_sdk::plugin(
   platform: "windows-x86_64",
   grants: [native],
   description: "Offline Native API contract fixture",
   version: "0.1.0",
   author: "Sunbird contributors",
   enabled: false,
   unlisted: true,
)]
impl Plugin for Contract {
   async fn init() -> Result<(), String> {
      let url = option_env!("VB_W04_DLL_URL").unwrap_or("https://example.invalid/fixture.dll");
      let id = native::load(url.to_owned(), env!("VB_W04_DLL_SHA256").to_owned()).await?;
      if native::call(id, "fixture_status", &[0x00, 0x7f, 0xff])?.as_deref() != Some(b"ok") {
         return Err("unexpected native contract fixture reply".to_owned());
      }
      log::write(log::Level::Info, "Native contract fixture returned ok");
      Ok(())
   }
}
