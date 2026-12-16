#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]
use eframe::egui;
use gmetrics_desk::{
    client::Resources,
    core::{self, Cell, Kind, Table, RANGES},
    engine::Selection,
    export::{self, Snapshot, Tables},
    reports::{Source, REPORTS},
    settings::{self, Settings, ALL, MODES, NONE},
    worker::{Command, Event, Worker},
};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::mpsc::TryRecvError,
    time::{Duration, Instant},
};

#[derive(PartialEq, Eq)]
enum Busy {
    Idle,
    Connect,
    Fetch,
    Disconnect,
}
struct Desk {
    cfg: Settings,
    dir: String,
    out: String,
    worker: Worker,
    resources: Resources,
    connected: bool,
    busy: Busy,
    status: String,
    tables: Tables,
    snapshot: Option<Snapshot>,
    selected: Option<String>,
    source: usize,
    sort: Option<(usize, bool)>,
    order: Vec<usize>,
    theme_dark: bool,
    done: usize,
    total: usize,
    worker_alive: bool,
    cancel_requested: bool,
    fresh_login: bool,
    settings_dir: PathBuf,
    last_saved: Settings,
    preferences_dir: PathBuf,
    saved_preferences: Option<settings::UiPreferences>,
    next_save_attempt: Instant,
    sorts: BTreeMap<String, (usize, bool)>,
}
impl Default for Desk {
    fn default() -> Self {
        let dir = settings::data_dir();
        let (mut cfg, mut warning) = Settings::load(&dir);
        let preferences_dir = settings::preferences_dir();
        let saved_preferences = match settings::UiPreferences::load(&preferences_dir) {
            Ok(p) => p,
            Err(e) => {
                warning = Some(e);
                None
            }
        };
        if let Some(p) = &saved_preferences {
            cfg.theme_dark = p.theme_dark;
            cfg.output_dir = p.output_dir.clone();
        }
        let today = chrono::Local::now().date_naive();
        let r = core::resolve_range("Son 7 gün", "", "", today).unwrap_or((today, today));
        if cfg.start.is_empty() {
            cfg.start = r.0.to_string();
        }
        if cfg.end.is_empty() {
            cfg.end = r.1.to_string();
        }
        let out = cfg
            .output_dir
            .clone()
            .unwrap_or_else(|| dir.join("ciktilar").display().to_string());
        let theme_dark = cfg.theme_dark;
        let last_saved = cfg.clone();
        Self {
            cfg,
            dir: dir.display().to_string(),
            out,
            worker: Worker::start(),
            resources: Resources::default(),
            connected: false,
            busy: Busy::Idle,
            status: warning.unwrap_or_else(|| "Google hesabına bağlanın.".into()),
            tables: Tables::new(),
            snapshot: None,
            selected: None,
            source: 0,
            sort: None,
            order: vec![],
            theme_dark,
            done: 0,
            total: 0,
            worker_alive: true,
            cancel_requested: false,
            fresh_login: false,
            settings_dir: dir,
            last_saved,
            preferences_dir,
            saved_preferences,
            next_save_attempt: Instant::now(),
            sorts: BTreeMap::new(),
        }
    }
}
fn choice(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    current: &mut String,
    items: impl IntoIterator<Item = String>,
) -> bool {
    let before = current.clone();
    ui.label(label);
    egui::ComboBox::from_id_salt(id)
        .selected_text(current.as_str())
        .width(230.)
        .show_ui(ui, |ui| {
            for s in items {
                ui.selectable_value(current, s.clone(), s);
            }
        });
    *current != before
}
impl Desk {
    fn persist_preferences(&mut self) {
        self.cfg.theme_dark = self.theme_dark;
        if !self.out.trim().is_empty() {
            self.cfg.output_dir = Some(self.out.clone());
        }
        if Instant::now() < self.next_save_attempt {
            return;
        }
        let prefs = settings::UiPreferences {
            theme_dark: self.theme_dark,
            output_dir: self.cfg.output_dir.clone(),
        };
        let ui_result = settings::save_changed_preferences(
            &self.preferences_dir,
            &prefs,
            &mut self.saved_preferences,
        );
        let profile_result = if self.cfg != self.last_saved
            && self.settings_dir.join("client_secret.json").is_file()
        {
            self.cfg.save(&self.settings_dir).map(|()| {
                self.last_saved = self.cfg.clone();
            })
        } else {
            Ok(())
        };
        if let Err(e) = ui_result.and(profile_result) {
            self.status = format!("Ayar kaydı başarısız; yeniden denenecek: {e}");
            self.next_save_attempt = Instant::now() + Duration::from_secs(2);
        }
    }
    fn domains(&self) -> Vec<String> {
        self.resources
            .accounts
            .get(&self.cfg.ad)
            .and_then(|id| self.resources.ad_sites.get(id))
            .cloned()
            .unwrap_or_default()
    }
    fn mapping(&self) -> Option<gmetrics_desk::quality::ScopeMapping> {
        let m = gmetrics_desk::quality::ScopeMapping {
            property: self.resources.properties.get(&self.cfg.prop)?.clone(),
            site: self.cfg.site.clone(),
            account: self.resources.accounts.get(&self.cfg.ad)?.clone(),
            ad_site: self.cfg.ad_site.clone(),
        };
        if m.valid()
            && self.resources.sites.contains(&m.site)
            && self.domains().contains(&m.ad_site)
        {
            Some(m)
        } else {
            None
        }
    }
    fn validate_choices(&mut self) {
        if !self.resources.properties.contains_key(&self.cfg.prop) {
            self.cfg.prop = NONE.into();
        }
        if !self.resources.sites.contains(&self.cfg.site) {
            self.cfg.site = NONE.into();
        }
        if !self.resources.accounts.contains_key(&self.cfg.ad) {
            self.cfg.ad = NONE.into();
        }
        if self.cfg.ad == NONE {
            self.cfg.ad_site = ALL.into();
        } else if self.cfg.ad_site != ALL && !self.domains().contains(&self.cfg.ad_site) {
            self.cfg.ad_site = NONE.into();
        }
    }
    fn send(&mut self, cmd: Command, busy: Busy) {
        if self.worker.commands.send(cmd).is_ok() {
            self.busy = busy;
        } else {
            self.worker_alive = false;
            self.busy = Busy::Idle;
            self.connected = false;
            self.status = "Arka plan işçisi kapandı; uygulamayı yeniden açın.".into();
        }
    }
    fn poll(&mut self) {
        loop {
            match self.worker.events.try_recv() {
                Ok(Event::Connected(r)) => {
                    self.resources = r;
                    self.connected = true;
                    self.validate_choices();
                    self.busy = Busy::Idle;
                    self.status = if self.resources.warnings.is_empty() {
                        "Google bağlantısı hazır.".into()
                    } else {
                        self.resources.warnings.join(" · ")
                    };
                    if let Err(e) = self.cfg.save(&PathBuf::from(&self.dir)) {
                        self.status.push_str(&format!(" · {e}"));
                    }
                }
                Ok(Event::Report(r)) => {
                    let key = export::title(&r.report);
                    let first = self.selected.is_none() && r.result.is_ok();
                    let refresh = self.selected.as_ref() == Some(&key);
                    self.tables.insert(key.clone(), r.result);
                    self.done += 1;
                    if first {
                        self.selected = Some(key);
                        self.source = match r.report.source {
                            Source::Ga => 0,
                            Source::Search => 1,
                            Source::Ads => 2,
                            Source::Combined => 3,
                        };
                        self.sort = None;
                        self.reorder();
                    } else if refresh {
                        self.reorder();
                    }
                }
                Ok(Event::Finished { complete, warnings }) => {
                    self.busy = Busy::Idle;
                    self.cancel_requested = false;
                    if let Some(s) = self.snapshot.as_mut() {
                        s.complete = complete;
                    }
                    let failures = self.tables.values().filter(|t| t.is_err()).count();
                    self.status = format!(
                        "{}{} rapor hazır · {} hata",
                        if complete { "" } else { "Durduruldu · " },
                        self.tables.len() - failures,
                        failures
                    );
                    if !warnings.is_empty() {
                        self.status
                            .push_str(&format!(" · {}", warnings.join(" · ")));
                    }
                }
                Ok(Event::Failed(e)) => {
                    if self.busy == Busy::Connect {
                        self.connected = false;
                    }
                    self.busy = Busy::Idle;
                    self.cancel_requested = false;
                    self.status = e;
                }
                Ok(Event::Disconnected) => {
                    self.connected = false;
                    self.resources = Resources::default();
                    self.tables.clear();
                    self.snapshot = None;
                    self.selected = None;
                    self.order.clear();
                    self.sort = None;
                    self.sorts.clear();
                    self.busy = Busy::Idle;
                    self.status="Google bağlantısı kapatıldı. Ekrandaki raporlar temizlendi; kaydedilmiş dosyalar korunuyor.".into();
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.worker_alive = false;
                    self.connected = false;
                    self.busy = Busy::Idle;
                    self.status = "Arka plan işçisi kapandı; uygulamayı yeniden açın.".into();
                    break;
                }
            }
        }
    }
    fn range(&self) -> Result<core::Range, String> {
        core::resolve_range(
            &self.cfg.range,
            &self.cfg.start,
            &self.cfg.end,
            chrono::Local::now().date_naive(),
        )
    }
    fn fetch(&mut self) {
        if self.cfg.ad != NONE && self.cfg.ad_site == NONE {
            self.status = "AdSense sitesini veya Tüm hesap seçeneğini açıkça seçin.".into();
            return;
        }
        let range = match self.range() {
            Ok(r) => r,
            Err(e) => {
                self.status = e;
                return;
            }
        };
        let previous = if self.cfg.compare {
            core::previous(range)
        } else {
            None
        };
        if self.cfg.compare && previous.is_none() {
            self.status = "Karşılaştırma dönemi hesaplanamadı.".into();
            return;
        }
        let s = Selection {
            property: self.resources.properties.get(&self.cfg.prop).cloned(),
            site: self
                .resources
                .sites
                .iter()
                .find(|v| *v == &self.cfg.site)
                .cloned(),
            account: self.resources.accounts.get(&self.cfg.ad).cloned(),
            ad_site: (self.cfg.ad_site != ALL).then(|| self.cfg.ad_site.clone()),
            range,
            previous,
            mode: self.cfg.mode as u8,
            channels: self.cfg.excluded_channels.clone(),
            confirmed_mapping: self
                .cfg
                .confirmed_mapping
                .clone()
                .filter(|m| self.mapping().as_ref() == Some(m)),
        };
        self.total = REPORTS
            .iter()
            .filter(|r| match r.source {
                Source::Ga => s.property.is_some(),
                Source::Search => s.site.is_some(),
                Source::Ads => s.account.is_some(),
                Source::Combined => s.property.is_some() && s.account.is_some(),
            })
            .count();
        if self.total == 0 {
            self.status = "En az bir Google kaynağı seçin.".into();
            return;
        }
        self.tables.clear();
        self.selected = None;
        self.order.clear();
        self.sort = None;
        self.sorts.clear();
        self.done = 0;
        self.snapshot = Some(Snapshot {
            settings: self.cfg.clone(),
            range,
            previous,
            complete: false,
            expected: self.total,
        });
        self.worker.reset_cancel();
        self.cancel_requested = false;
        let warning = self.cfg.save(&PathBuf::from(&self.dir)).err();
        self.status = warning.unwrap_or_else(|| "Raporlar getiriliyor…".into());
        self.send(Command::Fetch(Box::new(s)), Busy::Fetch);
    }
    fn table(&self) -> Option<&Table> {
        self.selected
            .as_ref()
            .and_then(|n| self.tables.get(n))
            .and_then(|t| t.as_ref().ok())
    }
    fn reorder(&mut self) {
        self.order = self
            .table()
            .map(|t| (0..t.rows.len()).collect())
            .unwrap_or_default();
    }
    fn save_csv(&mut self) {
        if self.out.trim().is_empty() {
            self.status = "Çıktı klasörü boş olamaz.".into();
            return;
        }
        let result = match (self.selected.as_ref(), self.table()) {
            (Some(n), Some(t)) => export::csv(&PathBuf::from(&self.out), n, t),
            _ => Err("Geçerli tablo seçin.".into()),
        };
        self.status = match result {
            Ok(p) => format!("CSV kaydedildi: {}", p.display()),
            Err(e) => e,
        };
    }
    fn save_all(&mut self) {
        if self.out.trim().is_empty() {
            self.status = "Çıktı klasörü boş olamaz.".into();
            return;
        }
        let result = self
            .snapshot
            .as_ref()
            .ok_or_else(|| "Rapor yok".to_owned())
            .and_then(|s| export::all(&PathBuf::from(&self.out), &self.tables, s));
        self.status = match result {
            Ok(p) => format!("Markdown kaydedildi: {}", p.display()),
            Err(e) => e,
        };
    }
}
impl eframe::App for Desk {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
        if self.busy != Busy::Idle {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        let idle = self.busy == Busy::Idle;
        egui::TopBottomPanel::top("controls").show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.heading("GMetrics Desk");
                ui.label(if self.connected{format!("● Bağlı · {}",self.resources.session_origin)}else{"○ Bağlı değil".into()});
                if ui.checkbox(&mut self.theme_dark,"Koyu tema").changed(){ctx.set_visuals(if self.theme_dark{egui::Visuals::dark()}else{egui::Visuals::light()});}
                if ui.add_enabled(idle&&self.worker_alive,egui::Button::new(if self.connected{"Bağlantıyı kes"}else{"Google'a bağlan"})).clicked(){
                    if self.connected{self.send(Command::Disconnect,Busy::Disconnect);}else{
                        let dir=PathBuf::from(self.dir.trim());
                        if dir.join("client_secret.json").is_file(){
                            self.dir=dir.display().to_string();
                            let remember=self.cfg.remember;let reuse_python=self.cfg.reuse_python;let fresh=self.fresh_login;
                            let (cfg,warning)=Settings::load(&dir);
                            if dir!=self.settings_dir{
                                self.cfg=cfg;self.settings_dir=dir.clone();self.last_saved=self.cfg.clone();
                                // Global UI preferences remain independent of credential profiles.
                                self.cfg.theme_dark=self.theme_dark;
                                self.cfg.output_dir=Some(self.out.clone());
                            }
                            self.cfg.remember=remember;self.cfg.reuse_python=reuse_python;
                            if fresh{self.cfg.confirmed_mapping=None;self.cfg.prop=NONE.into();self.cfg.site=NONE.into();self.cfg.ad=NONE.into();self.cfg.ad_site=ALL.into();}
                            self.status=warning.unwrap_or_else(||"Google bağlantısı açılıyor…".into());
                            self.worker.reset_cancel();self.cancel_requested=false;self.send(Command::Connect{dir,remember,reuse_python,fresh},Busy::Connect);}
                        else{self.status="Seçilen klasörde client_secret.json bulunamadı.".into();}
                    }
                }
            });
            ui.add_enabled_ui(idle&&!self.connected,|ui|{
                ui.horizontal(|ui|{ui.label("Kimlik / ayar klasörü");ui.add(egui::TextEdit::singleline(&mut self.dir).desired_width(420.));});
                ui.horizontal_wrapped(|ui|{
                    ui.checkbox(&mut self.fresh_login,"Başka hesapla / yeni tarayıcı girişi");
                    ui.add_enabled(!self.fresh_login,egui::Checkbox::new(&mut self.cfg.reuse_python,"Eski Python oturumunu kullan"));
                    if gmetrics_desk::credential::available(){
                        ui.checkbox(&mut self.cfg.remember,"Windows'ta oturumu hatırla");
                        if ui.button("Yalnız yerel Rust kaydını sil").clicked(){
                            self.status=match gmetrics_desk::auth::forget(&PathBuf::from(&self.dir).join("client_secret.json")){
                                Ok(())=>{self.cfg.remember=false;self.cfg.reuse_python=false;self.fresh_login=true;match self.cfg.save(&self.settings_dir){Ok(())=>"Windows'taki Rust kaydı silindi. Sonraki giriş yeni tarayıcıdan; Python tokenı ve Google izinleri değiştirilmedi.".into(),Err(e)=>format!("Oturum silindi; {e}")}},Err(e)=>e
                            };
                        }
                    }
                    ui.hyperlink_to("Google erişim izinlerini yönet","https://myaccount.google.com/connections");
                });
            });
            ui.separator();
            ui.add_enabled_ui(idle&&self.connected,|ui|{
                ui.horizontal_wrapped(|ui|{
                    let props=std::iter::once(NONE.into()).chain(self.resources.properties.keys().cloned()).collect::<Vec<_>>();
                    if choice(ui,"ga","GA4",&mut self.cfg.prop,props){
                        self.cfg.site=NONE.into();self.cfg.ad_site=if self.cfg.ad==NONE{ALL.into()}else{NONE.into()};self.cfg.confirmed_mapping=None;
                    }
                    let sites=std::iter::once(NONE.into()).chain(self.resources.sites.iter().cloned()).collect::<Vec<_>>();
                    if choice(ui,"sc","Search Console",&mut self.cfg.site,sites){self.cfg.confirmed_mapping=None;if self.cfg.ad!=NONE{self.cfg.ad_site=NONE.into();}}
                });
                ui.horizontal_wrapped(|ui|{
                    let accounts=std::iter::once(NONE.into()).chain(self.resources.accounts.keys().cloned()).collect::<Vec<_>>();
                    if choice(ui,"ads","AdSense",&mut self.cfg.ad,accounts){self.cfg.ad_site=if self.cfg.ad==NONE{ALL.into()}else{NONE.into()};self.cfg.confirmed_mapping=None;}
                    let domains=std::iter::once(NONE.into()).chain(std::iter::once(ALL.into())).chain(self.domains()).collect::<Vec<_>>();
                    if choice(ui,"adsite","AdSense sitesi",&mut self.cfg.ad_site,domains){self.cfg.confirmed_mapping=None;}
                });
                if self.cfg.prop!=NONE{
                    if let Some(s)=core::unique_site_match(&self.cfg.prop,&self.resources.sites){ui.small(format!("SC ad önerisi (doğrulanmadı; elle seçin): {s}"));}
                    if let Some(s)=core::unique_site_match(&self.cfg.prop,&self.domains()){ui.small(format!("AdSense ad önerisi (doğrulanmadı; elle seçin): {s}"));}
                }
                if self.cfg.prop!=NONE&&self.cfg.ad!=NONE{
                    let mapping=self.mapping();let mut confirmed=mapping.is_some()&&self.cfg.confirmed_mapping.as_ref()==mapping.as_ref();
                    if ui.add_enabled(mapping.is_some(),egui::Checkbox::new(&mut confirmed,"GA4, SC domain ve AdSense aynı site kapsamına ait; doğruladım")).changed(){self.cfg.confirmed_mapping=if confirmed{mapping.clone()}else{None};}
                    if self.cfg.ad_site==ALL {ui.small("Oran yok: AdSense tüm hesap seçili.");}
                    else if self.cfg.ad_site==NONE {ui.small("Oran yok: AdSense sitesini seçin.");}
                    else if self.cfg.site==NONE {ui.small("Oran yok: Search Console domain mülkü seçin.");}
                    else if let Some(reason)=gmetrics_desk::quality::scope_issue(&self.cfg.site,&self.cfg.ad_site){ui.small(reason);}
                    else if mapping.is_none(){ui.small("Oran yok: seçilen kimlikler mevcut kaynak listesinde doğrulanamadı.");}
                    else if !confirmed{ui.small("Oran yok: kaynak eşlemesini açıkça onaylayın.");}
                    else{ui.small("Eşleme onaylı; GA alan adı, veri kalitesi, tarih ve saat dilimi Getir sırasında ayrıca doğrulanır.");}
                }
                ui.horizontal_wrapped(|ui|{
                    choice(ui,"range","Dönem",&mut self.cfg.range,RANGES.iter().map(|s|s.to_string()));
                    if self.cfg.range=="Özel aralık"{ui.add(egui::TextEdit::singleline(&mut self.cfg.start).desired_width(100.).hint_text("YYYY-AA-GG"));ui.add(egui::TextEdit::singleline(&mut self.cfg.end).desired_width(100.).hint_text("YYYY-AA-GG"));}
                    ui.checkbox(&mut self.cfg.compare,"Karşılaştır");
                    egui::ComboBox::from_label("Trafik").selected_text(MODES.get(self.cfg.mode).unwrap_or(&"Tümü").to_string()).show_ui(ui,|ui|{for(i,s)in MODES.iter().enumerate(){ui.selectable_value(&mut self.cfg.mode,i,*s);}});
                    if ui.button("Getir").clicked(){self.fetch();}
                });
            });
            match self.range(){Ok((s,e))=>{ui.label(format!("{s} → {e}"));if self.cfg.compare{if let Some((ps,pe))=core::previous((s,e)){ui.small(format!("Önceki dönem: {ps} → {pe}"));}}}Err(e)=>{ui.colored_label(egui::Color32::RED,e);}}
            ui.small(settings::channel_filter_note(self.cfg.mode,&self.cfg.excluded_channels));
            ui.small(format!("Temiz/şüpheli özel raporlarının kanal ayrımı (bot tespiti değil): {}",settings::effective_channels(&self.cfg.excluded_channels).join(", ")));
            if self.busy==Busy::Fetch{
                ui.horizontal(|ui|{
                    ui.add(egui::ProgressBar::new(self.done as f32/self.total.max(1) as f32).desired_width(260.).text(format!("{} / {}",self.done,self.total)));
                    if ui.add_enabled(!self.cancel_requested,egui::Button::new("Durdur")).clicked(){self.worker.cancel();self.cancel_requested=true;self.status="Durdurma istendi; en geç mevcut ağ bekleyişi tamamlanınca.".into();}
                });
            }
            else if self.busy==Busy::Connect{
                ui.horizontal(|ui|{ui.spinner();if ui.add_enabled(!self.cancel_requested,egui::Button::new("Girişi durdur")).clicked(){self.worker.cancel();self.cancel_requested=true;self.status="Giriş durduruluyor…".into();}});
            }else if self.busy!=Busy::Idle{ui.spinner();}
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Çıktı klasörü");
                ui.add(egui::TextEdit::singleline(&mut self.out).desired_width(300.));
                let can_csv = idle && self.table().is_some();
                let can_all = idle && !self.tables.is_empty() && self.snapshot.is_some();
                if ui
                    .add_enabled(can_csv, egui::Button::new("CSV kaydet"))
                    .clicked()
                {
                    self.save_csv();
                }
                if ui
                    .add_enabled(can_all, egui::Button::new("Tümünü Markdown kaydet"))
                    .clicked()
                {
                    self.save_all();
                }
                if ui.button("Klasörü aç").clicked() {
                    let path = PathBuf::from(self.out.trim());
                    if self.out.trim().is_empty() || !path.is_dir() {
                        self.status =
                            "Önce geçerli bir çıktı klasörü seçin veya rapor kaydedin.".into();
                    } else if open::that(&path).is_err() {
                        self.status = "Çıktı klasörü açılamadı.".into();
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("reports")
            .default_width(260.)
            .show(ctx, |ui| {
                ui.heading("Raporlar");
                ui.horizontal_wrapped(|ui| {
                    for (i, s) in ["GA4", "SC", "AdSense", "AD+GA"].iter().enumerate() {
                        ui.selectable_value(&mut self.source, i, *s);
                    }
                });
                let source =
                    [Source::Ga, Source::Search, Source::Ads, Source::Combined][self.source];
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for r in REPORTS.iter().filter(|r| r.source == source) {
                        let name = export::title(r);
                        let prefix = match self.tables.get(&name) {
                            Some(Ok(_)) => "✓ ",
                            Some(Err(_)) => "! ",
                            None => "",
                        };
                        if ui
                            .selectable_label(
                                self.selected.as_ref() == Some(&name),
                                format!("{prefix}{}", r.name),
                            )
                            .clicked()
                        {
                            self.sort = self.sorts.get(&name).copied();
                            self.selected = Some(name);
                            self.reorder();
                        }
                    }
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(name) = self.selected.clone() {
                ui.heading(&name);
                if let Some(s) = &self.snapshot {
                    ui.small(format!(
                        "Rapor dönemi: {} → {} · {}",
                        s.range.0,
                        s.range.1,
                        MODES.get(s.settings.mode).unwrap_or(&"Tümü")
                    ));
                    ui.small(format!(
                        "GA4: {} · SC: {} · AdSense: {} / {}",
                        s.settings.prop, s.settings.site, s.settings.ad, s.settings.ad_site
                    ));
                    if !s.complete {
                        ui.small("Rapor toplama devam ediyor veya kısmi sonuç gösteriliyor.");
                    }
                    for note in export::caveats(&s.settings) {
                        if (name.starts_with("SC ·") && note == export::SC_NOTE)
                            || (name.starts_with("AD+GA") && note != export::SC_NOTE)
                        {
                            ui.small(note);
                        }
                    }
                }
                let mut clicked = None;
                match self.tables.get(&name) {
                    Some(Ok(t)) => {
                        ui.small(format!("{} satır", t.rows.len()));
                        for note in &t.notes {
                            ui.small(note);
                        }
                        let widths: Vec<f32> = t
                            .cols
                            .iter()
                            .map(|c| if c.kind == Kind::Text { 230. } else { 140. })
                            .collect();
                        egui::ScrollArea::horizontal().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (i, c) in t.cols.iter().enumerate() {
                                    let suffix = match self.sort {
                                        Some((j, true)) if i == j => " ↑",
                                        Some((j, false)) if i == j => " ↓",
                                        _ => "",
                                    };
                                    if ui
                                        .add_sized(
                                            [widths[i], 26.],
                                            egui::Button::new(format!("{}{suffix}", c.label)),
                                        )
                                        .clicked()
                                    {
                                        clicked = Some(i);
                                    }
                                }
                            });
                            egui::ScrollArea::vertical().show_rows(
                                ui,
                                24.,
                                self.order.len(),
                                |ui, range| {
                                    for row_index in range {
                                        let idx = self.order[row_index];
                                        let row = &t.rows[idx];
                                        ui.horizontal(|ui| {
                                            for (i, (col, cell)) in
                                                t.cols.iter().zip(row).enumerate()
                                            {
                                                let text = core::format_cell(cell, col.kind);
                                                let mut rich = egui::RichText::new(&text);
                                                if col.kind == Kind::Delta {
                                                    if let Cell::Number(n) = cell {
                                                        let inv = t
                                                            .row_invert
                                                            .get(idx)
                                                            .copied()
                                                            .unwrap_or(t.invert_delta);
                                                        if *n != 0.0 {
                                                            rich =
                                                                rich.color(if (*n > 0.0) != inv {
                                                                    egui::Color32::from_rgb(
                                                                        40, 150, 85,
                                                                    )
                                                                } else {
                                                                    egui::Color32::from_rgb(
                                                                        210, 80, 75,
                                                                    )
                                                                });
                                                        }
                                                    }
                                                }
                                                ui.add_sized(
                                                    [widths[i], 24.],
                                                    egui::Label::new(rich).truncate(),
                                                )
                                                .on_hover_text(text);
                                            }
                                        });
                                    }
                                },
                            );
                        });
                    }
                    Some(Err(e)) => {
                        ui.colored_label(egui::Color32::RED, e);
                    }
                    None => {
                        ui.label("Bu rapor henüz getirilmedi.");
                    }
                }
                if let Some(i) = clicked {
                    let asc = !matches!(self.sort,Some((j,true)) if j==i);
                    if let Some(Ok(t)) = self.tables.get_mut(&name) {
                        core::sort_table(t, i, asc);
                    }
                    self.sort = Some((i, asc));
                    self.sorts.insert(name.clone(), (i, asc));
                    self.reorder();
                }
            } else {
                ui.heading("Raporlarınız burada görünecek");
                ui.label("Google hesabına bağlanın, kaynakları seçin ve Getir düğmesine basın.");
            }
        });
        self.persist_preferences();
        if self.next_save_attempt > Instant::now() {
            ctx.request_repaint_after(
                self.next_save_attempt
                    .saturating_duration_since(Instant::now()),
            );
        }
    }
}
fn main() -> eframe::Result<()> {
    if std::env::args_os().any(|a| a == "--self-test") {
        std::process::exit(if gmetrics_desk::smoke::run().is_ok() {
            0
        } else {
            1
        });
    }
    eframe::run_native(
        "GMetrics Desk",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1180., 780.])
                .with_min_inner_size([760., 500.]),
            ..Default::default()
        },
        Box::new(|cc| {
            let desk = Desk::default();
            cc.egui_ctx.set_visuals(if desk.theme_dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            });
            Ok(Box::new(desk))
        }),
    )
}
