#![cfg_attr(all(target_os="windows",not(debug_assertions)),windows_subsystem="windows")]
use eframe::egui;
use gmetrics_desk::{core::{self,RANGES},reports::{REPORTS,Source}};
struct Desk{preset:usize,start:String,end:String,compare:bool,mode:usize,source:usize}
impl Default for Desk{fn default()->Self{let today=chrono::Local::now().date_naive();let r=core::resolve_range("Son 7 gün","","",today).unwrap_or((today,today));Self{preset:3,start:r.0.to_string(),end:r.1.to_string(),compare:true,mode:0,source:0}}}
impl eframe::App for Desk{
 fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){
    egui::CentralPanel::default().show(ctx,|ui|{
      ui.heading("GMetrics Desk · Rust");
      ui.label("Geliştirme önizlemesi — Google bağlantısı henüz uygulanmadı.");
      ui.separator();
      ui.horizontal_wrapped(|ui|{
        egui::ComboBox::from_label("Dönem").selected_text(RANGES[self.preset]).show_ui(ui,|ui|{for(i,s)in RANGES.iter().enumerate(){ui.selectable_value(&mut self.preset,i,*s);}});
        if self.preset==RANGES.len()-1{ui.text_edit_singleline(&mut self.start);ui.text_edit_singleline(&mut self.end);}
        ui.checkbox(&mut self.compare,"Önceki dönemle karşılaştır");
      });
      let today=chrono::Local::now().date_naive();
      match core::resolve_range(RANGES[self.preset],&self.start,&self.end,today){
        Ok((s,e))=>{ui.label(format!("{s} → {e}"));if self.compare{if let Some((ps,pe))=core::previous((s,e)){ui.label(format!("Önceki dönem: {ps} → {pe}"));}}}
        Err(e)=>{ui.colored_label(egui::Color32::RED,e);}
      }
      egui::ComboBox::from_label("Trafik").selected_text(["Tümü","Temiz trafik","Direct / Unassigned"][self.mode]).show_ui(ui,|ui|{for(i,s)in ["Tümü","Temiz trafik","Direct / Unassigned"].iter().enumerate(){ui.selectable_value(&mut self.mode,i,*s);}});
      ui.separator();
      ui.horizontal_wrapped(|ui|{for(i,s)in ["GA4","Search Console","AdSense","AD+GA"].iter().enumerate(){ui.selectable_value(&mut self.source,i,*s);}});
      let source=[Source::Ga,Source::Search,Source::Ads,Source::Combined][self.source];
      egui::ScrollArea::vertical().show(ui,|ui|{
        for r in REPORTS.iter().filter(|r|r.source==source){ui.group(|ui|{ui.strong(r.name);if !r.dims.is_empty(){ui.label(r.dims.join(" · "));}ui.small(if r.compare{"Dönem karşılaştırması desteklenir"}else{"Tek dönem"});});}
      });
    });
 }
}
fn main()->eframe::Result<()>{
 eframe::run_native("GMetrics Desk",eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1000.,700.]),..Default::default()},Box::new(|_|Ok(Box::new(Desk::default()))))
}
