use crate::{core::{self,Range,Table},reports::{Report,Source},settings::Settings};
use std::{collections::BTreeMap,fs::{self,OpenOptions},io::Write,path::{Path,PathBuf}};
pub type Tables=BTreeMap<String,Result<Table,String>>;
pub fn title(r:&Report)->String{match r.source{Source::Ga=>format!("GA · {}",r.name),Source::Search=>format!("SC · {}",r.name),Source::Ads=>format!("AD · {}",r.name),Source::Combined=>r.name.into()}}
#[derive(Clone)]
pub struct Snapshot{pub settings:Settings,pub range:Range,pub previous:Option<Range>,pub complete:bool,pub expected:usize}
fn safe(s:&str)->String{
    let mut out:String=s.chars().map(|c|if c.is_control()||"<>:\"/\\|?*".contains(c){'_'}else{c}).take(100).collect();
    out=out.trim_matches([' ','.']).to_owned();
    if out.is_empty(){out="rapor".into();}
    // Windows reserved device names cannot be used even with an extension.
    let stem=out.split('.').next().unwrap_or("").to_ascii_uppercase();
    if ["CON","PRN","AUX","NUL","COM1","COM2","COM3","COM4","COM5","COM6","COM7","COM8","COM9","LPT1","LPT2","LPT3","LPT4","LPT5","LPT6","LPT7","LPT8","LPT9"].contains(&stem.as_str()){out.insert(0,'_');}out
}
fn esc(s:&str)->String{s.replace(['\r','\n']," ")}
pub const SC_NOTE:&str="Search Console, API sınırları nedeniyle tüm sorgu/sayfa satırlarını garanti etmez; toplamlar ayrıntı satırlarının toplamından farklı olabilir.";
pub const COMBO_NOTE:&str="GA4 ve AdSense günlük verileri kendi saat dilimlerine göre döner; birleşik raporda aynı takvim günü eşleştirilir. Kaynakların saat dilimi ve site kapsamını doğrulayın. Günlük kaynak satırı yoksa ilgili hücre boş bırakılır.";
pub const ALL_AD_NOTE:&str="AdSense tüm hesap seçili: Birleşik gelir raporu, GA4 sitesinden farklı sitelerin kazancını da içerebilir.";
pub fn caveats(cfg:&Settings)->Vec<&'static str>{
    let mut notes=vec![];
    if cfg.site!=crate::settings::NONE{notes.push(SC_NOTE);}
    if cfg.prop!=crate::settings::NONE&&cfg.ad!=crate::settings::NONE{
        notes.push(COMBO_NOTE);
        if cfg.ad_site==crate::settings::ALL||cfg.ad_site.is_empty(){notes.push(ALL_AD_NOTE);}
    }
    notes
}
pub fn markdown(tables:&Tables,s:&Snapshot)->String{
    let cfg=&s.settings;
    let mut out=format!("# Analytics + Search Console raporu\n\n- Analytics sitesi: {}\n- Search Console sitesi: {}\n- AdSense hesabı: {}\n- AdSense sitesi: {}\n- Analytics trafik filtresi: {}\n- Dönem: {} → {}\n",esc(&cfg.prop),esc(&cfg.site),esc(&cfg.ad),esc(&cfg.ad_site),crate::settings::MODES.get(cfg.mode).unwrap_or(&"Tümü"),s.range.0,s.range.1);
    if let Some((a,b))=s.previous{out.push_str(&format!("- Karşılaştırma dönemi: {a} → {b}\n"));}
    out.push_str(&format!("- Rapor durumu: {} / {} sonuç{}\n",tables.len(),s.expected,if s.complete{""}else{" (kısmi / durduruldu)"}));
    out.push_str("- Not: Her tabloda en fazla ilk 200 satır var. Boş metrik hücresi kaynakta ölçülmüş değer bulunmadığını gösterir; gerçek sıfır ayrı gösterilir.\n");
    for note in caveats(cfg){out.push_str(&format!("- Veri kapsamı: {note}\n"));}
    for r in crate::reports::REPORTS{let name=title(r);if let Some(t)=tables.get(&name){out.push_str(&format!("\n## {name}\n\n"));match t{Ok(t)=>out.push_str(&core::markdown_table(t,200)),Err(e)=>out.push_str(&format!("Hata: {}\n",esc(e)))}}}
    out
}
fn unique(dir:&Path,stem:&str,ext:&str,write:impl FnOnce(&mut fs::File)->Result<(),String>)->Result<PathBuf,String>{
    fs::create_dir_all(dir).map_err(|_|"Çıktı klasörü oluşturulamadı")?;
    for n in 0..1000{
        let suffix=if n==0{String::new()}else{format!("_{n}")};
        let p=dir.join(format!("{}{suffix}.{ext}",safe(stem)));
        match OpenOptions::new().write(true).create_new(true).open(&p){
            Ok(mut f)=>{let result=write(&mut f).and_then(|_|f.sync_all().map_err(|_|"Çıktı diske yazılamadı".into()));drop(f);if let Err(e)=result{let _=fs::remove_file(&p);return Err(e);}return Ok(p);}
            Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
            Err(_)=>return Err("Çıktı dosyası oluşturulamadı".into())
        }
    }
    Err("Çok fazla aynı isimli çıktı var".into())
}
pub fn csv(dir:&Path,name:&str,t:&Table)->Result<PathBuf,String>{unique(dir,name,"csv",|f|core::write_csv(f,t).map_err(|_|"CSV yazılamadı".into()))}
pub fn all(dir:&Path,tables:&Tables,s:&Snapshot)->Result<PathBuf,String>{
    let label=[&s.settings.prop,&s.settings.site,&s.settings.ad_site,&s.settings.ad].into_iter().find(|v|!v.is_empty()&&v.as_str()!=crate::settings::NONE&&v.as_str()!=crate::settings::ALL).map(|s|s.as_str()).unwrap_or("site");
    let label:String=label.split(" (").next().unwrap_or("site").chars().filter(|c|c.is_alphanumeric()).take(40).collect();
    let mode=["","_temiz","_direct_unassigned"].get(s.settings.mode).unwrap_or(&"");
    let stem=format!("rapor_{label}_{}_{}{mode}",s.range.0,s.range.1);
    unique(dir,&stem,"md",|f|f.write_all(markdown(tables,s).as_bytes()).map_err(|_|"Markdown yazılamadı".into()))
}
#[cfg(test)]
mod caveat_tests{use super::*;#[test]fn selected_sources(){let mut s=Settings::default();assert!(caveats(&s).is_empty());s.site="sc-domain:example.com".into();assert_eq!(caveats(&s),vec![SC_NOTE]);s.prop="GA4".into();s.ad="Ads".into();assert_eq!(caveats(&s),vec![SC_NOTE,COMBO_NOTE,ALL_AD_NOTE]);s.ad_site="example.com".into();assert_eq!(caveats(&s),vec![SC_NOTE,COMBO_NOTE]);}}
#[cfg(test)]
mod tests{use super::*;#[test]fn names(){assert_eq!(safe("CON"),"_CON");assert_eq!(safe("a/b:c"),"a_b_c");}}
