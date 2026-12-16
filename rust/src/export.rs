use crate::{
    core::{self, Range, Table},
    reports::{Report, Source},
    settings::Settings,
};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
pub type Tables = BTreeMap<String, Result<Table, String>>;
pub fn title(r: &Report) -> String {
    match r.source {
        Source::Ga => format!("GA · {}", r.name),
        Source::Search => format!("SC · {}", r.name),
        Source::Ads => format!("AD · {}", r.name),
        Source::Combined => r.name.into(),
    }
}
#[derive(Clone)]
pub struct Snapshot {
    pub settings: Settings,
    pub range: Range,
    pub previous: Option<Range>,
    pub complete: bool,
    pub expected: usize,
}
fn safe(s: &str) -> String {
    let mut out: String = s
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .take(100)
        .collect();
    out = out.trim_matches([' ', '.']).to_owned();
    if out.is_empty() {
        out = "rapor".into();
    }
    // Windows reserved device names cannot be used even with an extension.
    let stem = out
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end_matches(' ')
        .to_ascii_uppercase()
        .replace('¹', "1")
        .replace('²', "2")
        .replace('³', "3");
    if [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ]
    .contains(&stem.as_str())
    {
        out.insert(0, '_');
    }
    out
}
fn esc(s: &str) -> String {
    core::markdown_escape(s)
}
pub const SC_NOTE:&str="Search Console, API sınırları nedeniyle tüm sorgu/sayfa satırlarını garanti etmez; toplamlar ayrıntı satırlarının toplamından farklı olabilir.";
pub const COMBO_NOTE:&str="GA4 ve AdSense günlük verileri kendi saat dilimlerine göre döner. Oran yalnız kapsam ve saat dilimi kontrolleri geçerse hesaplanır. Günlük kaynak satırı yoksa ilgili hücre boş bırakılır.";
pub const ALL_AD_NOTE: &str =
    "AdSense tüm hesap seçili: birleşik oran hesaplanmaz; AdSense toplamı ayrı kaynaktır.";
pub fn caveats(cfg: &Settings) -> Vec<&'static str> {
    let mut notes = vec![];
    if cfg.site != crate::settings::NONE {
        notes.push(SC_NOTE);
    }
    if cfg.prop != crate::settings::NONE && cfg.ad != crate::settings::NONE {
        notes.push(COMBO_NOTE);
        if cfg.ad_site == crate::settings::ALL || cfg.ad_site.is_empty() {
            notes.push(ALL_AD_NOTE);
        }
    }
    notes
}
pub fn markdown(tables: &Tables, s: &Snapshot) -> String {
    let cfg = &s.settings;
    let mut out=format!("# Analytics + Search Console raporu\n\n- Analytics sitesi: {}\n- Search Console sitesi: {}\n- AdSense hesabı: {}\n- AdSense sitesi: {}\n- Analytics trafik filtresi: {}\n- Dönem: {} → {}\n",esc(&cfg.prop),esc(&cfg.site),esc(&cfg.ad),esc(&cfg.ad_site),crate::settings::MODES.get(cfg.mode).unwrap_or(&"Tümü"),s.range.0,s.range.1);
    if let Some((a, b)) = s.previous {
        out.push_str(&format!("- Karşılaştırma dönemi: {a} → {b}\n"));
    }
    out.push_str(&format!(
        "- Rapor durumu: {} / {} sonuç{}\n",
        tables.len(),
        s.expected,
        if s.complete {
            ""
        } else {
            " (kısmi / durduruldu)"
        }
    ));
    out.push_str("- Not: Her tabloda en fazla ilk 200 satır var. Boş hücre ölçüm yokluğu, yetki kısıtı veya karşılaştırma/kapsam engeli anlamına gelebilir; nedenler tablo notlarında belirtilir. Gerçek sıfır ayrı gösterilir.\n");
    out.push_str(&format!(
        "- Genel GA filtre kapsamı: {}\n- Özel temiz/şüpheli raporların ayrım listesi: {}\n",
        esc(&crate::settings::channel_filter_note(
            cfg.mode,
            &cfg.excluded_channels
        )),
        esc(&crate::settings::effective_channels(&cfg.excluded_channels).join(", "))
    ));
    for note in caveats(cfg) {
        out.push_str(&format!("- Veri kapsamı: {note}\n"));
    }
    for r in crate::reports::REPORTS {
        let name = title(r);
        if let Some(t) = tables.get(&name) {
            out.push_str(&format!("\n## {name}\n\n"));
            match t {
                Ok(t) => out.push_str(&core::markdown_table(t, 200)),
                Err(e) => out.push_str(&format!("Hata: {}\n", esc(e))),
            }
        }
    }
    out
}
fn unique(
    dir: &Path,
    stem: &str,
    ext: &str,
    write: impl FnOnce(&mut fs::File) -> Result<(), String>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|_| "Çıktı klasörü oluşturulamadı")?;
    let mut tmp = tempfile::Builder::new()
        .prefix(".gmetrics-report-")
        .suffix(".tmp")
        .tempfile_in(dir)
        .map_err(|_| "Geçici çıktı oluşturulamadı")?;
    write(tmp.as_file_mut())?;
    tmp.as_file()
        .sync_all()
        .map_err(|_| "Çıktı diske yazılamadı")?;
    for n in 0..1000 {
        let suffix = if n == 0 {
            String::new()
        } else {
            format!("_{n}")
        };
        let p = dir.join(format!("{}{suffix}.{ext}", safe(stem)));
        match tmp.persist_noclobber(&p) {
            Ok(_) => return Ok(p),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => {
                tmp = e.file;
            }
            Err(_) => return Err("Çıktı dosyası tamamlanamadı".into()),
        }
    }
    Err("Çok fazla aynı isimli çıktı var".into())
}
pub fn csv(dir: &Path, name: &str, t: &Table) -> Result<PathBuf, String> {
    unique(dir, name, "csv", |f| {
        core::write_csv(f, t).map_err(|_| "CSV yazılamadı".into())
    })
}
pub fn all(dir: &Path, tables: &Tables, s: &Snapshot) -> Result<PathBuf, String> {
    let label = [
        &s.settings.prop,
        &s.settings.site,
        &s.settings.ad_site,
        &s.settings.ad,
    ]
    .into_iter()
    .find(|v| {
        !v.is_empty() && v.as_str() != crate::settings::NONE && v.as_str() != crate::settings::ALL
    })
    .map(|s| s.as_str())
    .unwrap_or("site");
    let label: String = label
        .split(" (")
        .next()
        .unwrap_or("site")
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(40)
        .collect();
    let mode = ["", "_temiz", "_direct_unassigned"]
        .get(s.settings.mode)
        .unwrap_or(&"");
    let stem = format!("rapor_{label}_{}_{}{mode}", s.range.0, s.range.1);
    unique(dir, &stem, "md", |f| {
        f.write_all(markdown(tables, s).as_bytes())
            .map_err(|_| "Markdown yazılamadı".into())
    })
}
#[cfg(test)]
mod caveat_tests {
    use super::*;
    #[test]
    fn selected_sources() {
        let mut s = Settings::default();
        assert!(caveats(&s).is_empty());
        s.site = "sc-domain:example.com".into();
        assert_eq!(caveats(&s), vec![SC_NOTE]);
        s.prop = "GA4".into();
        s.ad = "Ads".into();
        assert_eq!(caveats(&s), vec![SC_NOTE, COMBO_NOTE, ALL_AD_NOTE]);
        s.ad_site = "example.com".into();
        assert_eq!(caveats(&s), vec![SC_NOTE, COMBO_NOTE]);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        assert_eq!(safe("CON"), "_CON");
        assert_eq!(safe("a/b:c"), "a_b_c");
        assert_eq!(safe("COM¹.txt"), "_COM¹.txt");
        assert_eq!(safe("lpt².csv"), "_lpt².csv");
        assert_eq!(safe("COM³"), "_COM³");
        assert_eq!(safe("NUL .txt"), "_NUL .txt");
        assert_eq!(safe("COM10"), "COM10");
    }
}

#[cfg(test)]
mod atomic_tests {
    use super::*;
    #[test]
    fn failed_write_has_no_published_or_temp_file() {
        let dir = tempfile::tempdir().unwrap();
        let r = unique(dir.path(), "report", "csv", |f| {
            f.write_all(b"partial").unwrap();
            Err("synthetic disk error".into())
        });
        assert!(r.is_err());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }
    #[test]
    fn existing_file_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let existing = dir.path().join("report.csv");
        fs::write(&existing, b"old").unwrap();
        let p = unique(dir.path(), "report", "csv", |f| {
            f.write_all(b"new").map_err(|e| e.to_string())
        })
        .unwrap();
        assert_ne!(p, existing);
        assert_eq!(fs::read(existing).unwrap(), b"old");
        assert_eq!(fs::read(p).unwrap(), b"new");
    }
}
