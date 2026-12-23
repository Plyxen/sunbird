//! Themes imported from a link, and their updates from it.
//!
//! `theme-links.json` in Sunbird's home holds the https link each came from
//! with the SHA-256 of the file saved then, so one edited since stays as its
//! user left it.

use std::{
   collections::BTreeMap,
   fs,
   io::ErrorKind,
   path::Path,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
};

use phoenix_runtime::{
   atomic_file,
   fetch::{
      self,
      Request,
   },
   repos::sha256,
   update::newer_version,
};
use phoenix_themes::{
   ThemeSpec,
   import::{
      self,
      ImportError,
      Imported,
   },
   read_contained_theme,
};
use serde::{
   Deserialize,
   Serialize,
};

use crate::looks;

const LINKS_FILE: &str = "theme-links.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Link {
   url:    String,
   sha256: String,
}

/// Each theme file imported from a link.
type Links = BTreeMap<String, Link>;

/// Taken while a theme file and its link change together, so an update can't
/// bring back a theme deleted while it downloaded.
fn turn() -> MutexGuard<'static, ()> {
   static TURN: Mutex<()> = Mutex::new(());
   TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn read(themes: &Path) -> Links {
   let mut links = match fs::read(themes.with_file_name(LINKS_FILE)) {
      Ok(bytes) => {
         serde_json::from_slice::<Links>(&bytes).unwrap_or_else(|err| {
            log::warn!("{LINKS_FILE}: {err}");
            Links::new()
         })
      },
      Err(err) => {
         if err.kind() != ErrorKind::NotFound {
            log::warn!("{LINKS_FILE}: {err}");
         }
         Links::new()
      },
   };
   links.retain(|_, link| link.url.starts_with("https://"));
   links
}

fn record(themes: &Path, file: &str, link: Option<Link>) {
   let mut links = read(themes);
   if let Some(link) = link {
      links.insert(file.to_owned(), link);
   } else if links.remove(file).is_none() {
      return;
   }
   let saved = serde_json::to_vec_pretty(&links)
      .map_err(Into::into)
      .and_then(|bytes| atomic_file::write_if_changed(&themes.with_file_name(LINKS_FILE), &bytes));
   if let Err(err) = saved {
      log::warn!("{LINKS_FILE}: {err}");
   }
}

/// Saves `theme` into `themes` and remembers `url` for its updates, unless
/// that is plain http, which anyone on another network could answer. Returns
/// whether a theme was replaced.
pub fn save(themes: &Path, theme: &Imported, url: Option<&str>) -> Result<bool, ImportError> {
   let _turn = turn();
   save_held(themes, theme, url)
}

fn save_held(themes: &Path, theme: &Imported, url: Option<&str>) -> Result<bool, ImportError> {
   let replaced = import::save(themes, theme)?;
   let link = url.filter(|url| url.starts_with("https://")).map(|url| {
      Link {
         url:    url.to_owned(),
         sha256: sha256(theme.text.as_bytes()),
      }
   });
   record(themes, &theme.file, link);
   Ok(replaced)
}

/// Removes theme `file` from `themes` and forgets its link.
pub fn delete(themes: &Path, file: &str) -> Result<(), ImportError> {
   let _turn = turn();
   import::delete(themes, file)?;
   record(themes, file, None);
   Ok(())
}

/// What `url` serves, over https (or local-network http) and without
/// Discord's session.
pub fn download(url: &str) -> Result<Vec<u8>, String> {
   let request = Request {
      url:              url.to_owned(),
      method:           "GET".to_owned(),
      headers:          Vec::new(),
      body:             None,
      follow_redirects: false,
   };
   let response = fetch::send_within(request, |next| {
      next.starts_with("https://") || fetch::local_http(next)
   })
   .map_err(|err| format!("Downloading: {err}"))?;
   if !(200..300).contains(&response.status) {
      return Err(format!("Downloading: HTTP {}", response.status));
   }
   Ok(response.body)
}

/// Updates every theme whose link serves a higher `@version`. The theme
/// watcher shows the new file when that theme is on.
pub fn update_all() {
   let updated = update(&looks::themes_dir(), download);
   if !updated.is_empty() {
      phoenix_ui_desktop::notify("Themes updated", Some(&updated.join(", ")));
      crate::settings::refresh();
   }
}

fn update(themes: &Path, download: impl Fn(&str) -> Result<Vec<u8>, String>) -> Vec<String> {
   let mut updated = Vec::new();
   for (file, link) in read(themes) {
      match update_one(themes, &file, &link, &download) {
         Ok(true) => {
            log::info!("theme update: {file} updated");
            updated.push(file);
         },
         Ok(false) => {},
         Err(err) => log::info!("theme update: {file}: {err}"),
      }
   }
   updated
}

fn update_one(
   themes: &Path,
   file: &str,
   link: &Link,
   download: impl Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<bool, String> {
   let unedited = || {
      read_contained_theme(themes, file)
         .ok()
         .filter(|text| sha256(text.as_bytes()) == link.sha256)
   };
   let Some(installed) = unedited() else {
      return Ok(false);
   };
   let Some(version) = ThemeSpec::parse_file(file, &installed)?.meta.version else {
      return Ok(false);
   };
   let theme = Imported {
      file: file.to_owned(),
      ..import::prepare(file, &download(&link.url)?).map_err(|err| err.to_string())?
   };
   let newer = theme
      .spec
      .meta
      .version
      .as_deref()
      .and_then(|listed| newer_version(listed, &version));
   if newer != Some(true) {
      return Ok(false);
   }
   let _turn = turn();
   // It may have been edited, deleted or imported again during the download.
   if read(themes).get(file) != Some(link) || unedited().is_none() {
      return Ok(false);
   }
   save_held(themes, &theme, Some(&link.url)).map_err(|err| err.to_string())?;
   Ok(true)
}

#[cfg(test)]
mod tests {
   use std::path::PathBuf;

   use super::*;

   const URL: &str = "https://example.com/nord.theme.css";
   const FILE: &str = "nord.theme.css";
   const NONE: [&str; 0] = [];

   fn css(version: &str) -> String {
      format!("/**\n * @name Nord\n * @version {version}\n */\n:root {{ --bg-primary: #282a36; }}")
   }

   /// A themes folder with [`FILE`] 1.9.0 imported from `url`.
   fn imported(name: &str, url: Option<&str>) -> PathBuf {
      let home =
         std::env::temp_dir().join(format!("sunbird-theme-links-{name}-{}", std::process::id()));
      let _ = fs::remove_dir_all(&home);
      let themes = home.join("themes");
      let theme = import::prepare(FILE, css("1.9.0").as_bytes()).unwrap();
      assert!(!save(&themes, &theme, url).unwrap());
      themes
   }

   fn installed(themes: &Path) -> String {
      fs::read_to_string(themes.join(FILE)).unwrap()
   }

   fn done(themes: &Path) {
      fs::remove_dir_all(themes.parent().unwrap()).unwrap();
   }

   #[test]
   fn takes_only_a_higher_version() {
      let themes = imported("version", Some(URL));
      for served in ["1.9.0", "1.8.9", "soon"] {
         let served = css(served).replace("282a36", "000000");
         assert_eq!(update(&themes, |_| Ok(served.clone().into_bytes())), NONE);
      }
      for served in ["<html></html>", "/** @version 2.0.0 */ body { color: red }"] {
         assert_eq!(update(&themes, |_| Ok(served.as_bytes().to_vec())), NONE);
      }
      assert_eq!(update(&themes, |_| Err("offline".to_owned())), NONE);
      assert_eq!(installed(&themes), css("1.9.0"));

      // Twice, as the link has to hold for the file the first one saved.
      for version in ["1.10.0", "2.0.0"] {
         let updated = update(&themes, |url| {
            assert_eq!(url, URL);
            Ok(css(version).into_bytes())
         });
         assert_eq!(updated, [FILE]);
         assert_eq!(installed(&themes), css(version));
      }
      done(&themes);
   }

   #[test]
   fn leaves_an_edited_theme_alone() {
      let themes = imported("edited", Some(URL));
      let edited = css("1.9.0").replace("282a36", "101010");
      // Edited while the update downloads, then before one starts.
      let updated = update(&themes, |_| {
         fs::write(themes.join(FILE), &edited).unwrap();
         Ok(css("2.0.0").into_bytes())
      });
      assert_eq!(updated, NONE);
      assert_eq!(
         update(&themes, |_| panic!("downloaded an edited theme")),
         NONE
      );
      assert_eq!(installed(&themes), edited);
      done(&themes);
   }

   #[test]
   fn a_theme_deleted_during_its_update_stays_deleted() {
      let themes = imported("deleted", Some(URL));
      let updated = update(&themes, |_| {
         delete(&themes, FILE).unwrap();
         Ok(css("2.0.0").into_bytes())
      });
      assert_eq!(updated, NONE);
      assert!(!themes.join(FILE).exists());
      assert_eq!(read(&themes), Links::new());
      done(&themes);
   }

   #[test]
   fn follows_only_the_https_link_it_came_from_last() {
      let themes = imported("local", Some("http://192.168.0.2/nord.theme.css"));
      assert_eq!(read(&themes), Links::new());
      let theme = import::prepare(FILE, css("1.9.0").as_bytes()).unwrap();
      save(&themes, &theme, Some(URL)).unwrap();
      assert_eq!(read(&themes)[FILE].url, URL);
      save(&themes, &theme, None).unwrap();
      assert_eq!(read(&themes), Links::new());
      done(&themes);
   }
}
