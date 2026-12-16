//! Report execution, with an isolated cache per fetch.
use crate::{
    client::GoogleClient,
    core::{self, Cell, Column, Kind, Range, Rows, Table},
    reports::{Report, Source, REPORTS},
};
// Transport abstraction lets the report engine be tested without accounts or network.
pub trait ReportApi {
    fn begin_fetch(&mut self) {}
    fn metadata(&self, _r: &Report, _range: Range, _mode: u8) -> Option<crate::quality::Metadata> {
        None
    }
    fn verify_hosts(&mut self, _mapping: &crate::quality::ScopeMapping, _range: Range) -> bool {
        false
    }
    fn host_diagnostic(
        &mut self,
        mapping: &crate::quality::ScopeMapping,
        range: Range,
    ) -> Result<(), String> {
        if self.verify_hosts(mapping, range) {
            Ok(())
        } else {
            Err("GA alan adı doğrulanamadı.".into())
        }
    }
    fn ga(
        &mut self,
        prop: &str,
        r: &Report,
        range: Range,
        prev: Option<Range>,
        mode: u8,
        channels: &[String],
    ) -> Result<(Rows, Option<Rows>), String>;
    fn sc(&mut self, site: &str, r: &Report, range: Range) -> Result<Rows, String>;
    fn ads(
        &mut self,
        account: &str,
        site: Option<&str>,
        r: &Report,
        range: Range,
    ) -> Result<Rows, String>;
}
impl ReportApi for GoogleClient {
    fn begin_fetch(&mut self) {
        self.clear_metadata();
    }
    fn metadata(&self, r: &Report, range: Range, mode: u8) -> Option<crate::quality::Metadata> {
        self.report_metadata(r, range, mode)
    }
    fn host_diagnostic(
        &mut self,
        m: &crate::quality::ScopeMapping,
        range: Range,
    ) -> Result<(), String> {
        let r = Report {
            source: Source::Ga,
            name: "Kapsam doğrulama",
            dims: &["hostName"],
            metrics: &["eventCount"],
            compare: false,
            order_dim: true,
            special: None,
        };
        let (rows, _) = GoogleClient::ga(self, &m.property, &r, range, None, 0, &[])?;
        if !self.report_metadata(&r, range, 0).is_some_and(|meta| {
            !meta.partial && meta.zone.is_some() && !meta.restricted("eventCount")
        }) {
            return Err("GA alan adı kontrolünün kalite veya erişim bilgisi yetersiz.".into());
        }
        diagnose_hosts(&rows, &m.ad_site)
    }
    fn ga(
        &mut self,
        p: &str,
        r: &Report,
        d: Range,
        v: Option<Range>,
        m: u8,
        c: &[String],
    ) -> Result<(Rows, Option<Rows>), String> {
        GoogleClient::ga(self, p, r, d, v, m, c)
    }
    fn sc(&mut self, s: &str, r: &Report, d: Range) -> Result<Rows, String> {
        GoogleClient::sc(self, s, r, d)
    }
    fn ads(&mut self, a: &str, s: Option<&str>, r: &Report, d: Range) -> Result<Rows, String> {
        GoogleClient::ads(self, a, s, r, d)
    }
}
fn diagnose_hosts(rows: &Rows, domain: &str) -> Result<(), String> {
    if rows.is_empty() {
        return Err("GA alan adı kontrolünde satır yok.".into());
    }
    if rows.len() != 1 {
        return Err("GA birden fazla alan adı döndürdü; kapsam birleştirilemez.".into());
    }
    let (key, values) = rows.first_key_value().ok_or("GA alan adı yok")?;
    if key.len() != 1 || !values.first().is_some_and(|n| n.is_finite() && *n > 0.) {
        return Err("GA alan adı veya olay sayısı doğrulanamadı.".into());
    }
    if key[0].eq_ignore_ascii_case(domain) {
        return Ok(());
    }
    if key[0].eq_ignore_ascii_case(&format!("www.{domain}")) {
        return Err("GA www alan adı ile AdSense kök alanı farklı; alias eşdeğerliği otomatik kabul edilmez.".into());
    }
    Err("GA alan adı AdSense site alanıyla tam eşleşmiyor.".into())
}
#[derive(Clone, Debug)]
pub struct Selection {
    pub property: Option<String>,
    pub site: Option<String>,
    pub account: Option<String>,
    pub ad_site: Option<String>,
    pub range: Range,
    pub previous: Option<Range>,
    pub mode: u8,
    pub channels: Vec<String>,
    pub confirmed_mapping: Option<crate::quality::ScopeMapping>,
}
impl Selection {
    fn mapping(&self) -> Option<&crate::quality::ScopeMapping> {
        self.confirmed_mapping.as_ref().filter(|m| {
            m.valid()
                && self.property.as_deref() == Some(m.property.as_str())
                && self.site.as_deref() == Some(m.site.as_str())
                && self.account.as_deref() == Some(m.account.as_str())
                && self.ad_site.as_deref() == Some(m.ad_site.as_str())
        })
    }
}
pub struct ReportResult {
    pub report: Report,
    pub result: Result<Table, String>,
}
#[derive(Default)]
struct Cache {
    split_clean: Option<Result<Rows, String>>,
    split_bot: Option<Result<Rows, String>>,
    ad_daily: Option<Result<Rows, String>>,
}
fn metric(name: &str) -> (&str, Kind) {
    use Kind::*;
    match name {
        "activeUsers" => ("Kullanıcı", Int),
        "newUsers" => ("Yeni kullanıcı", Int),
        "sessions" => ("Oturum", Int),
        "engagedSessions" => ("Etkileşimli oturum", Int),
        "screenPageViews" => ("Görüntüleme", Int),
        "screenPageViewsPerSession" => ("Oturum başı görüntüleme", Float),
        "averageSessionDuration" => ("Ort. oturum süresi", Duration),
        "engagementRate" => ("Etkileşim oranı", Percent),
        "bounceRate" => ("Hemen çıkma", Percent),
        "eventCount" => ("Olay sayısı", Int),
        "totalAdRevenue" => ("Reklam geliri", Money),
        "publisherAdImpressions" => ("Reklam gösterimi", Int),
        "publisherAdClicks" => ("Reklam tıklaması", Int),
        "clicks" | "CLICKS" => ("Tıklama", Int),
        "impressions" | "IMPRESSIONS" => ("Gösterim", Int),
        "ctr" => ("TO (CTR)", Percent),
        "position" => ("Ort. sıra", Position),
        "ESTIMATED_EARNINGS" => ("Kazanç", Money),
        "PAGE_VIEWS" => ("Sayfa görüntüleme", Int),
        "PAGE_VIEWS_RPM" => ("Sayfa RPM", Money),
        "COST_PER_CLICK" => ("TBM", Money),
        "PAGE_VIEWS_CTR" => ("Sayfa TO", Percent),
        _ => (name, Float),
    }
}
fn dimension(name: &str) -> &str {
    match name {
        "pageTitle" => "Sayfa başlığı",
        "pagePath" => "Sayfa yolu",
        "landingPage" => "Giriş sayfası",
        "sessionDefaultChannelGroup" => "Kanal",
        "sessionSource" => "Kaynak",
        "sessionMedium" => "Ortam",
        "country" | "COUNTRY_NAME" => "Ülke",
        "city" => "Şehir",
        "device" | "deviceCategory" => "Cihaz",
        "browser" => "Tarayıcı",
        "operatingSystem" => "İşletim sistemi",
        "newVsReturning" => "Kullanıcı türü",
        "date" | "DATE" => "Tarih",
        "hour" => "Saat",
        "dayOfWeekName" => "Gün",
        "eventName" => "Olay",
        "query" => "Sorgu",
        "page" => "Sayfa",
        "PLATFORM_TYPE_NAME" => "Platform",
        "AD_UNIT_NAME" => "Reklam birimi",
        "OWNED_SITE_DOMAIN_NAME" => "Site",
        _ => name,
    }
}
fn col(s: &str, k: Kind) -> Column {
    Column {
        label: s.into(),
        kind: k,
    }
}
fn split_daily_table(clean: &Rows, bot: &Rows) -> Table {
    let keys: std::collections::BTreeSet<_> = clean.keys().chain(bot.keys()).cloned().collect();
    Table {
        cols: vec![
            col("Tarih", Kind::Text),
            col("Temiz oturum", Kind::Int),
            col("Temiz etkileşimli", Kind::Int),
            col("Şüpheli oturum", Kind::Int),
            col("Şüpheli etkileşimli", Kind::Int),
        ],
        rows: keys
            .into_iter()
            .filter_map(|k| {
                Some(vec![
                    Cell::Text(k.first()?.clone()),
                    core::metric_cell(clean, &k, 0, Kind::Int),
                    core::metric_cell(clean, &k, 1, Kind::Int),
                    core::metric_cell(bot, &k, 0, Kind::Int),
                    core::metric_cell(bot, &k, 1, Kind::Int),
                ])
            })
            .collect(),
        ..Default::default()
    }
}
fn split_summary_table(
    r: &Report,
    all: &Rows,
    clean: &Rows,
    bot: &Rows,
    prev: Option<&Rows>,
) -> Table {
    let mut t = Table {
        cols: vec![
            col("Metrik", Kind::Text),
            col("Temiz", Kind::Text),
            col("Dışlanan kanallar", Kind::Text),
            col("Toplam", Kind::Text),
        ],
        ..Default::default()
    };
    if prev.is_some() {
        t.cols.extend([
            col("Temiz (önceki dönem)", Kind::Text),
            col("Temiz değişim", Kind::Delta),
        ]);
    }
    for (i, m) in r.metrics.iter().enumerate() {
        let (label, k) = metric(m);
        let c = core::metric_cell(clean, &[], i, k);
        let mut row = vec![
            Cell::Text(label.into()),
            core::display_cell(&c, k),
            core::display_cell(&core::metric_cell(bot, &[], i, k), k),
            core::display_cell(&core::metric_cell(all, &[], i, k), k),
        ];
        if let Some(p) = prev {
            let p = core::metric_cell(p, &[], i, k);
            row.extend([core::display_cell(&p, k), core::cell_delta(&c, &p)]);
        }
        t.rows.push(row);
        t.row_invert
            .push(matches!(label, "Hemen çıkma" | "Ort. sıra"));
    }
    t
}
fn get_split(client: &mut impl ReportApi, s: &Selection, cache: &mut Cache) -> Result<(), String> {
    let prop = s.property.as_deref().ok_or("GA4 mülkü seçilmedi")?;
    let r = REPORTS
        .iter()
        .find(|r| r.special == Some("split_daily"))
        .ok_or("Günlük rapor tanımı yok")?;
    if cache.split_clean.is_none() {
        cache.split_clean = Some(
            client
                .ga(prop, r, s.range, None, 1, &s.channels)
                .map(|(rows, _)| rows),
        );
    }
    if cache.split_bot.is_none() {
        cache.split_bot = Some(
            client
                .ga(prop, r, s.range, None, 2, &s.channels)
                .map(|(rows, _)| rows),
        );
    }
    cached(&cache.split_clean)?;
    cached(&cache.split_bot)?;
    Ok(())
}
fn cached<T>(value: &Option<Result<T, String>>) -> Result<&T, String> {
    value
        .as_ref()
        .ok_or_else(|| "Önbellek verisi yok".to_owned())?
        .as_ref()
        .map_err(Clone::clone)
}
fn get_ad_daily(
    client: &mut impl ReportApi,
    s: &Selection,
    cache: &mut Cache,
) -> Result<(), String> {
    if cache.ad_daily.is_none() {
        let account = s.account.as_deref().ok_or("AdSense hesabı seçilmedi")?;
        let r = REPORTS
            .iter()
            .find(|r| r.source == Source::Ads && r.dims == ["DATE"])
            .ok_or("AdSense günlük rapor tanımı yok")?;
        cache.ad_daily = Some(client.ads(account, s.ad_site.as_deref(), r, s.range));
    }
    cached(&cache.ad_daily)?;
    Ok(())
}
fn execute(
    client: &mut impl ReportApi,
    r: &Report,
    s: &Selection,
    cache: &mut Cache,
) -> Result<Table, String> {
    let prev = if r.compare { s.previous } else { None };
    let labels: Vec<_> = r.dims.iter().map(|d| dimension(d)).collect();
    let specs: Vec<_> = r.metrics.iter().map(|m| metric(m)).collect();
    let (c, p) = match r.source {
        Source::Ga => {
            let prop = s.property.as_deref().ok_or("GA4 mülkü seçilmedi")?;
            match r.special {
                Some("split_daily") => {
                    get_split(client, s, cache)?;
                    let (c, b) = (cached(&cache.split_clean)?, cached(&cache.split_bot)?);
                    let mut t = split_daily_table(c, b);
                    let cm = client.metadata(r, s.range, 1);
                    let bm = client.metadata(r, s.range, 2);
                    for row in &mut t.rows {
                        for (i, name) in r.metrics.iter().enumerate() {
                            if restricted(cm.as_ref(), name) {
                                row[1 + i] = Cell::Empty;
                            }
                            if restricted(bm.as_ref(), name) {
                                row[3 + i] = Cell::Empty;
                            }
                        }
                    }
                    add_metadata(&mut t, "GA temiz", client.metadata(r, s.range, 1).as_ref());
                    add_metadata(
                        &mut t,
                        "GA dışlanan",
                        client.metadata(r, s.range, 2).as_ref(),
                    );
                    return Ok(t);
                }
                Some("split_summary") => {
                    let (all, _) = client.ga(prop, r, s.range, None, 0, &s.channels)?;
                    let (c, p) = client.ga(prop, r, s.range, prev, 1, &s.channels)?;
                    let (b, _) = client.ga(prop, r, s.range, None, 2, &s.channels)?;
                    let mut t = split_summary_table(r, &all, &c, &b, p.as_ref());
                    let cm = client.metadata(r, s.range, 1);
                    let bm = client.metadata(r, s.range, 2);
                    let am = client.metadata(r, s.range, 0);
                    let pm = prev.and_then(|d| client.metadata(r, d, 1));
                    let comparable = crate::quality::comparable_periods(cm.as_ref(), pm.as_ref());
                    for (row, name) in t.rows.iter_mut().zip(r.metrics) {
                        let current_restricted = restricted(cm.as_ref(), name);
                        let previous_restricted = restricted(pm.as_ref(), name);
                        if current_restricted {
                            row[1] = Cell::Empty;
                        }
                        if restricted(bm.as_ref(), name) {
                            row[2] = Cell::Empty;
                        }
                        if restricted(am.as_ref(), name) {
                            row[3] = Cell::Empty;
                        }
                        if prev.is_some() {
                            if previous_restricted {
                                row[4] = Cell::Empty;
                            }
                            if current_restricted || previous_restricted || !comparable {
                                row[5] = Cell::Empty;
                            }
                        }
                    }
                    if prev.is_some() && !comparable {
                        t.notes.push("Dönem kapsamı veya saat dilimi karşılaştırılabilir değil; yüzde değişim gösterilmiyor.".into());
                    }
                    for (mode, label) in [(0, "GA toplam"), (1, "GA temiz"), (2, "GA dışlanan")] {
                        add_metadata(&mut t, label, client.metadata(r, s.range, mode).as_ref());
                    }
                    if let Some(d) = prev {
                        add_metadata(&mut t, "GA önceki temiz", client.metadata(r, d, 1).as_ref());
                    }
                    return Ok(t);
                }
                _ => client.ga(prop, r, s.range, prev, s.mode, &s.channels)?,
            }
        }
        Source::Search => {
            let site = s.site.as_deref().ok_or("Search Console sitesi seçilmedi")?;
            let c = client.sc(site, r, s.range)?;
            let p = prev.map(|p| client.sc(site, r, p)).transpose()?;
            (c, p)
        }
        Source::Ads => {
            let acct = s.account.as_deref().ok_or("AdSense hesabı seçilmedi")?;
            let c = if r.dims == ["DATE"] {
                get_ad_daily(client, s, cache)?;
                cached(&cache.ad_daily)?.clone()
            } else {
                client.ads(acct, s.ad_site.as_deref(), r, s.range)?
            };
            let p = prev
                .map(|p| client.ads(acct, s.ad_site.as_deref(), r, p))
                .transpose()?;
            (c, p)
        }
        Source::Combined => {
            get_split(client, s, cache)?;
            get_ad_daily(client, s, cache)?;
            let (c, b) = (cached(&cache.split_clean)?, cached(&cache.split_bot)?);
            let mut table = core::combined(c, b, cached(&cache.ad_daily)?);
            let daily = REPORTS
                .iter()
                .find(|r| r.special == Some("split_daily"))
                .ok_or("GA günlük tanımı")?;
            let ad = REPORTS
                .iter()
                .find(|r| r.source == Source::Ads && r.dims == ["DATE"])
                .ok_or("AdSense günlük tanımı")?;
            let cm = client.metadata(daily, s.range, 1);
            let bm = client.metadata(daily, s.range, 2);
            let am = client.metadata(ad, s.range, 0);
            for row in &mut table.rows {
                if restricted(cm.as_ref(), "sessions") {
                    row[1] = Cell::Empty;
                }
                if restricted(bm.as_ref(), "sessions") {
                    row[2] = Cell::Empty;
                }
            }
            let mapping = s.mapping();
            let preliminary = crate::quality::allow_rate(
                mapping,
                cm.as_ref(),
                bm.as_ref(),
                am.as_ref(),
                s.range,
                true,
            );
            let host_result = if preliminary {
                mapping
                    .map(|m| client.host_diagnostic(m, s.range))
                    .transpose()
            } else {
                Ok(None)
            };
            let hosts = matches!(&host_result, Ok(Some(())));
            let allowed = crate::quality::allow_rate(
                mapping,
                cm.as_ref(),
                bm.as_ref(),
                am.as_ref(),
                s.range,
                hosts,
            );
            if !allowed {
                for row in &mut table.rows {
                    row[5] = Cell::Empty;
                }
                table
                    .notes
                    .push("Birleşik oran hesaplanmadı; kaynak toplamları ayrı tutulur.".into());
                if s.ad_site.is_none() {
                    table
                        .notes
                        .push("AdSense tüm hesap seçili; tek site kapsamı gerekli.".into());
                } else if let (Some(site), Some(domain)) = (&s.site, &s.ad_site) {
                    if let Some(reason) = crate::quality::scope_issue(site, domain) {
                        table.notes.push(reason.into());
                    }
                } else {
                    table
                        .notes
                        .push("Search Console domain mülkü seçilmedi.".into());
                }
                for reason in crate::quality::rate_blockers(
                    mapping,
                    cm.as_ref(),
                    bm.as_ref(),
                    am.as_ref(),
                    s.range,
                    hosts,
                ) {
                    table.notes.push(reason.into());
                }
                if let Err(reason) = host_result {
                    table.notes.push(format!("GA kapsam kontrolü: {reason}"));
                }
            } else {
                table.notes.push("Birleşik oran: açık kaynak eşlemesi ve rapor döneminde tek gözlenen GA alan adı kontrol edildi. GA/AdSense kapsamı kullanıcının onayına dayanır.".into());
            }
            add_metadata(&mut table, "GA temiz", cm.as_ref());
            add_metadata(&mut table, "GA dışlanan", bm.as_ref());
            add_metadata(&mut table, "AdSense", am.as_ref());
            let currency = am
                .as_ref()
                .and_then(|m| m.currency.as_deref())
                .unwrap_or("birim bilinmiyor");
            for col in table.cols.iter_mut().filter(|c| c.kind == Kind::Money) {
                col.label.push_str(&format!(" ({currency})"));
            }
            return Ok(table);
        }
    };
    let mut table = core::compose(&labels, &specs, &c, p.as_ref(), r.order_dim);
    let mode = if r.source == Source::Ga { s.mode } else { 0 };
    let m = client.metadata(r, s.range, mode);
    let old = prev.and_then(|d| client.metadata(r, d, mode));
    decorate(
        &mut table,
        r,
        &specs,
        m.as_ref(),
        old.as_ref(),
        prev.is_some(),
    );
    Ok(table)
}
fn add_metadata(t: &mut Table, label: &str, m: Option<&crate::quality::Metadata>) {
    if let Some(m) = m {
        let range = m
            .actual
            .map(|(s, e)| format!("; gerçekleşen {s}–{e}"))
            .unwrap_or_default();
        t.notes.push(format!(
            "{label}: saat dilimi {}; para birimi {}{range}{}",
            m.zone.as_deref().unwrap_or("bilinmiyor"),
            m.currency.as_deref().unwrap_or("bilinmiyor/uygulanmaz"),
            if m.partial {
                "; kısmi/kalite uyarısı"
            } else {
                ""
            }
        ));
        for note in &m.notes {
            t.notes.push(format!("{label}: {note}"));
        }
    } else {
        t.notes
            .push(format!("{label}: kaynak metadata doğrulanamadı"));
    }
}
fn restricted(meta: Option<&crate::quality::Metadata>, name: &str) -> bool {
    meta.is_some_and(|m| m.restricted(name))
}
fn decorate(
    t: &mut Table,
    r: &Report,
    specs: &[(&str, Kind)],
    m: Option<&crate::quality::Metadata>,
    old: Option<&crate::quality::Metadata>,
    compare: bool,
) {
    add_metadata(t, "Bu dönem", m);
    if compare {
        add_metadata(t, "Önceki dönem", old);
    }
    let comparable_coverage = crate::quality::comparable_periods(m, old);
    if compare && !comparable_coverage {
        t.notes.push("Dönem kapsamı veya saat dilimi karşılaştırılabilir değil; yüzde değişim gösterilmiyor.".into());
    }
    if r.dims.is_empty() {
        for (row, name) in t.rows.iter_mut().zip(r.metrics) {
            let c = restricted(m, name);
            let p = restricted(old, name);
            if c {
                row[1] = Cell::Empty;
            }
            if compare {
                if p {
                    row[2] = Cell::Empty;
                }
                if c || p || !comparable_coverage {
                    row[3] = Cell::Empty;
                }
            }
        }
    } else {
        let offset = r.dims.len();
        let previous_col = offset + specs.len();
        for row in &mut t.rows {
            for (i, name) in r.metrics.iter().enumerate() {
                if restricted(m, name) {
                    row[offset + i] = Cell::Empty;
                }
            }
            if compare {
                let c = restricted(m, r.metrics[0]);
                let p = restricted(old, r.metrics[0]);
                if p {
                    row[previous_col] = Cell::Empty;
                }
                if c || p || !comparable_coverage {
                    row[previous_col + 1] = Cell::Empty;
                }
            }
        }
    }
    if !specs.iter().any(|(_, k)| *k == Kind::Money) {
        return;
    }
    let currency = m.and_then(|m| m.currency.as_deref());
    let prev_currency = old.and_then(|m| m.currency.as_deref());
    let comparable = currency.is_some() && currency == prev_currency;
    if r.dims.is_empty() {
        for (row, (_, kind)) in t.rows.iter_mut().zip(specs) {
            if *kind == Kind::Money {
                if let Cell::Text(label) = &mut row[0] {
                    label.push_str(&format!(
                        " (bu dönem {}; önceki {})",
                        currency.unwrap_or("birim bilinmiyor"),
                        prev_currency.unwrap_or("birim bilinmiyor")
                    ));
                }
                if compare && !comparable {
                    row[3] = Cell::Empty;
                }
            }
        }
    } else {
        let previous_col = r.dims.len() + specs.len();
        for (i, c) in t.cols.iter_mut().enumerate() {
            if c.kind == Kind::Money {
                let code = if compare && i == previous_col {
                    prev_currency
                } else {
                    currency
                };
                c.label
                    .push_str(&format!(" ({})", code.unwrap_or("birim bilinmiyor")));
            }
        }
        if compare && specs.first().is_some_and(|(_, k)| *k == Kind::Money) && !comparable {
            for row in &mut t.rows {
                if let Some(delta) = row.last_mut() {
                    *delta = Cell::Empty;
                }
            }
        }
    }
    if compare && !comparable {
        t.notes
            .push("Para birimi farklı veya bilinmiyor: parasal değişim hesaplanmadı.".into());
    }
}
pub fn fetch(
    client: &mut impl ReportApi,
    s: &Selection,
    mut should_cancel: impl FnMut() -> bool,
    mut on_result: impl FnMut(ReportResult),
) -> bool {
    client.begin_fetch();
    let mut cache = Cache::default();
    for r in REPORTS.iter().filter(|r| match r.source {
        Source::Ga => s.property.is_some(),
        Source::Search => s.site.is_some(),
        Source::Ads => s.account.is_some(),
        Source::Combined => s.property.is_some() && s.account.is_some(),
    }) {
        if should_cancel() {
            return false;
        }
        let result = execute(client, r, s, &mut cache).map(|mut table| {
            if matches!(r.source, Source::Ga | Source::Combined) {
                table.notes.push(format!(
                    "Kanal ayrımı: {}. Bot tespiti değildir.",
                    crate::settings::effective_channels(&s.channels).join(", ")
                ));
            }
            table
        });
        if should_cancel() {
            return false;
        }
        on_result(ReportResult { report: *r, result });
    }
    !should_cancel()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_complete() {
        for r in REPORTS {
            for d in r.dims {
                assert_ne!(dimension(d), *d);
            }
            for m in r.metrics {
                assert_ne!(metric(m).0, *m);
            }
        }
    }
    #[test]
    fn daily_split() {
        let k = vec!["2026-12-01".into()];
        let c = Rows::from([(k.clone(), vec![8., 3.])]);
        let b = Rows::from([(k, vec![2., 1.])]);
        assert_eq!(split_daily_table(&c, &b).rows[0][4], Cell::Number(1.));
    }
}

#[cfg(test)]
mod integration {
    use super::*;
    use chrono::NaiveDate;
    #[derive(Default)]
    struct Fake {
        calls: Vec<(Source, String, u8, bool)>,
        fail_ga: bool,
        fail_split_bot: bool,
        fail_ad_daily: bool,
    }
    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }
    fn selection() -> Selection {
        Selection {
            property: Some("properties/1".into()),
            site: Some("sc-domain:example.com".into()),
            account: Some("accounts/pub-1".into()),
            ad_site: Some("example.com".into()),
            range: (d("2026-12-01"), d("2026-12-07")),
            previous: Some((d("2026-11-24"), d("2026-11-30"))),
            mode: 1,
            channels: vec!["Direct".into()],
            confirmed_mapping: Some(crate::quality::ScopeMapping {
                property: "properties/1".into(),
                site: "sc-domain:example.com".into(),
                account: "accounts/pub-1".into(),
                ad_site: "example.com".into(),
            }),
        }
    }
    fn rows(r: &Report, range: Range, v: f64) -> Rows {
        let key = r
            .dims
            .iter()
            .map(|d| {
                if matches!(*d, "date" | "DATE") {
                    range.0.to_string()
                } else {
                    "sample".into()
                }
            })
            .collect();
        Rows::from([(key, vec![v; r.metrics.len()])])
    }
    impl ReportApi for Fake {
        fn metadata(&self, _: &Report, range: Range, _: u8) -> Option<crate::quality::Metadata> {
            Some(crate::quality::Metadata {
                currency: Some("TRY".into()),
                zone: Some("Europe/Istanbul".into()),
                actual: Some(range),
                ..Default::default()
            })
        }
        fn verify_hosts(&mut self, _: &crate::quality::ScopeMapping, _: Range) -> bool {
            true
        }
        fn ga(
            &mut self,
            _: &str,
            r: &Report,
            d: Range,
            p: Option<Range>,
            mode: u8,
            _: &[String],
        ) -> Result<(Rows, Option<Rows>), String> {
            self.calls
                .push((Source::Ga, r.name.into(), mode, p.is_some()));
            if self.fail_ga
                || (self.fail_split_bot && r.special == Some("split_daily") && mode == 2)
            {
                return Err("GA fixture failure".into());
            }
            let v = match mode {
                1 => 200.,
                2 => 50.,
                _ => 250.,
            };
            Ok((rows(r, d, v), p.map(|p| rows(r, p, 100.))))
        }
        fn sc(&mut self, _: &str, r: &Report, d: Range) -> Result<Rows, String> {
            self.calls.push((Source::Search, r.name.into(), 0, false));
            Ok(rows(r, d, 8.))
        }
        fn ads(
            &mut self,
            _: &str,
            site: Option<&str>,
            r: &Report,
            d: Range,
        ) -> Result<Rows, String> {
            assert_eq!(site, Some("example.com"));
            self.calls.push((Source::Ads, r.name.into(), 0, false));
            if self.fail_ad_daily && r.dims == ["DATE"] {
                return Err("AD fixture failure".into());
            }
            let mut out = rows(r, d, 4.);
            for v in out.values_mut() {
                if v.len() > 1 {
                    v[1] = 300.;
                }
            }
            Ok(out)
        }
    }
    #[test]
    fn all_reports_and_cache() {
        let mut api = Fake::default();
        let mut results = vec![];
        assert!(fetch(&mut api, &selection(), || false, |r| results.push(r)));
        assert_eq!(results.len(), 33);
        assert!(results.iter().all(|r| r.result.is_ok()));
        assert_eq!(
            api.calls
                .iter()
                .filter(|(s, n, _, _)| *s == Source::Ga && n == "Temiz / şüpheli günlük")
                .count(),
            2
        );
        assert_eq!(
            api.calls
                .iter()
                .filter(|(s, n, _, _)| *s == Source::Ads && n == "Günlük")
                .count(),
            1
        );
        let combo = results
            .iter()
            .find(|r| r.report.source == Source::Combined)
            .unwrap()
            .result
            .as_ref()
            .unwrap();
        assert_eq!(
            combo.rows[0],
            vec![
                Cell::Text("2026-12-01".into()),
                Cell::Number(200.),
                Cell::Number(50.),
                Cell::Number(300.),
                Cell::Number(4.),
                Cell::Number(20.)
            ]
        );
        assert_eq!(
            api.calls
                .iter()
                .filter(|(s, n, _, dual)| *s == Source::Ga && n == "Özet" && *dual)
                .count(),
            1
        );
    }
    #[test]
    fn unconfirmed_combined_rate_is_blank() {
        let mut api = Fake::default();
        let mut s = selection();
        s.confirmed_mapping = None;
        let mut results = vec![];
        assert!(fetch(&mut api, &s, || false, |r| results.push(r)));
        let t = results
            .iter()
            .find(|r| r.report.source == Source::Combined)
            .unwrap()
            .result
            .as_ref()
            .unwrap();
        assert_eq!(t.rows[0][4], Cell::Number(4.));
        assert_eq!(t.rows[0][5], Cell::Empty);
    }
    #[test]
    fn partial_failure_keeps_other_services() {
        let mut api = Fake {
            fail_ga: true,
            ..Default::default()
        };
        let mut results = vec![];
        assert!(fetch(&mut api, &selection(), || false, |r| results.push(r)));
        assert_eq!(results.iter().filter(|r| r.result.is_err()).count(), 20);
        assert_eq!(results.iter().filter(|r| r.result.is_ok()).count(), 13);
    }
    #[test]
    fn selected_sources_only() {
        let mut s = selection();
        s.property = None;
        s.account = None;
        s.ad_site = None;
        let mut api = Fake::default();
        let mut results = vec![];
        assert!(fetch(&mut api, &s, || false, |r| results.push(r)));
        assert_eq!(results.len(), 7);
        assert!(api.calls.iter().all(|c| c.0 == Source::Search));
    }
    #[test]
    fn failed_daily_dependency_not_retried_by_combined() {
        let mut api = Fake {
            fail_split_bot: true,
            fail_ad_daily: true,
            ..Default::default()
        };
        let mut results = vec![];
        assert!(fetch(&mut api, &selection(), || false, |r| results.push(r)));
        assert_eq!(
            api.calls
                .iter()
                .filter(|(s, n, _, _)| *s == Source::Ga && n == "Temiz / şüpheli günlük")
                .count(),
            2
        );
        assert_eq!(
            api.calls
                .iter()
                .filter(|(s, n, _, _)| *s == Source::Ads && n == "Günlük")
                .count(),
            1
        );
        assert!(results
            .iter()
            .find(|r| r.report.source == Source::Combined)
            .unwrap()
            .result
            .is_err());
        assert!(results
            .iter()
            .find(|r| r.report.source == Source::Search)
            .unwrap()
            .result
            .is_ok());
    }
    #[test]
    fn cancellation_on_last_report() {
        let mut api = Fake::default();
        let n = std::cell::Cell::new(0);
        assert!(!fetch(
            &mut api,
            &selection(),
            || n.get() >= 33,
            |_| n.set(n.get() + 1)
        ));
        assert_eq!(n.get(), 33);
    }
    #[test]
    fn cancellation_between_reports() {
        let mut api = Fake::default();
        let n = std::cell::Cell::new(0);
        assert!(!fetch(
            &mut api,
            &selection(),
            || n.get() >= 3,
            |_| n.set(n.get() + 1)
        ));
        assert_eq!(n.get(), 3);
    }
}

#[cfg(test)]
mod audit_regressions {
    use super::*;
    #[test]
    fn split_uses_each_distinct_metric_and_missing_side() {
        let day = vec!["2026-12-01".into()];
        let clean = Rows::from([(day.clone(), vec![111., 112.])]);
        let bot = Rows::from([(day.clone(), vec![211., 212.])]);
        assert_eq!(
            split_daily_table(&clean, &bot).rows[0],
            vec![
                Cell::Text(day[0].clone()),
                Cell::Number(111.),
                Cell::Number(112.),
                Cell::Number(211.),
                Cell::Number(212.)
            ]
        );
        assert_eq!(
            split_daily_table(&clean, &Rows::new()).rows[0][3..],
            [Cell::Empty, Cell::Empty]
        );
    }
}

#[cfg(test)]
mod second_audit_regressions {
    use super::*;
    use serde_json::json;
    fn complete() -> crate::quality::Metadata {
        crate::quality::Metadata {
            currency: Some("TRY".into()),
            zone: Some("Europe/Istanbul".into()),
            ..Default::default()
        }
    }
    #[test]
    fn restricted_revenue_is_blank_but_real_zero_and_other_metrics_survive() {
        let report = Report {
            source: Source::Ga,
            name: "fixture",
            dims: &["pagePath"],
            metrics: &["totalAdRevenue", "sessions"],
            compare: true,
            order_dim: true,
            special: None,
        };
        let cur = Rows::from([(vec!["/a".into()], vec![0., 123.])]);
        let prev = Rows::from([(vec!["/a".into()], vec![20., 99.])]);
        let specs = [("Gelir", Kind::Money), ("Oturum", Kind::Int)];
        let old = complete();
        let mut m = crate::google::ga_metadata(
            &json!({"metadata":{"currencyCode":"TRY","timeZone":"Europe/Istanbul","schemaRestrictionResponse":{"activeMetricRestrictions":[{"metricName":"totalAdRevenue","restrictedMetricTypes":["REVENUE_DATA"]}]}}}),
        );
        let mut table = core::compose(&["Sayfa"], &specs, &cur, Some(&prev), true);
        decorate(&mut table, &report, &specs, Some(&m), Some(&old), true);
        assert_eq!(
            table.rows[0],
            vec![
                Cell::Text("/a".into()),
                Cell::Empty,
                Cell::Number(123.),
                Cell::Number(20.),
                Cell::Empty
            ]
        );
        let mut csv = vec![];
        core::write_csv(&mut csv, &table).unwrap();
        assert!(String::from_utf8(csv)
            .unwrap()
            .contains("/a;;123;20,0000;;"));
        assert!(core::markdown_table(&table, 200).contains("| /a |  | 123 | 20,00 |  |"));
        m.restricted_metrics.clear();
        let mut table = core::compose(&["Sayfa"], &specs, &cur, Some(&prev), true);
        decorate(&mut table, &report, &specs, Some(&m), Some(&old), true);
        assert_eq!(table.rows[0][1], Cell::Number(0.));
        assert_eq!(table.rows[0][4], Cell::Number(-100.));
    }
    #[test]
    fn partial_and_unknown_periods_suppress_delta_not_observed_counts() {
        let report = Report {
            source: Source::Search,
            name: "fixture",
            dims: &[],
            metrics: &["clicks"],
            compare: true,
            order_dim: true,
            special: None,
        };
        let cur = Rows::from([(vec![], vec![400.])]);
        let prev = Rows::from([(vec![], vec![700.])]);
        let specs = [("Tıklama", Kind::Int)];
        let full = complete();
        let partial = crate::quality::Metadata {
            partial: true,
            ..full.clone()
        };
        for current in [Some(&partial), None, Some(&full)] {
            let mut t = core::compose(&[], &specs, &cur, Some(&prev), true);
            decorate(&mut t, &report, &specs, current, Some(&full), true);
            assert_eq!(t.rows[0][1], Cell::Text("400".into()));
            assert_eq!(t.rows[0][2], Cell::Text("700".into()));
            if current == Some(&full) {
                assert!(matches!(t.rows[0][3], Cell::Number(n) if (n + 42.857142857).abs() < 1e-6));
            } else {
                assert_eq!(t.rows[0][3], Cell::Empty);
            }
        }
    }
}

#[cfg(test)]
mod host_diagnostic_tests {
    use super::*;
    #[test]
    fn exact_www_other_and_multiple_hosts() {
        let rows = |host: &str| Rows::from([(vec![host.into()], vec![10.])]);
        assert!(diagnose_hosts(&rows("example.com"), "example.com").is_ok());
        assert!(diagnose_hosts(&rows("www.example.com"), "example.com")
            .unwrap_err()
            .contains("www"));
        assert!(diagnose_hosts(&rows("shop.example.com"), "example.com")
            .unwrap_err()
            .contains("tam eşleşmiyor"));
        let mut multi = rows("example.com");
        multi.extend(rows("shop.example.com"));
        assert!(diagnose_hosts(&multi, "example.com")
            .unwrap_err()
            .contains("birden fazla"));
    }
}
