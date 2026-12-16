use crate::core::RANGES;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
pub const NONE: &str = "(Yok)";
pub const ALL: &str = "(Tüm hesap)";
pub const MODES: [&str; 3] = ["Tümü", "Temiz trafik", "Seçili kanallar"];
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    pub prop: String,
    pub site: String,
    pub ad: String,
    pub ad_site: String,
    pub range: String,
    pub start: String,
    pub end: String,
    pub compare: bool,
    pub mode: usize,
    pub excluded_channels: Vec<String>,
    pub remember: bool,
    pub reuse_python: bool,
    pub confirmed_mapping: Option<crate::quality::ScopeMapping>,
    pub theme_dark: bool,
    pub output_dir: Option<String>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            prop: NONE.into(),
            site: NONE.into(),
            ad: NONE.into(),
            ad_site: ALL.into(),
            range: "Son 7 gün".into(),
            start: String::new(),
            end: String::new(),
            compare: true,
            mode: 0,
            excluded_channels: vec!["Direct".into(), "Unassigned".into()],
            remember: false,
            reuse_python: false,
            confirmed_mapping: None,
            theme_dark: false,
            output_dir: None,
        }
    }
}
impl Settings {
    pub fn load(dir: &Path) -> (Self, Option<String>) {
        let local = dir.join("ayarlar-rust.json");
        let old = dir.join("ayarlar.json");
        let path = if local.exists() { local } else { old };
        if !path.exists() {
            return (Self::default(), None);
        }
        match fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Self>(&b).ok())
        {
            Some(mut s) => {
                if !RANGES.contains(&s.range.as_str()) {
                    s.range = "Son 7 gün".into();
                }
                if s.mode >= MODES.len() {
                    s.mode = 0;
                }
                (s, None)
            }
            None => (
                Self::default(),
                Some("Ayarlar okunamadı; varsayılanlar kullanılıyor.".into()),
            ),
        }
    }
    pub fn save(&self, dir: &Path) -> Result<(), String> {
        // The Python configuration is never overwritten.
        fs::create_dir_all(dir).map_err(|_| "Ayar klasörü oluşturulamadı")?;
        let path = dir.join("ayarlar-rust.json");
        let data = serde_json::to_vec_pretty(self).map_err(|_| "Ayarlar serileştirilemedi")?;
        let mut f = tempfile::Builder::new()
            .prefix("ayarlar-rust-")
            .suffix(".tmp")
            .tempfile_in(dir)
            .map_err(|_| "Geçici ayar dosyası açılamadı")?;
        f.write_all(&data)
            .and_then(|_| f.as_file().sync_all())
            .map_err(|_| "Ayarlar yazılamadı")?;
        f.persist(&path)
            .map(|_| ())
            .map_err(|_| "Ayarlar kaydedilemedi".into())
    }
}
pub fn data_dir() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    let mut candidates = vec![cwd.clone()];
    if let Some(p) = cwd.parent() {
        candidates.push(p.to_path_buf());
    }
    if let Some(p) = exe.as_ref() {
        candidates.push(p.clone());
    }
    // cargo run from rust/ and standalone exe next to client_secret.json both work.
    candidates
        .into_iter()
        .find(|p| p.join("client_secret.json").is_file())
        .unwrap_or_else(|| {
            if cwd.file_name().is_some_and(|s| s == "rust") && cwd.join("Cargo.toml").exists() {
                cwd.parent().unwrap_or(&cwd).to_path_buf()
            } else {
                exe.unwrap_or(cwd)
            }
        })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_python_compat() {
        let s: Settings =
            serde_json::from_str(r#"{"prop":"Test (123)","mode":2,"compare":false}"#).unwrap();
        assert_eq!(s.prop, "Test (123)");
        assert_eq!(s.mode, 2);
        assert!(!s.compare);
        assert_eq!(s.excluded_channels.len(), 2);
    }
}

pub fn effective_channels(channels: &[String]) -> Vec<String> {
    if channels.is_empty() {
        vec!["Direct".into(), "Unassigned".into()]
    } else {
        channels.to_vec()
    }
}
#[cfg(test)]
mod preferences_tests {
    use super::*;
    #[test]
    fn prefs_roundtrip_no_python_overwrite() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path();
        fs::write(path.join("ayarlar.json"), "{}").unwrap();
        let s = Settings {
            theme_dark: true,
            output_dir: Some("C:/Raporlar".into()),
            ..Default::default()
        };
        s.save(path).unwrap();
        assert_eq!(Settings::load(path).0, s);
        assert_eq!(fs::read_to_string(path.join("ayarlar.json")).unwrap(), "{}");
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiPreferences {
    pub theme_dark: bool,
    pub output_dir: Option<String>,
}
impl UiPreferences {
    pub fn load(dir: &Path) -> Result<Option<Self>, String> {
        let path = dir.join("ui-preferences.json");
        match fs::read(path) {
            Ok(data) => serde_json::from_slice(&data)
                .map(Some)
                .map_err(|_| "Arayüz tercihleri okunamadı".into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err("Arayüz tercihleri açılamadı".into()),
        }
    }
    pub fn save(&self, dir: &Path) -> Result<(), String> {
        fs::create_dir_all(dir).map_err(|_| "Arayüz tercih klasörü oluşturulamadı")?;
        let data =
            serde_json::to_vec_pretty(self).map_err(|_| "Arayüz tercihleri serileştirilemedi")?;
        let mut f = tempfile::Builder::new()
            .prefix("ui-preferences-")
            .suffix(".tmp")
            .tempfile_in(dir)
            .map_err(|_| "Geçici tercih dosyası açılamadı")?;
        f.write_all(&data)
            .and_then(|_| f.as_file().sync_all())
            .map_err(|_| "Arayüz tercihleri yazılamadı")?;
        f.persist(dir.join("ui-preferences.json"))
            .map(|_| ())
            .map_err(|_| "Arayüz tercihleri kaydedilemedi".into())
    }
}
pub fn preferences_dir() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")));
    base.unwrap_or_else(data_dir).join("GMetricsDesk")
}
pub fn save_changed_preferences(
    dir: &Path,
    current: &UiPreferences,
    saved: &mut Option<UiPreferences>,
) -> Result<(), String> {
    if saved.as_ref() != Some(current) {
        current.save(dir)?;
        *saved = Some(current.clone());
    }
    Ok(())
}
#[cfg(test)]
mod ui_preference_regressions {
    use super::*;
    #[test]
    fn credentials_not_needed_and_failed_save_can_retry() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("GMetricsDesk");
        fs::write(&dir, "blocks directory").unwrap();
        let current = UiPreferences {
            theme_dark: true,
            output_dir: Some("C:/Reports".into()),
        };
        let mut saved = None;
        assert!(save_changed_preferences(&dir, &current, &mut saved).is_err());
        assert_eq!(saved, None);
        fs::remove_file(&dir).unwrap();
        save_changed_preferences(&dir, &current, &mut saved).unwrap();
        assert_eq!(saved, Some(current.clone()));
        assert_eq!(UiPreferences::load(&dir).unwrap(), Some(current));
        assert!(!dir.join("client_secret.json").exists());
        assert!(!dir.join("ayarlar.json").exists());
    }
}

pub fn channel_filter_note(mode: usize, channels: &[String]) -> String {
    let list = effective_channels(channels).join(", ");
    match mode {
        1 => format!("Hariç tutulan kanallar: {list}"),
        2 => format!("Yalnız dahil edilen kanallar: {list}"),
        _ => "Genel GA raporlarında kanal filtresi yok".into(),
    }
}

#[cfg(test)]
mod filter_label_tests {
    use super::*;

    #[test]
    fn modes_describe_actual_filter_and_python_reuse_is_opt_in() {
        let channels = vec!["Organic Search".into()];
        assert_eq!(
            channel_filter_note(0, &channels),
            "Genel GA raporlarında kanal filtresi yok"
        );
        assert_eq!(
            channel_filter_note(1, &channels),
            "Hariç tutulan kanallar: Organic Search"
        );
        assert_eq!(
            channel_filter_note(2, &channels),
            "Yalnız dahil edilen kanallar: Organic Search"
        );
        assert!(channel_filter_note(2, &[]).contains("Direct, Unassigned"));
        assert!(!Settings::default().reuse_python);
        assert!(
            serde_json::from_str::<Settings>(r#"{"reuse_python":true}"#)
                .unwrap()
                .reuse_python
        );
    }
}
