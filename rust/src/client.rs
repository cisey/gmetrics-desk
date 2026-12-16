//! Google read-only REST client. No token or response body is logged.
use crate::{
    auth::{self, Session},
    core::{Range, Rows},
    google,
    reports::Report,
    request_control::{self, Control},
};
use reqwest::blocking::{Client, RequestBuilder};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use url::Url;

const ADMIN: &str = "https://analyticsadmin.googleapis.com/v1beta";
const GA: &str = "https://analyticsdata.googleapis.com/v1beta";
const SC: &str = "https://www.googleapis.com/webmasters/v3";
const ADS: &str = "https://adsense.googleapis.com/v2";
#[derive(Default, Debug)]
pub struct Resources {
    pub properties: BTreeMap<String, String>,
    pub sites: Vec<String>,
    pub accounts: BTreeMap<String, String>,
    pub ad_sites: BTreeMap<String, Vec<String>>,
    pub warnings: Vec<String>,
    pub session_origin: String,
}
pub struct GoogleClient {
    http: Client,
    session: Session,
    ad_zones: BTreeMap<String, String>,
    metadata: BTreeMap<(String, String, Range, u8), crate::quality::Metadata>,
    control: Control,
    requests: usize,
    sc_days: BTreeMap<(String, Range), Result<ScBatch, String>>,
}
#[derive(Clone)]
struct ScBatch {
    rows: Rows,
    aggregation: Option<String>,
    unknown_aggregation: bool,
}
impl ScBatch {
    fn accept_page(
        &mut self,
        v: &Value,
        dims: &[&str],
        range: Range,
        page: usize,
    ) -> Result<(), String> {
        let rows = google::parse_sc(v, dims)?;
        google::validate_date_rows(&rows, dims, range)?;
        self.observe_aggregation(v, !rows.is_empty(), page)?;
        if dims.contains(&"page") && self.aggregation.as_deref() == Some("byProperty") {
            return Err("Search Console sayfa kırılımında mülk bazlı toplama bildirildi".into());
        }
        if rows.keys().any(|key| self.rows.contains_key(key)) {
            return Err("Search Console sayfalama sırasında yinelenen satır".into());
        }
        self.rows.extend(rows);
        Ok(())
    }
    fn observe_aggregation(
        &mut self,
        v: &Value,
        nonempty: bool,
        page: usize,
    ) -> Result<(), String> {
        match v.get("responseAggregationType") {
            Some(value) => {
                let kind = value
                    .as_str()
                    .filter(|s| matches!(*s, "byPage" | "byProperty"))
                    .ok_or("Search Console toplama türü geçersiz veya desteklenmiyor")?;
                if self.aggregation.as_deref().is_some_and(|old| old != kind) {
                    return Err("Search Console sayfaları arasında toplama türü değişti".into());
                }
                self.aggregation = Some(kind.to_owned());
            }
            None if nonempty || page == 0 => self.unknown_aggregation = true,
            None => {} // A legitimate terminal empty page need not repeat metadata.
        }
        Ok(())
    }
}
fn meta_key(r: &Report, range: Range, mode: u8) -> (String, String, Range, u8) {
    (format!("{:?}", r.source), r.name.into(), range, mode)
}
fn array<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v[k].as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn checked_list<'a>(v: &'a Value, key: &str) -> Result<&'a [Value], String> {
    if !v.is_object() || v.get("error").is_some() {
        return Err("Google kaynak listesi şeması geçersiz".into());
    }
    match v.get(key) {
        None => Ok(&[]),
        Some(items) => items
            .as_array()
            .map(Vec::as_slice)
            .filter(|items| items.iter().all(Value::is_object))
            .ok_or_else(|| "Google kaynak listesi öğeleri geçersiz".into()),
    }
}
fn sc_sites(v: &Value) -> Result<Vec<String>, String> {
    let mut sites = Vec::new();
    for entry in checked_list(v, "siteEntry")? {
        let site = entry["siteUrl"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or("Search Console site kimliği eksik")?;
        match entry["permissionLevel"].as_str() {
            Some("siteOwner" | "siteFullUser" | "siteRestrictedUser") => {
                sites.push(site.to_owned())
            }
            Some("siteUnverifiedUser") => {}
            _ => return Err("Search Console izin düzeyi geçersiz".into()),
        }
    }
    sites.sort();
    sites.dedup();
    Ok(sites)
}
fn resource(value: &str, prefix: &str) -> Result<(), String> {
    if value.strip_prefix(prefix).is_some_and(|v| {
        !v.is_empty()
            && v.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    }) {
        Ok(())
    } else {
        Err("Geçersiz Google kaynak kimliği".into())
    }
}
fn sc_url(site: &str) -> Result<Url, String> {
    let mut url = Url::parse(&format!("{SC}/sites/")).map_err(|_| "Search Console URL hatası")?;
    url.path_segments_mut()
        .map_err(|_| "Search Console URL hatası")?
        .pop_if_empty()
        .push(site)
        .push("searchAnalytics")
        .push("query");
    Ok(url)
}
fn send_controlled(
    request: RequestBuilder,
    control: &Control,
    requests: &mut usize,
    mut token_provider: impl FnMut(bool) -> Result<String, String>,
) -> Result<Value, String> {
    let mut retries = 0;
    let mut refreshed = false;
    let mut refresh_next = false;
    loop {
        control.check()?;
        if *requests >= 250 {
            return Err("Bu işlem için 250 API istek güvenlik sınırı aşıldı".into());
        }
        let token = token_provider(refresh_next)?;
        refresh_next = false;
        control.check()?;
        *requests += 1;
        let req = request
            .try_clone()
            .ok_or("Google isteği yeniden oluşturulamadı")?;
        let result = req.bearer_auth(token).send();
        control.check()?;
        let response = match result {
            Ok(r) => r,
            Err(e)
                if (e.is_timeout() || e.is_connect()) && retries < request_control::MAX_RETRIES =>
            {
                let delay = std::time::Duration::from_secs(1 << retries);
                retries += 1;
                control.wait(delay)?;
                continue;
            }
            Err(_) => return Err("Google API ağ isteği başarısız".into()),
        };
        let status = response.status();
        if status.as_u16() == 401 && !refreshed {
            refreshed = true;
            refresh_next = true;
            continue;
        }
        if !status.is_success() {
            let header = response.headers().get(reqwest::header::RETRY_AFTER);
            let retry_after = header.and_then(|h| h.to_str().ok());
            if header.is_none() || retry_after.is_some() {
                if let Some(delay) = request_control::retry_delay(
                    status.as_u16(),
                    retries,
                    retry_after,
                    chrono::Utc::now(),
                ) {
                    drop(response);
                    retries += 1;
                    control.wait(delay)?;
                    continue;
                }
            }
            return Err(format!(
                "Google API HTTP {}{}",
                status.as_u16(),
                match status.as_u16() {
                    401 => " — yeniden bağlanın",
                    403 => " — API erişimi veya izinleri kontrol edin",
                    429 => " — kota sınırı; daha sonra yeniden deneyin",
                    _ => "",
                }
            ));
        }
        let parsed = response
            .json()
            .map_err(|_| "Google API JSON yanıtı okunamadı".to_owned());
        control.check()?;
        return parsed;
    }
}
impl GoogleClient {
    pub fn connect(
        secret: &Path,
        old_token: Option<&Path>,
        remember: bool,
        fresh: bool,
        control: Control,
    ) -> Result<(Self, Vec<String>), String> {
        let http = auth::http_client()?;
        let (session, warnings) =
            auth::connect(&http, secret, old_token, remember, fresh, &control)?;
        Ok((
            Self {
                http,
                session,
                ad_zones: BTreeMap::new(),
                metadata: BTreeMap::new(),
                control,
                requests: 0,
                sc_days: BTreeMap::new(),
            },
            warnings,
        ))
    }
    pub fn take_session_warnings(&mut self) -> Vec<String> {
        self.session.take_warnings()
    }
    pub fn clear_metadata(&mut self) {
        self.metadata.clear();
        self.sc_days.clear();
        self.requests = 0;
    }
    pub fn report_metadata(
        &self,
        r: &Report,
        range: Range,
        mode: u8,
    ) -> Option<crate::quality::Metadata> {
        self.metadata.get(&meta_key(r, range, mode)).cloned()
    }
    fn send(&mut self, request: RequestBuilder, scope: &str) -> Result<Value, String> {
        send_controlled(request, &self.control, &mut self.requests, |refresh| {
            if refresh {
                self.session.invalidate();
            }
            let token = self.session.token(&self.http)?.to_owned();
            self.session.require_scope(scope)?;
            Ok(token)
        })
    }
    fn get(&mut self, url: &str, q: &[(String, String)]) -> Result<Value, String> {
        let req = self.http.get(url).query(q);
        let scope = if url.starts_with(ADMIN) {
            google::SCOPES[0]
        } else if url.starts_with(SC) {
            google::SCOPES[1]
        } else if url.starts_with(ADS) {
            google::SCOPES[2]
        } else {
            return Err("Bilinmeyen Google hizmeti".into());
        };
        self.send(req, scope)
    }
    fn pages(&mut self, url: &str, key: &str, size: u32) -> Result<Vec<Value>, String> {
        let mut out = vec![];
        let mut seen = BTreeSet::new();
        let mut next = String::new();
        for _ in 0..1000 {
            let mut q = vec![("pageSize".into(), size.to_string())];
            if !next.is_empty() {
                q.push(("pageToken".into(), next.clone()));
            }
            let v = self.get(url, &q)?;
            out.extend(checked_list(&v, key)?.iter().cloned());
            if v.get("nextPageToken").is_some_and(|x| !x.is_string()) {
                return Err("Google sayfa belirteci geçersiz".into());
            }
            next = v["nextPageToken"].as_str().unwrap_or("").into();
            if next.is_empty() {
                return Ok(out);
            }
            if !seen.insert(next.clone()) {
                return Err("Google sayfalama döngüsü".into());
            }
        }
        Err("Google kaynak sayfalama sınırı".into())
    }
    pub fn resources(&mut self) -> Result<Resources, String> {
        let mut out = Resources {
            session_origin: self.session.origin().label().into(),
            ..Default::default()
        };
        let mut failed = 0;
        let ga = if self.session.scope_allowed(google::SCOPES[0]) {
            self.pages(
                &format!("{ADMIN}/accountSummaries"),
                "accountSummaries",
                200,
            )
        } else {
            Err("GA4 salt okunur izni verilmedi".into())
        };
        match ga {
            Ok(items) => {
                for a in items {
                    for p in array(&a, "propertySummaries") {
                        if let Some(id) = p["property"].as_str() {
                            if resource(id, "properties/").is_ok() {
                                let label = format!(
                                    "{} ({})",
                                    p["displayName"].as_str().unwrap_or("GA4"),
                                    id.rsplit('/').next().unwrap_or(id)
                                );
                                out.properties.insert(label, id.into());
                            }
                        }
                    }
                }
            }
            Err(e) => {
                failed += 1;
                out.warnings.push(format!("GA4: {e}"));
            }
        }
        let sc = if self.session.scope_allowed(google::SCOPES[1]) {
            self.get(&format!("{SC}/sites"), &[])
        } else {
            Err("Search Console salt okunur izni verilmedi".into())
        };
        match sc.and_then(|v| sc_sites(&v)) {
            Ok(sites) => {
                out.sites = sites;
            }
            Err(e) => {
                failed += 1;
                out.warnings.push(format!("Search Console: {e}"));
            }
        }
        let ad = if self.session.scope_allowed(google::SCOPES[2]) {
            self.pages(&format!("{ADS}/accounts"), "accounts", 100)
        } else {
            Err("AdSense salt okunur izni verilmedi".into())
        };
        match ad {
            Ok(items) => {
                for a in items {
                    if let Some(id) = a["name"].as_str() {
                        if resource(id, "accounts/").is_err() {
                            continue;
                        }
                        let label = format!(
                            "{} ({})",
                            a["displayName"].as_str().unwrap_or("AdSense"),
                            id.rsplit('/').next().unwrap_or(id)
                        );
                        out.accounts.insert(label, id.into());
                        if let Some(zone) = crate::quality::zone(a["timeZone"]["id"].as_str()) {
                            self.ad_zones.insert(id.into(), zone);
                        }
                        match self.pages(&format!("{ADS}/{id}/sites"), "sites", 100) {
                            Ok(s) => {
                                let domains: BTreeSet<_> = s
                                    .iter()
                                    .filter_map(|x| x["domain"].as_str().map(str::to_owned))
                                    .collect();
                                out.ad_sites
                                    .insert(id.into(), domains.into_iter().collect());
                            }
                            Err(e) => out.warnings.push(format!("AdSense site listesi: {e}")),
                        }
                    }
                }
            }
            Err(e) => {
                failed += 1;
                out.warnings.push(format!("AdSense: {e}"));
            }
        }
        self.control.check()?;
        out.warnings.extend(self.take_session_warnings());
        if failed == 3 {
            return Err(out.warnings.join(" · "));
        }
        Ok(out)
    }
    pub fn ga(
        &mut self,
        prop: &str,
        r: &Report,
        range: Range,
        prev: Option<Range>,
        mode: u8,
        channels: &[String],
    ) -> Result<(Rows, Option<Rows>), String> {
        resource(prop, "properties/")?;
        let mut body = google::ga_body(r.dims, r.metrics, range, prev, mode, channels, r.order_dim);
        let mut current = Rows::new();
        let mut previous = prev.map(|_| Rows::new());
        let mut offset = 0usize;
        let mut expected_total = None;
        let mut report_meta: Option<crate::quality::Metadata> = None;
        for _ in 0..20 {
            body["offset"] = serde_json::json!(offset.to_string());
            let req = self.http.post(format!("{GA}/{prop}:runReport")).json(&body);
            let v = self.send(req, google::SCOPES[0])?;
            google::validate_ga(&v, r.dims, r.metrics, prev.is_some())?;
            let page_meta = google::ga_metadata(&v);
            if let Some(m) = report_meta.as_mut() {
                if m.currency != page_meta.currency || m.zone != page_meta.zone {
                    return Err("GA4 sayfalar arası birim veya saat dilimi değişti".into());
                }
                m.partial |= page_meta.partial;
                m.unknown_restriction |= page_meta.unknown_restriction;
                m.restricted_metrics.extend(page_meta.restricted_metrics);
                for range in page_meta.truncated_ranges {
                    if !m.truncated_ranges.contains(&range) {
                        m.truncated_ranges.push(range);
                    }
                }
                for note in page_meta.notes {
                    if !m.notes.contains(&note) {
                        m.notes.push(note);
                    }
                }
            } else {
                report_meta = Some(page_meta);
            }
            let parsed = google::parse_ga(&v, r.dims, prev.is_some())?;
            google::validate_date_rows(&parsed.0, r.dims, range)?;
            if let (Some(rows), Some(period)) = (&parsed.1, prev) {
                google::validate_date_rows(rows, r.dims, period)?;
            }
            if parsed
                .0
                .values()
                .chain(parsed.1.iter().flat_map(|p| p.values()))
                .any(|v| v.len() != r.metrics.len())
            {
                return Err("GA4 metrik sayısı uyuşmuyor".into());
            }
            let count = array(&v, "rows").len();
            let total = match v.get("rowCount") {
                Some(n) => n
                    .as_u64()
                    .or_else(|| n.as_str()?.parse().ok())
                    .ok_or("GA4 rowCount geçersiz")?,
                None if offset == 0 && count == 0 => 0,
                None => return Err("GA4 rowCount eksik; sayfalama bütünlüğü doğrulanamadı".into()),
            };
            if expected_total.is_some_and(|old| old != total) {
                return Err("GA4 sayfalama toplamı değişti".into());
            }
            expected_total = Some(total);
            if total < (offset + count) as u64 {
                return Err("GA4 satır sayısı değişti; raporu tekrar getirin".into());
            }
            if parsed.0.len() + parsed.1.as_ref().map_or(0, Rows::len) != count {
                return Err("GA4 yanıtında yinelenen satırlar var".into());
            }
            for (k, values) in parsed.0 {
                if current.insert(k, values).is_some() {
                    return Err("GA4 sayfalama sırasında yinelenen satır".into());
                }
            }
            if let (Some(target), Some(page)) = (previous.as_mut(), parsed.1) {
                for (k, values) in page {
                    if target.insert(k, values).is_some() {
                        return Err("GA4 karşılaştırma sayfasında yinelenen satır".into());
                    }
                }
            }
            offset += count;
            if offset as u64 >= total {
                if let Some(m) = report_meta {
                    self.metadata.insert(meta_key(r, range, mode), m.clone());
                    if let Some(p) = prev {
                        self.metadata.insert(meta_key(r, p, mode), m);
                    }
                }
                return Ok((current, previous));
            }
            if count == 0 {
                return Err("GA4 eksik sayfa döndürdü".into());
            }
        }
        Err("GA4 raporu sayfalama sınırını aştı; daha kısa dönem seçin".into())
    }
    fn sc_rows(&mut self, site: &str, dims: &[&str], range: Range) -> Result<ScBatch, String> {
        let mut body = google::sc_body(dims, range);
        let url = sc_url(site)?;
        let mut out = ScBatch {
            rows: Rows::new(),
            aggregation: None,
            unknown_aggregation: false,
        };
        for page in 0..20 {
            body["startRow"] = serde_json::json!(page * 5000);
            let req = self.http.post(url.clone()).json(&body);
            let v = self.send(req, google::SCOPES[1])?;
            out.accept_page(&v, dims, range, page)?;
            if array(&v, "rows").len() < 5000 {
                return Ok(out);
            }
        }
        Err("Search Console satır sınırı; daha kısa dönem seçin".into())
    }
    pub fn sc(&mut self, site: &str, r: &Report, range: Range) -> Result<Rows, String> {
        let key = (site.to_owned(), range);
        if !self.sc_days.contains_key(&key) {
            let days = self.sc_rows(site, &["date"], range);
            self.sc_days.insert(key.clone(), days);
        }
        let days = self.sc_days.get(&key).expect("cached date probe");
        let mut meta = google::sc_coverage(days.as_ref().ok().map(|b| &b.rows), range);
        let day_scope = days
            .as_ref()
            .ok()
            .map(|b| (b.aggregation.clone(), b.unknown_aggregation));
        let batch = if r.dims == ["date"] {
            days.clone()?
        } else {
            self.sc_rows(site, r.dims, range)?
        };
        let grouping = batch.aggregation.as_deref().unwrap_or("bilinmiyor");
        meta.notes.push(format!("Search Console rapor toplama türü: {grouping}; ayrıntı satırları tüm sorgu toplamı değildir."));
        if batch.unknown_aggregation || batch.aggregation.is_none() {
            meta.partial = true;
            meta.notes
                .push("Search Console toplama türü eksik; dönem karşılaştırması yapılmaz.".into());
        }
        if let Some((scope, unknown)) = day_scope {
            meta.notes.push(format!(
                "Gün kapsamı kontrolünün toplama türü: {}.",
                scope.as_deref().unwrap_or("bilinmiyor")
            ));
            if unknown || scope.is_none() {
                meta.partial = true;
            }
        }
        meta.sc_aggregation = batch.aggregation.clone();
        let rows = batch.rows;
        if rows.is_empty() {
            meta.partial = true;
            meta.notes
                .push("Search Console ölçülmüş satır döndürmedi".into());
        }
        self.metadata.insert(meta_key(r, range, 0), meta);
        Ok(rows)
    }
    pub fn ads(
        &mut self,
        account: &str,
        site: Option<&str>,
        r: &Report,
        range: Range,
    ) -> Result<Rows, String> {
        resource(account, "accounts/")?;
        let query = google::ad_query(r.dims, r.metrics, range, site, r.order_dim);
        let v = self.get(&format!("{ADS}/{account}/reports:generate"), &query)?;
        google::validate_ad(&v, r.dims, r.metrics)?;
        google::validate_ad_row_count(&v, r.dims.is_empty())?;
        let rows = google::parse_ad(&v, r.dims.len(), r.metrics.len())?;
        let meta = google::ad_metadata(&v, self.ad_zones.get(account).cloned(), range);
        google::validate_date_rows(&rows, r.dims, range)?;
        if let Some(actual) = meta.actual {
            google::validate_date_rows(&rows, r.dims, actual)?;
        }
        self.metadata.insert(meta_key(r, range, 0), meta);
        Ok(rows)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resource_ids() {
        assert!(resource("properties/123", "properties/").is_ok());
        assert!(resource("accounts/pub-1", "accounts/").is_ok());
        assert!(resource("properties/../x", "properties/").is_err());
    }
    #[test]
    fn site_path() {
        let u = sc_url("https://example.com/a/").unwrap();
        assert!(u.as_str().contains("https:%2F%2Fexample.com%2Fa%2F"));
        assert!(u.as_str().ends_with("/searchAnalytics/query"));
    }
}

#[cfg(test)]
mod transport_regressions {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        sync::{
            atomic::{AtomicBool, Ordering},
            Arc,
        },
        thread,
        time::{Duration, Instant},
    };
    // A finite loopback script. No real credentials, DNS or Google endpoint.
    fn server(
        replies: Vec<(u16, &'static str, &'static str)>,
    ) -> (String, thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}/fixture", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let mut received = Vec::new();
            let deadline = Instant::now() + Duration::from_secs(5);
            for (status, headers, body) in replies {
                let mut stream = loop {
                    match listener.accept() {
                        Ok((s, _)) => break s,
                        Err(e)
                            if e.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            thread::sleep(Duration::from_millis(5))
                        }
                        Err(e) => panic!("fixture did not receive request: {e}"),
                    }
                };
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut reader = BufReader::new(&mut stream);
                let mut request = String::new();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                    request.push_str(&line);
                }
                received.push(request);
                write!(stream, "HTTP/1.1 {status} Fixture\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{headers}\r\n{body}", body.len()).unwrap();
            }
            received
        });
        (url, handle)
    }
    fn run(
        url: &str,
        control: &Control,
        count: &mut usize,
        token: impl FnMut(bool) -> Result<String, String>,
    ) -> Result<Value, String> {
        let http = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap();
        send_controlled(http.get(url), control, count, token)
    }
    #[test]
    fn http_retry_then_refresh_then_success() {
        let (url, handle) = server(vec![
            (429, "Retry-After: 0\r\n", "{}"),
            (401, "", "{}"),
            (503, "Retry-After: 0\r\n", "{}"),
            (200, "", r#"{"ok":true}"#),
        ]);
        let mut count = 0;
        let mut refreshed = false;
        let mut refreshes = 0;
        let value = run(&url, &Control::default(), &mut count, |refresh| {
            if refresh {
                refreshed = true;
                refreshes += 1;
            }
            Ok(if refreshed {
                "fixture-new"
            } else {
                "fixture-old"
            }
            .into())
        })
        .unwrap();
        assert_eq!(value["ok"], true);
        assert_eq!(count, 4);
        assert_eq!(refreshes, 1);
        let requests = handle.join().unwrap();
        assert!(requests[..2].iter().all(|s| s
            .to_ascii_lowercase()
            .contains("authorization: bearer fixture-old")));
        assert!(requests[2..].iter().all(|s| s
            .to_ascii_lowercase()
            .contains("authorization: bearer fixture-new")));
    }
    #[test]
    fn http_retry_exhaustion_and_long_retry_after() {
        let (url, handle) = server(vec![(429, "Retry-After: 0\r\n", "{}"); 3]);
        let mut count = 0;
        assert!(run(&url, &Control::default(), &mut count, |_| Ok(
            "fixture".into()
        ))
        .unwrap_err()
        .contains("429"));
        assert_eq!(count, 3);
        assert_eq!(handle.join().unwrap().len(), 3);
        let (url, handle) = server(vec![(429, "Retry-After: 120\r\n", "{}")]);
        let mut count = 0;
        assert!(run(&url, &Control::default(), &mut count, |_| Ok(
            "fixture".into()
        ))
        .unwrap_err()
        .contains("429"));
        assert_eq!(count, 1);
        assert_eq!(handle.join().unwrap().len(), 1);
    }
    #[test]
    fn http_cancel_during_retry_wait() {
        let (url, handle) = server(vec![(503, "Retry-After: 5\r\n", "{}")]);
        let flag = Arc::new(AtomicBool::new(false));
        let control = Control::new(flag.clone());
        let canceller = thread::spawn(move || {
            handle.join().unwrap();
            thread::sleep(Duration::from_millis(60));
            flag.store(true, Ordering::Release);
        });
        let start = Instant::now();
        let mut count = 0;
        assert_eq!(
            run(&url, &control, &mut count, |_| Ok("fixture".into())),
            Err(request_control::CANCELLED.into())
        );
        canceller.join().unwrap();
        assert_eq!(count, 1);
        assert!(start.elapsed() < Duration::from_secs(4));
    }
    #[test]
    fn second_unauthorized_and_invalid_json_are_terminal() {
        let (url, handle) = server(vec![(401, "", "{}"), (401, "", "{}")]);
        let mut count = 0;
        let mut refreshes = 0;
        let result = run(&url, &Control::default(), &mut count, |refresh| {
            if refresh {
                refreshes += 1;
            }
            Ok("fixture".into())
        });
        assert!(result.unwrap_err().contains("401"));
        assert_eq!(count, 2);
        assert_eq!(refreshes, 1);
        assert_eq!(handle.join().unwrap().len(), 2);

        let (url, handle) = server(vec![(200, "", "{invalid json")]);
        let mut count = 0;
        assert!(run(&url, &Control::default(), &mut count, |_| Ok(
            "fixture".into()
        ))
        .unwrap_err()
        .contains("JSON"));
        assert_eq!(count, 1);
        assert_eq!(handle.join().unwrap().len(), 1);
    }

    #[test]
    fn cancellation_while_http_request_is_in_flight_discards_response() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}/fixture", listener.local_addr().unwrap());
        let flag = Arc::new(AtomicBool::new(false));
        let control = Control::new(flag.clone());
        let handle = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut stream = loop {
                match listener.accept() {
                    Ok((s, _)) => break s,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(e) => panic!("fixture did not receive request: {e}"),
                }
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut reader = BufReader::new(&mut stream);
            let mut first = String::new();
            assert!(reader.read_line(&mut first).unwrap() > 0);
            assert!(first.starts_with("GET /fixture "));
            loop {
                let mut line = String::new();
                assert!(reader.read_line(&mut line).unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
            }
            flag.store(true, Ordering::Release);
            thread::sleep(Duration::from_millis(150));
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}"
            )
            .unwrap();
        });
        let start = Instant::now();
        let mut count = 0;
        let result = run(&url, &control, &mut count, |_| Ok("fixture".into()));
        handle.join().unwrap();
        assert_eq!(result, Err(request_control::CANCELLED.into()));
        assert_eq!(count, 1);
        assert!(start.elapsed() < Duration::from_secs(4));
    }

    #[test]
    fn http_forbidden_and_budget_are_not_retried() {
        let (url, handle) = server(vec![(403, "", "{}")]);
        let mut count = 249;
        assert!(run(&url, &Control::default(), &mut count, |_| Ok(
            "fixture".into()
        ))
        .unwrap_err()
        .contains("403"));
        assert_eq!(count, 250);
        assert_eq!(handle.join().unwrap().len(), 1);
        assert!(run(&url, &Control::default(), &mut count, |_| panic!(
            "budget must prevent token call"
        ))
        .unwrap_err()
        .contains("250"));
    }
}

#[cfg(test)]
mod resource_schema_tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn sc_list_distinguishes_empty_verified_and_invalid() {
        assert!(sc_sites(&json!({})).unwrap().is_empty());
        assert!(sc_sites(&json!({"siteEntry":{}})).is_err());
        assert!(sc_sites(&json!({"siteEntry":[{"siteUrl":"sc-domain:example.com"}]})).is_err());
        assert!(sc_sites(&json!({"siteEntry":[{"permissionLevel":"siteOwner"}]})).is_err());
        assert_eq!(sc_sites(&json!({"siteEntry":[{"siteUrl":"sc-domain:example.com","permissionLevel":"siteOwner"},{"siteUrl":"sc-domain:other.com","permissionLevel":"siteUnverifiedUser"}]})).unwrap(), vec!["sc-domain:example.com"]);
        assert!(checked_list(&json!({"accounts":[null]}), "accounts").is_err());
    }
}

#[cfg(test)]
mod sc_aggregation_regressions {
    use super::*;
    use serde_json::json;
    #[test]
    fn stable_empty_unknown_and_changed_aggregation() {
        let mut batch = ScBatch {
            rows: Rows::new(),
            aggregation: None,
            unknown_aggregation: false,
        };
        batch
            .observe_aggregation(&json!({"responseAggregationType":"byProperty"}), true, 0)
            .unwrap();
        batch
            .observe_aggregation(&json!({"responseAggregationType":"byProperty"}), true, 1)
            .unwrap();
        batch.observe_aggregation(&json!({}), false, 2).unwrap();
        assert_eq!(batch.aggregation.as_deref(), Some("byProperty"));
        assert!(!batch.unknown_aggregation);
        assert!(batch
            .observe_aggregation(&json!({"responseAggregationType":"byPage"}), true, 3)
            .is_err());
        assert!(batch
            .observe_aggregation(&json!({"responseAggregationType":12}), true, 3)
            .is_err());
        batch.observe_aggregation(&json!({}), true, 3).unwrap();
        assert!(batch.unknown_aggregation);
    }
}

#[cfg(test)]
mod sc_page_ingestion_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn production_page_ingestion_rejects_changed_scope_and_duplicates() {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let range = (date, date);
        let mut batch = ScBatch {
            rows: Rows::new(),
            aggregation: None,
            unknown_aggregation: false,
        };
        let page = |key: &str, aggregation: &str| {
            json!({
                "responseAggregationType": aggregation,
                "rows": [{"keys":[key],"clicks":2,"impressions":10,"ctr":0.2,"position":3}]
            })
        };
        batch
            .accept_page(&page("/first", "byPage"), &["page"], range, 0)
            .unwrap();
        assert!(batch
            .accept_page(&page("/second", "byProperty"), &["page"], range, 1)
            .is_err());
        assert!(batch
            .accept_page(&page("/first", "byPage"), &["page"], range, 1)
            .is_err());
        assert_eq!(batch.rows.len(), 1);
        batch
            .accept_page(&page("/second", "byPage"), &["page"], range, 1)
            .unwrap();
        batch.accept_page(&json!({}), &["page"], range, 2).unwrap();
        assert_eq!(batch.rows.len(), 2);
        assert!(!batch.unknown_aggregation);
    }
}
