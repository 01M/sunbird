//! Test-only persistence adapter for desired voice overlays, not live gain.
//! A single owner must serialize reads/edits/saves outside audio callbacks.
//! No production path, runtime account lookup or automatic apply.

use std::{fs::File, io::{self, Read}, path::Path};

use serde::{Deserialize, Serialize};
use super::{AccountId, VoiceKey, Preferences, MAX_OVERRIDES, STOCK_UI_MAX};
use super::super::UiVolume;

const VERSION: u32 = 1;
const MAX_BYTES: usize = 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
enum StorageError {
   Io(io::ErrorKind),
   TooLarge,
   InvalidJson,
   UnknownVersion,
   InvalidEntry,
   Duplicate,
   Capacity,
   ChangedOnDisk,
}

impl From<io::Error> for StorageError {
   fn from(error: io::Error) -> Self {
      Self::Io(error.kind())
   }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
   version: u32,
   voice: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
   account: String,
   user: String,
   ui: f64,
}

fn encode(prefs: &Preferences) -> Result<Vec<u8>, StorageError> {
   let voice = prefs.entries.iter().map(|(key, value)| Entry {
      account: key.account.0.to_string(),
      user: key.user.to_string(),
      ui: value.0,
   }).collect();
   let data = serde_json::to_vec_pretty(&Document { version: VERSION, voice })
      .map_err(|_| StorageError::InvalidJson)?;
   if data.len() > MAX_BYTES {
      return Err(StorageError::TooLarge);
   }
   Ok(data)
}

fn decode(data: &[u8]) -> Result<Preferences, StorageError> {
   if data.len() > MAX_BYTES {
      return Err(StorageError::TooLarge);
   }
   let doc: Document = serde_json::from_slice(data).map_err(|_| StorageError::InvalidJson)?;
   if doc.version != VERSION {
      return Err(StorageError::UnknownVersion);
   }
   if doc.voice.len() > MAX_OVERRIDES {
      return Err(StorageError::Capacity);
   }
   let mut prefs = Preferences::default();
   for entry in doc.voice {
      let account = AccountId::new(&entry.account).ok_or(StorageError::InvalidEntry)?;
      let key = VoiceKey::new(account, &entry.user).ok_or(StorageError::InvalidEntry)?;
      let ui = UiVolume::new(entry.ui).filter(|ui| ui.0 > STOCK_UI_MAX)
         .ok_or(StorageError::InvalidEntry)?;
      if prefs.entries.insert(key, ui).is_some() {
         return Err(StorageError::Duplicate);
      }
   }
   Ok(prefs)
}

fn read_bounded(path: &Path) -> Result<Option<Vec<u8>>, StorageError> {
   let file = match File::open(path) {
      Ok(file) => file,
      Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
      Err(err) => return Err(err.into()),
   };
   let mut bytes = Vec::new();
   file.take((MAX_BYTES + 1) as u64).read_to_end(&mut bytes)?;
   if bytes.len() > MAX_BYTES {
      return Err(StorageError::TooLarge);
   }
   Ok(Some(bytes))
}

/// Owns the exact loaded snapshot. A malformed file fails open() and
/// therefore cannot yield a writable handle. Missing is distinct from empty.
/// Detects intervening edits but is NOT a cross-process locking protocol.
struct Store {
   baseline: Option<Vec<u8>>,
   prefs: Preferences,
}

impl Store {
   fn open(path: &Path) -> Result<Self, StorageError> {
      let baseline = read_bounded(path)?;
      let prefs = match &baseline {
         Some(bytes) => decode(bytes)?,
         None => Preferences::default(),
      };
      Ok(Self { baseline, prefs })
   }

   /// Caller must use the same path and exclusive ownership for the entire
   /// session. Compare before replacement; no claim of cross-process CAS.
   /// On failure retain the previous baseline and dirty in-memory settings.
   fn save(&mut self, path: &Path) -> Result<(), StorageError> {
      if read_bounded(path)? != self.baseline {
         return Err(StorageError::ChangedOnDisk);
      }
      let bytes = encode(&self.prefs)?;
      if self.baseline.as_ref() == Some(&bytes) {
         return Ok(());
      }
      phoenix_runtime::atomic_file::replace(path, &bytes)?;
      self.baseline = Some(bytes);
      Ok(())
   }
}

#[cfg(test)]
mod tests {
   use super::*;
   use std::{fs, path::PathBuf, sync::atomic::{AtomicU64, Ordering}};

   static NEXT: AtomicU64 = AtomicU64::new(0);

   struct Temp(PathBuf);
   impl Temp {
      fn new() -> Self {
         loop {
            let path = std::env::temp_dir().join(format!(
               "sunbird-volume-storage-{}-{}", std::process::id(),
               NEXT.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&path) {
               Ok(()) => return Self(path),
               Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
               Err(err) => panic!("test directory: {err}"),
            }
         }
      }
      fn file(&self) -> PathBuf { self.0.join("volume-preferences.json") }
   }
   impl Drop for Temp {
      fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
   }

   fn key(owner: &str, user: &str) -> VoiceKey {
      VoiceKey::new(AccountId::new(owner).unwrap(), user).unwrap()
   }

   fn doc(entries: &str) -> Vec<u8> {
      format!(r#"{{"version":1,"voice":[{entries}]}}"#).into_bytes()
   }

   #[test]
   fn round_trip_preserves_account_and_full_snowflake_precision() {
      let mut prefs = Preferences::default();
      let a = key("1", "9007199254740993");
      let b = key("2", "9007199254740993");
      prefs.select(a, 250.125).unwrap();
      prefs.select(b, 399.999).unwrap();
      let bytes = encode(&prefs).unwrap();
      let restored = decode(&bytes).unwrap();
      assert_eq!(restored.entries, prefs.entries);
      assert_eq!(encode(&restored).unwrap(), bytes);
      assert!(std::str::from_utf8(&bytes).unwrap().contains("\"9007199254740993\""));
   }

   #[test]
   fn malformed_unknown_and_duplicate_fields_are_rejected() {
      for bad in [
         "", "{", r#"{"version":1,"voice":[],"extra":true}"#,
         r#"{"version":1,"version":1,"voice":[]}"#,
         r#"{"version":1,"voice":[]} null"#,
         r#"{"version":1,"voice":[{"account":"1","user":"2","ui":300,"ui":400}]}"#,
      ] {
         assert!(matches!(decode(bad.as_bytes()), Err(StorageError::InvalidJson)));
      }
      assert!(matches!(decode(br#"{"version":2,"voice":[]}"#), Err(StorageError::UnknownVersion)));
   }

   #[test]
   fn invalid_entries_and_duplicate_keys_reject_whole_document() {
      for bad in [
         r#"{"account":"1","user":"1","ui":300}"#,
         r#"{"account":"01","user":"2","ui":300}"#,
         r#"{"account":"1","user":"0","ui":300}"#,
         r#"{"account":"1","user":"18446744073709551616","ui":300}"#,
         r#"{"account":"1","user":"2","ui":200}"#,
         r#"{"account":"1","user":"2","ui":400.1}"#,
         r#"{"account":"1","user":"2","ui":null}"#,
         r#"{"account":1,"user":"2","ui":300}"#,
         r#"{"account":"1","user":"2","ui":300,"gain":4}"#,
      ] {
         let valid = r#"{"account":"3","user":"4","ui":250}"#;
         assert!(decode(&doc(&format!("{valid},{bad}"))).is_err());
      }
      let row = r#"{"account":"1","user":"2","ui":300}"#;
      assert!(matches!(decode(&doc(&format!("{row},{row}"))), Err(StorageError::Duplicate)));
   }

   #[test]
   fn capacity_and_size_limits_are_checked() {
      assert!(matches!(decode(&vec![b' '; MAX_BYTES + 1]), Err(StorageError::TooLarge)));
      let rows = (2..=MAX_OVERRIDES + 2).map(|id|
         format!(r#"{{"account":"1","user":"{id}","ui":250}}"#)
      ).collect::<Vec<_>>().join(",");
      assert!(matches!(decode(&doc(&rows)), Err(StorageError::Capacity)));
   }

   #[test]
   fn missing_file_and_reload_preserve_only_preferences() {
      let dir = Temp::new();
      let path = dir.file();
      let mut store = Store::open(&path).unwrap();
      assert!(store.prefs.entries.is_empty());
      let a = key("1", "2");
      let b = key("3", "2");
      store.prefs.select(a, 400.0).unwrap();
      store.prefs.select(b, 300.0).unwrap();
      store.save(&path).unwrap();
      let mut loaded = Store::open(&path).unwrap();
      assert_eq!(loaded.prefs.stored(a), UiVolume::new(400.0));
      assert_eq!(loaded.prefs.stored(b), UiVolume::new(300.0));
      assert!(loaded.prefs.desired_overlay(a, false).is_none());
      loaded.prefs.select(a, 200.0).unwrap();
      loaded.save(&path).unwrap();
      let reloaded = Store::open(&path).unwrap();
      assert_eq!(reloaded.prefs.stored(a), None);
      assert_eq!(reloaded.prefs.stored(b), UiVolume::new(300.0));
   }

   #[test]
   fn corrupt_and_future_files_are_not_overwritten() {
      let dir = Temp::new();
      let path = dir.file();
      for bytes in [b"".as_slice(), b"{", br#"{"version":9,"voice":[]}"#] {
         fs::write(&path, bytes).unwrap();
         assert!(Store::open(&path).is_err());
         assert_eq!(fs::read(&path).unwrap(), bytes);
      }
   }

   #[test]
   fn external_edit_or_creation_blocks_save() {
      let dir = Temp::new();
      let path = dir.file();
      let mut store = Store::open(&path).unwrap();
      store.prefs.select(key("1", "2"), 400.0).unwrap();
      let external = br#"{"version":1,"voice":[]}"#;
      fs::write(&path, external).unwrap();
      assert_eq!(store.save(&path), Err(StorageError::ChangedOnDisk));
      assert_eq!(fs::read(&path).unwrap(), external);
      let mut store = Store::open(&path).unwrap();
      store.prefs.select(key("1", "2"), 400.0).unwrap();
      fs::write(&path, b"damaged").unwrap();
      assert_eq!(store.save(&path), Err(StorageError::ChangedOnDisk));
      assert_eq!(fs::read(&path).unwrap(), b"damaged");
   }

   #[test]
   fn oversized_file_and_directory_fail_without_replacing() {
      let dir = Temp::new();
      let path = dir.file();
      fs::write(&path, vec![b' '; MAX_BYTES + 1]).unwrap();
      assert!(matches!(Store::open(&path), Err(StorageError::TooLarge)));
      fs::remove_file(&path).unwrap();
      fs::create_dir(&path).unwrap();
      assert!(Store::open(&path).is_err());
      assert!(path.is_dir());
   }

   #[test]
   fn unchanged_save_leaves_bytes_and_baseline_unchanged() {
      let dir = Temp::new();
      let path = dir.file();
      let mut store = Store::open(&path).unwrap();
      store.prefs.select(key("1", "2"), 300.0).unwrap();
      store.save(&path).unwrap();
      let baseline = store.baseline.clone();
      store.save(&path).unwrap();
      assert_eq!(store.baseline, baseline);
      assert_eq!(fs::read(&path).unwrap(), baseline.unwrap());
   }
}
