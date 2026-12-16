//! Pure Google REST request/response transformations. Networking and OAuth are separate.
use crate::core::{Range, Rows};
use chrono::Datelike;
use serde_json::{json, Value};

pub const SCOPES: [&str; 3] = [
    "https://www.googleapis.com/auth/analytics.readonly",
    "https://www.googleapis.com/auth/webmasters.readonly",
    "https://www.googleapis.com/auth/adsense.readonly",
];
pub fn mode_filter(mode: u8, channels: &[String]) -> Option<Value> {
    let default = ["Direct".to_owned(), "Unassigned".to_owned()];
    let channels = if channels.is_empty() {
        &default[..]
    } else {
        channels
    };
    let filter = json!({"filter":{"fieldName":"sessionDefaultChannelGroup","inListFilter":{"values":channels}}});
    match mode {
        1 => Some(json!({"notExpression":filter})),
        2 => Some(filter),
        _ => None,
    }
}
pub fn ga_body(
    dims: &[&str],
    mets: &[&str],
    rng: Range,
    prev: Option<Range>,
    mode: u8,
    channels: &[String],
    order_dim: bool,
) -> Value {
    let mut ranges =
        vec![json!({"startDate":rng.0.to_string(),"endDate":rng.1.to_string(),"name":"cur"})];
    if let Some(p) = prev {
        ranges.push(json!({"startDate":p.0.to_string(),"endDate":p.1.to_string(),"name":"prev"}));
    }
    let mut v = json!({"dateRanges":ranges,"dimensions":dims.iter().map(|d|json!({"name":d})).collect::<Vec<_>>(),"metrics":mets.iter().map(|m|json!({"name":m})).collect::<Vec<_>>(),"limit":if prev.is_some(){"10000"}else{"5000"}});
    if let Some(f) = mode_filter(mode, channels) {
        v["dimensionFilter"] = f;
    }
    if !dims.is_empty() {
        let mut order = vec![];
        if !order_dim {
            if let Some(m) = mets.first() {
                order.push(json!({"metric":{"metricName":m},"desc":true}));
            }
        }
        for dim in dims {
            order.push(json!({"dimension":{"dimensionName":dim}}));
        }
        v["orderBys"] = json!(order);
    }
    v
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn response_rows(v: &Value) -> Result<&[Value], String> {
    if !v.is_object() || v.get("error").is_some() {
        return Err("Geçersiz Google rapor yanıtı".into());
    }
    match v.get("rows") {
        None => Ok(&[]),
        Some(rows) => rows
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| "Google satır dizisi geçersiz".into()),
    }
}
fn num(v: &Value) -> Result<f64, String> {
    let parsed = v
        .as_f64()
        .or_else(|| v.as_str()?.parse().ok())
        .filter(|x| x.is_finite());
    parsed.ok_or_else(|| "API sayısal değeri geçersiz".into())
}
pub fn validate_date_rows(rows: &Rows, dims: &[&str], range: Range) -> Result<(), String> {
    let Some(index) = dims.iter().position(|d| matches!(*d, "date" | "DATE")) else {
        return Ok(());
    };
    for key in rows.keys() {
        let date = key
            .get(index)
            .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            .ok_or("Google rapor satırının tarihi geçersiz")?;
        if date < range.0 || date > range.1 {
            return Err("Google rapor satırının tarihi istenen dönem dışında".into());
        }
    }
    Ok(())
}
fn fix_date(s: &str) -> String {
    if s.len() == 8 && s.bytes().all(|c| c.is_ascii_digit()) {
        format!("{}-{}-{}", &s[..4], &s[4..6], &s[6..])
    } else {
        s.into()
    }
}
pub fn parse_ga(v: &Value, dims: &[&str], dual: bool) -> Result<(Rows, Option<Rows>), String> {
    let idx = list(&v["dimensionHeaders"])
        .iter()
        .position(|h| h["name"] == "dateRange")
        .unwrap_or(dims.len());
    if let Some(headers) = v.get("dimensionHeaders") {
        let headers = headers.as_array().ok_or("GA4 boyut başlıkları geçersiz")?;
        let names = headers
            .iter()
            .map(|h| h["name"].as_str().ok_or("GA4 boyut adı eksik"))
            .collect::<Result<Vec<_>, _>>()?;
        let actual: Vec<_> = names
            .iter()
            .copied()
            .filter(|n| !dual || *n != "dateRange")
            .collect();
        if actual != dims || (dual && names.iter().filter(|n| **n == "dateRange").count() != 1) {
            return Err("GA4 boyut başlıkları uyuşmuyor".into());
        }
    }
    let mut cur = Rows::new();
    let mut prev = Rows::new();
    for row in response_rows(v)? {
        let raw: Vec<_> = list(&row["dimensionValues"])
            .iter()
            .map(|v| v["value"].as_str().ok_or("GA4 boyut değeri geçersiz"))
            .collect::<Result<Vec<_>, _>>()?;
        let range = if dual {
            raw.get(idx).copied().ok_or("GA4 dateRange eksik")?
        } else {
            "cur"
        };
        let parts: Vec<_> = raw
            .iter()
            .enumerate()
            .filter(|(i, _)| !dual || *i != idx)
            .map(|(_, x)| *x)
            .collect();
        if parts.len() != dims.len() {
            return Err("GA4 boyut sayısı uyuşmuyor".into());
        }
        let key = dims
            .iter()
            .zip(parts)
            .map(|(d, x)| {
                if *d == "date" {
                    let date = fix_date(x);
                    chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                        .map(|_| date)
                        .map_err(|_| "GA4 tarih değeri geçersiz")
                } else {
                    Ok(x.into())
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        let metrics = list(&row["metricValues"])
            .iter()
            .map(|v| num(&v["value"]))
            .collect::<Result<Vec<_>, _>>()?;
        let target = match range {
            "cur" | "date_range_0" => &mut cur,
            "prev" | "date_range_1" if dual => &mut prev,
            _ => return Err("Bilinmeyen GA4 dönem adı".into()),
        };
        if target.insert(key, metrics).is_some() {
            return Err("GA4 yinelenen boyut satırı".into());
        }
    }
    Ok((cur, dual.then_some(prev)))
}
pub fn sc_body(dims: &[&str], rng: Range) -> Value {
    let mut v = json!({"startDate":rng.0.to_string(),"endDate":rng.1.to_string(),"rowLimit":5000,"dataState":"final"});
    if !dims.is_empty() {
        v["dimensions"] = json!(dims);
    }
    v
}
pub fn parse_sc(v: &Value, dims: &[&str]) -> Result<Rows, String> {
    let mut out = Rows::new();
    for r in response_rows(v)? {
        let keys = list(&r["keys"]);
        if keys.len() != dims.len() {
            return Err("SC boyut sayısı uyuşmuyor".into());
        }
        let key = dims
            .iter()
            .zip(keys)
            .map(|(d, k)| {
                let s = k.as_str().ok_or("SC boyut değeri geçersiz")?;
                if *d == "date" {
                    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
                        .map_err(|_| "SC tarih değeri geçersiz")?;
                }
                Ok::<String, &str>(if *d == "country" {
                    s.to_uppercase()
                } else {
                    s.into()
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let metrics = ["clicks", "impressions", "ctr", "position"]
            .iter()
            .map(|m| num(&r[*m]))
            .collect::<Result<Vec<_>, _>>()?;
        if out.insert(key, metrics).is_some() {
            return Err("Search Console yinelenen boyut satırı".into());
        }
    }
    Ok(out)
}
pub fn ad_query(
    dims: &[&str],
    mets: &[&str],
    rng: Range,
    site: Option<&str>,
    order_dim: bool,
) -> Vec<(String, String)> {
    let mut out = vec![
        ("dateRange".into(), "CUSTOM".into()),
        ("reportingTimeZone".into(), "ACCOUNT_TIME_ZONE".into()),
    ];
    for (prefix, date) in [("startDate", rng.0), ("endDate", rng.1)] {
        out.extend([
            (format!("{prefix}.year"), date.year().to_string()),
            (format!("{prefix}.month"), date.month().to_string()),
            (format!("{prefix}.day"), date.day().to_string()),
        ]);
    }
    out.extend(mets.iter().map(|m| ("metrics".into(), m.to_string())));
    out.extend(dims.iter().map(|m| ("dimensions".into(), m.to_string())));
    if let Some(d) = dims.first() {
        out.push((
            "orderBy".into(),
            if order_dim {
                format!("+{d}")
            } else {
                "-ESTIMATED_EARNINGS".into()
            },
        ));
    }
    if let Some(s) = site.filter(|s| !s.is_empty() && *s != "(Tüm hesap)") {
        out.push(("filters".into(), format!("OWNED_SITE_DOMAIN_NAME=={s}")));
    }
    out
}
pub fn parse_ad(v: &Value, nd: usize, nm: usize) -> Result<Rows, String> {
    let mut out = Rows::new();
    let rows = response_rows(v)?;
    if nd == 0 {
        if rows.len() > 1 {
            return Err("AdSense özetinde birden fazla satır var".into());
        }
        let totals = match v.get("totals") {
            None => &[][..],
            Some(t) => t["cells"]
                .as_array()
                .map(Vec::as_slice)
                .ok_or("AdSense toplam hücre dizisi geçersiz")?,
        };
        let row_cells = match rows.first() {
            None => &[][..],
            Some(r) => {
                let cells = r["cells"]
                    .as_array()
                    .map(Vec::as_slice)
                    .ok_or("AdSense özet hücre dizisi geçersiz")?;
                if cells.len() != nm {
                    return Err("AdSense özet sütun sayısı uyuşmuyor".into());
                }
                cells
            }
        };
        // A report row contains all requested metrics, including ratios.
        // Totals are a fallback when no ordinary report row was returned.
        let cells = if row_cells.is_empty() {
            totals
        } else {
            row_cells
        };
        if !totals.is_empty() && totals.len() != nm {
            return Err("AdSense toplam sütun sayısı uyuşmuyor".into());
        }
        if !cells.is_empty() {
            if cells.len() != nm {
                return Err("AdSense özet sütun sayısı uyuşmuyor".into());
            }
            out.insert(
                vec![],
                cells[cells.len() - nm..]
                    .iter()
                    .map(|c| num(&c["value"]))
                    .collect::<Result<Vec<_>, _>>()?,
            );
        }
    } else {
        for r in rows {
            let cells = list(&r["cells"]);
            if cells.len() != nd + nm {
                return Err("AdSense sütun sayısı uyuşmuyor".into());
            }
            let key = cells[..nd]
                .iter()
                .map(|c| {
                    c["value"]
                        .as_str()
                        .map(str::to_owned)
                        .ok_or("AdSense boyut değeri geçersiz")
                })
                .collect::<Result<Vec<_>, _>>()?;
            if out
                .insert(
                    key,
                    cells[nd..]
                        .iter()
                        .map(|c| num(&c["value"]))
                        .collect::<Result<Vec<_>, _>>()?,
                )
                .is_some()
            {
                return Err("AdSense yinelenen boyut satırı".into());
            }
        }
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dual() {
        let v = json!({"dimensionHeaders":[{"name":"dateRange"},{"name":"date"}],"rows":[{"dimensionValues":[{"value":"prev"},{"value":"20241201"}],"metricValues":[{"value":"7"}]},{"dimensionValues":[{"value":"cur"},{"value":"20241202"}],"metricValues":[{"value":"10"}]}]});
        let (c, p) = parse_ga(&v, &["date"], true).unwrap();
        assert_eq!(c[&vec!["2024-12-02".into()]][0], 10.);
        assert_eq!(p.unwrap()[&vec!["2024-12-01".into()]][0], 7.);
    }
    #[test]
    fn sc_country() {
        let v =
            json!({"rows":[{"keys":["tur"],"clicks":2,"impressions":10,"ctr":0.2,"position":3.0}]});
        assert_eq!(
            parse_sc(&v, &["country"]).unwrap()[&vec!["TUR".into()]][0],
            2.
        );
    }
    #[test]
    fn ads_totals() {
        let v = json!({"totals":{"cells":[{"value":"4.2"},{"value":"8"}]}});
        assert_eq!(
            parse_ad(&v, 0, 2).unwrap()[&Vec::<String>::new()],
            vec![4.2, 8.]
        );
    }
    #[test]
    fn channel_modes() {
        assert!(mode_filter(0, &[]).is_none());
        assert!(mode_filter(1, &[]).unwrap().get("notExpression").is_some());
    }
}

// Production transport validates the complete service response before decoding rows.
// The lower-level decoders also accept minimal fixtures used by the existing parser tests.
fn header_names<'a>(v: &'a Value, key: &str) -> Result<Vec<&'a str>, String> {
    v.get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{key} başlığı eksik"))?
        .iter()
        .map(|h| {
            h["name"]
                .as_str()
                .ok_or_else(|| format!("{key} başlık adı eksik"))
        })
        .collect()
}
pub fn validate_ga(v: &Value, dims: &[&str], metrics: &[&str], dual: bool) -> Result<(), String> {
    response_rows(v)?;
    let names = if dims.is_empty() && !dual && v.get("dimensionHeaders").is_none() {
        vec![]
    } else {
        header_names(v, "dimensionHeaders")?
    };
    let actual: Vec<_> = names
        .iter()
        .copied()
        .filter(|n| !dual || *n != "dateRange")
        .collect();
    if actual != dims
        || (dual && names.iter().filter(|n| **n == "dateRange").count() != 1)
        || header_names(v, "metricHeaders")? != metrics
    {
        return Err("GA4 yanıt başlıkları istekle uyuşmuyor".into());
    }
    Ok(())
}
pub fn validate_ad(v: &Value, dims: &[&str], metrics: &[&str]) -> Result<(), String> {
    response_rows(v)?;
    let names = header_names(v, "headers")?;
    let expected: Vec<_> = dims.iter().chain(metrics).copied().collect();
    if names != expected {
        return Err("AdSense yanıt başlıkları istekle uyuşmuyor".into());
    }
    let headers = v["headers"]
        .as_array()
        .ok_or("AdSense başlık dizisi eksik")?;
    for (i, header) in headers.iter().enumerate() {
        let kind = header["type"].as_str().ok_or("AdSense başlık türü eksik")?;
        if i < dims.len() {
            if kind != "DIMENSION" {
                return Err("AdSense boyut başlık türü geçersiz".into());
            }
        } else {
            let metric = metrics[i - dims.len()];
            let expected_kind = match metric {
                "ESTIMATED_EARNINGS" | "PAGE_VIEWS_RPM" | "COST_PER_CLICK" => "METRIC_CURRENCY",
                "PAGE_VIEWS" | "IMPRESSIONS" | "CLICKS" => "METRIC_TALLY",
                "PAGE_VIEWS_CTR" => "METRIC_RATIO",
                _ => return Err("AdSense metrik türü doğrulanamıyor".into()),
            };
            if kind != expected_kind {
                return Err("AdSense metrik başlık türü uyuşmuyor".into());
            }
        }
    }
    // Required actual report date fields. No assumption about availability or finality.
    for name in ["startDate", "endDate"] {
        let d = &v[name];
        let y = d["year"].as_i64().and_then(|x| i32::try_from(x).ok());
        let m = d["month"].as_u64().and_then(|x| u32::try_from(x).ok());
        let day = d["day"].as_u64().and_then(|x| u32::try_from(x).ok());
        if y.zip(m)
            .zip(day)
            .and_then(|((y, m), d)| chrono::NaiveDate::from_ymd_opt(y, m, d))
            .is_none()
        {
            return Err("AdSense gerçekleşen rapor tarihi eksik/geçersiz".into());
        }
    }
    if report_date(&v["startDate"])
        .zip(report_date(&v["endDate"]))
        .is_some_and(|(start, end)| start > end)
    {
        return Err("AdSense gerçekleşen tarih aralığı ters".into());
    }
    Ok(())
}
#[cfg(test)]
mod audit_schema_tests {
    use super::*;
    #[test]
    fn reject_permuted_dimensions_and_metrics() {
        let v = json!({"dimensionHeaders":[{"name":"city"},{"name":"country"}],"metricHeaders":[{"name":"sessions"}],"rows":[]});
        assert!(parse_ga(&v, &["country", "city"], false).is_err());
        assert!(validate_ga(&v, &["country", "city"], &["sessions"], false).is_err());
        assert!(validate_ga(&v, &["city", "country"], &["activeUsers"], false).is_err());
        assert!(validate_ga(&v, &["city", "country"], &["sessions"], false).is_ok());
    }
    #[test]
    fn invalid_dimension_value_is_not_empty_string() {
        let v = json!({"rows":[{"dimensionValues":[{"value":20261201}],"metricValues":[{"value":"1"}]}]});
        assert!(parse_ga(&v, &["date"], false).is_err());
        assert!(parse_sc(
            &json!({"rows":[{"keys":[12],"clicks":1,"impressions":2,"ctr":0.5,"position":1}]}),
            &["country"]
        )
        .is_err());
    }
    #[test]
    fn production_empty_schema_vs_valid_no_rows() {
        assert!(validate_ad(&json!({}), &[], &["ESTIMATED_EARNINGS"]).is_err());
        assert!(validate_ga(&json!({}), &[], &["sessions"], false).is_err());
        let v = json!({"headers":[{"name":"ESTIMATED_EARNINGS","type":"METRIC_CURRENCY","currencyCode":"TRY"}],"startDate":{"year":2026,"month":12,"day":1},"endDate":{"year":2026,"month":12,"day":1},"totalMatchedRows":"0"});
        assert!(validate_ad(&v, &[], &["ESTIMATED_EARNINGS"]).is_ok());
        assert!(parse_ad(&v, 0, 1).unwrap().is_empty());
        assert!(validate_ad(&v, &[], &["CLICKS"]).is_err());
        // Search Console can legitimately return an empty response at the end of pagination.
        assert!(parse_sc(&json!({}), &["query"]).unwrap().is_empty());
    }
}

pub fn ga_metadata(v: &Value) -> crate::quality::Metadata {
    let m = &v["metadata"];
    let mut out = crate::quality::Metadata {
        currency: crate::quality::currency(m["currencyCode"].as_str()),
        zone: crate::quality::zone(m["timeZone"].as_str()),
        ..Default::default()
    };
    for flag in ["subjectToThresholding", "dataLossFromOtherRow"] {
        if m.get(flag).is_some_and(|v| !v.is_boolean()) {
            out.partial = true;
            out.notes.push(format!("GA4 kalite alanı geçersiz: {flag}"));
        }
    }
    if m.get("samplingMetadatas").is_some_and(|v| !v.is_array())
        || m.get("emptyReason").is_some_and(|v| !v.is_string())
    {
        out.partial = true;
        out.notes
            .push("GA4 örnekleme veya boş rapor bilgisi geçersiz".into());
    }
    if m.get("schemaRestrictionResponse")
        .is_some_and(|v| !v.is_object())
    {
        out.unknown_restriction = true;
        out.partial = true;
    }
    if m["subjectToThresholding"] == true {
        out.partial = true;
        out.notes.push("GA4 eşikleme uygulanmış".into());
    }
    if m["dataLossFromOtherRow"] == true {
        out.partial = true;
        out.notes
            .push("GA4 diğer satırda veri kaybı bildirdi".into());
    }
    if m["samplingMetadatas"]
        .as_array()
        .is_some_and(|a| !a.is_empty())
    {
        out.partial = true;
        out.notes.push("GA4 örnekleme bildirdi".into());
    }
    if let Some(restrictions) = m["schemaRestrictionResponse"].get("activeMetricRestrictions") {
        if let Some(items) = restrictions.as_array() {
            for item in items {
                if let Some(name) = item["metricName"].as_str().filter(|s| !s.is_empty()) {
                    out.restricted_metrics.insert(name.to_owned());
                    out.notes
                        .push(format!("GA4 yetki kısıtı: {name}; ölçüm gösterilmiyor"));
                } else {
                    out.unknown_restriction = true;
                }
            }
        } else {
            out.unknown_restriction = true;
        }
    }
    if out.unknown_restriction {
        out.partial = true;
        out.notes
            .push("GA4 kısıtlı metrik kimliği bilinmiyor; değerler gösterilmiyor".into());
    }
    if let Some(reasons) = m.get("dataTruncationReasons") {
        if let Some(items) = reasons.as_array() {
            for item in items {
                out.partial = true;
                out.notes.push("GA4 tarih/veri kırpılması bildirdi".into());
                if let Some(ranges) = item["dataTruncationDateRanges"].as_array() {
                    for range in ranges {
                        let parse = |name: &str| {
                            chrono::NaiveDate::parse_from_str(range[name].as_str()?, "%Y-%m-%d")
                                .ok()
                        };
                        if let Some((start, end)) = parse("startDate")
                            .zip(parse("endDate"))
                            .filter(|(s, e)| s <= e)
                        {
                            out.truncated_ranges.push((start, end));
                            out.notes
                                .push(format!("GA4 kırpılan tarih: {start} → {end}"));
                        }
                    }
                }
            }
        } else {
            out.partial = true;
            out.notes.push("GA4 kırpılma bilgisi geçersiz".into());
        }
    }
    if !m.is_object() {
        out.partial = true;
        out.notes.push("GA4 kalite metadata bilgisi eksik".into());
    }
    if m["emptyReason"].as_str().is_some_and(|s| !s.is_empty()) {
        out.partial = true;
        out.notes.push("GA4 boş rapor nedeni bildirdi".into());
    }
    out
}
fn report_date(v: &Value) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::from_ymd_opt(
        i32::try_from(v["year"].as_i64()?).ok()?,
        u32::try_from(v["month"].as_u64()?).ok()?,
        u32::try_from(v["day"].as_u64()?).ok()?,
    )
}
pub fn ad_metadata(v: &Value, zone: Option<String>, requested: Range) -> crate::quality::Metadata {
    let actual = report_date(&v["startDate"]).zip(report_date(&v["endDate"]));
    let headers = v["headers"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let money: Vec<_> = headers
        .iter()
        .filter(|h| h["type"] == "METRIC_CURRENCY" || h.get("currencyCode").is_some())
        .collect();
    let currencies: Vec<_> = money
        .iter()
        .map(|h| crate::quality::currency(h["currencyCode"].as_str()))
        .collect();
    let currency = currencies
        .first()
        .cloned()
        .flatten()
        .filter(|c| currencies.iter().all(|x| x.as_ref() == Some(c)));
    let mut m = crate::quality::Metadata {
        currency,
        zone,
        actual,
        ..Default::default()
    };
    if actual != Some(requested) {
        m.partial = true;
        m.notes
            .push("AdSense gerçekleşen tarih aralığı istenen aralıktan farklı".into());
    }
    if let Some(warnings) = v.get("warnings") {
        match warnings.as_array() {
            Some(w) if w.iter().all(Value::is_string) => {
                if !w.is_empty() {
                    m.partial = true;
                    m.notes
                        .push(format!("AdSense {} kaynak uyarısı bildirdi", w.len()));
                }
            }
            _ => {
                m.partial = true;
                m.notes
                    .push("AdSense kaynak uyarısı şeması geçersiz".into());
            }
        }
    }
    m
}
#[cfg(test)]
mod metadata_tests {
    use super::*;
    #[test]
    fn actual_currency_zone_and_quality() {
        let range = (
            chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
            chrono::NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(),
        );
        let g = ga_metadata(
            &json!({"metadata":{"currencyCode":"USD","timeZone":"Europe/Istanbul","subjectToThresholding":true}}),
        );
        assert_eq!(g.currency.as_deref(), Some("USD"));
        assert_eq!(g.zone.as_deref(), Some("Europe/Istanbul"));
        assert!(g.partial);
        let a = ad_metadata(
            &json!({"headers":[{"name":"ESTIMATED_EARNINGS","type":"METRIC_CURRENCY","currencyCode":"TRY"}],"startDate":{"year":2026,"month":12,"day":1},"endDate":{"year":2026,"month":12,"day":6}}),
            Some("America/Los_Angeles".into()),
            range,
        );
        assert_eq!(a.currency.as_deref(), Some("TRY"));
        assert!(a.partial);
        assert_ne!(a.actual, Some(range));
    }
}

pub fn sc_coverage(rows: Option<&Rows>, range: Range) -> crate::quality::Metadata {
    let mut meta = crate::quality::Metadata {
        zone: Some("America/Los_Angeles".into()),
        notes: vec!["Search Console kesinleşmiş (final) veri; gözlenen günler tam veri kapsamını garanti etmez.".into()],
        ..Default::default()
    };
    let Some(rows) = rows else {
        meta.partial = true;
        meta.notes
            .push("Kesinleşmiş gün kontrolü başarısız; veri kapsamı bilinmiyor.".into());
        return meta;
    };
    let dates: Vec<_> = rows
        .keys()
        .filter_map(|key| chrono::NaiveDate::parse_from_str(key.first()?, "%Y-%m-%d").ok())
        .collect();
    let expected = (range.1 - range.0).num_days() + 1;
    let observed = dates
        .iter()
        .filter(|d| **d >= range.0 && **d <= range.1)
        .count();
    if let (Some(first), Some(last)) = (dates.iter().min(), dates.iter().max()) {
        meta.notes.push(format!(
            "Gözlenen kesinleşmiş günler: {first} → {last}; {observed}/{expected} gün."
        ));
    } else {
        meta.notes
            .push("Kesinleşmiş günlük satır gözlenmedi.".into());
    }
    if observed as i64 != expected || observed != dates.len() || dates.len() != rows.len() {
        meta.partial = true;
        meta.notes
            .push("Gün kapsamı belirsiz: trafik olmayan günler de satır döndürmeyebilir.".into());
    }
    meta
}

#[cfg(test)]
mod sc_coverage_tests {
    use super::*;
    #[test]
    fn coverage_distinguishes_absent_days_and_zero_rows() {
        let day = |s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        let range = (day("2026-12-01"), day("2026-12-03"));
        let rows = Rows::from([
            (vec!["2026-12-01".into()], vec![0., 0., 0., 0.]),
            (vec!["2026-12-03".into()], vec![3., 30., 0.1, 2.]),
        ]);
        let partial = sc_coverage(Some(&rows), range);
        assert!(partial.partial);
        assert!(partial.notes.iter().any(|s| s.contains("2/3 gün")));
        assert!(sc_coverage(None, range).partial);
        assert!(!sc_coverage(Some(&rows), (range.0, range.0))
            .notes
            .is_empty());
        let mut full = rows;
        full.insert(vec!["2026-12-02".into()], vec![0., 0., 0., 0.]);
        assert!(!sc_coverage(Some(&full), range).partial);
    }
}

#[cfg(test)]
mod restriction_tests {
    use super::*;
    #[test]
    fn metadata_preserves_restrictions_and_truncated_dates() {
        let m = ga_metadata(&json!({"metadata":{
            "schemaRestrictionResponse":{"activeMetricRestrictions":[{"metricName":"totalAdRevenue","restrictedMetricTypes":["REVENUE_DATA"]}]},
            "dataTruncationReasons":[{"dataTruncationDateRanges":[{"startDate":"2026-12-01","endDate":"2026-12-02"}]}]
        }}));
        assert!(m.restricted("totalAdRevenue"));
        assert!(!m.restricted("sessions"));
        assert!(m.partial);
        assert_eq!(m.truncated_ranges.len(), 1);
        assert_eq!(m.truncated_ranges[0].0.to_string(), "2026-12-01");
        assert_eq!(m.truncated_ranges[0].1.to_string(), "2026-12-02");
        assert!(ga_metadata(
            &json!({"metadata":{"schemaRestrictionResponse":{"activeMetricRestrictions":[{}]}}})
        )
        .restricted("sessions"));
    }
}

pub fn validate_ad_row_count(v: &Value, summary: bool) -> Result<(), String> {
    let rows = response_rows(v)?;
    let total = match v.get("totalMatchedRows") {
        Some(n) => n
            .as_u64()
            .or_else(|| n.as_str()?.parse().ok())
            .ok_or("AdSense toplam satır sayısı geçersiz")?,
        None if rows.is_empty() && v.get("totals").is_none() => 0,
        None => return Err("AdSense toplam satır sayısı eksik".into()),
    };
    if total != rows.len() as u64 || (summary && rows.len() > 1) {
        return Err("AdSense toplam satır sayısı ile dönen satırlar uyuşmuyor".into());
    }
    Ok(())
}
#[cfg(test)]
mod report_count_tests {
    use super::*;
    #[test]
    fn ad_count_rejects_truncated_and_inconsistent_reports() {
        assert!(validate_ad_row_count(&json!({"totalMatchedRows":"0"}), false).is_ok());
        assert!(
            validate_ad_row_count(&json!({"totalMatchedRows":"2","rows":[{}]}), false).is_err()
        );
        assert!(
            validate_ad_row_count(&json!({"totalMatchedRows":"0","rows":[{}]}), false).is_err()
        );
        assert!(
            validate_ad_row_count(&json!({"totalMatchedRows":"bad","rows":[{}]}), false).is_err()
        );
        assert!(
            validate_ad_row_count(&json!({"totalMatchedRows":"2","rows":[{},{}]}), true).is_err()
        );
        assert!(validate_ad_row_count(&json!({"totalMatchedRows":"1","rows":[{}]}), true).is_ok());
    }
}

#[cfg(test)]
mod date_integrity_tests {
    use super::*;
    #[test]
    fn daily_rows_must_belong_to_requested_period() {
        let date = |s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        let range = (date("2026-12-01"), date("2026-12-07"));
        let mut rows = Rows::from([(vec!["2026-12-07".into()], vec![1.])]);
        assert!(validate_date_rows(&rows, &["date"], range).is_ok());
        assert!(validate_date_rows(&rows, &["DATE"], range).is_ok());
        rows.insert(vec!["2026-12-08".into()], vec![2.]);
        assert!(validate_date_rows(&rows, &["date"], range).is_err());
        assert!(validate_date_rows(&rows, &["DATE"], range).is_err());
        assert!(validate_date_rows(&Rows::new(), &["date"], range).is_ok());
        assert!(validate_date_rows(
            &Rows::from([(vec!["invalid".into()], vec![1.])]),
            &["DATE"],
            range
        )
        .is_err());
    }
    #[test]
    fn extra_summary_cells_are_not_silently_shifted() {
        let value = json!({"totals":{"cells":[{"value":"1"},{"value":"2"},{"value":"3"}]}});
        assert!(parse_ad(&value, 0, 2).is_err());
    }
}

#[cfg(test)]
mod metadata_schema_regressions {
    use super::*;

    #[test]
    fn malformed_quality_fields_do_not_authorize_comparison() {
        for metadata in [
            json!({"subjectToThresholding":"true"}),
            json!({"dataLossFromOtherRow":1}),
            json!({"samplingMetadatas":{}}),
            json!({"emptyReason":7}),
            json!({"schemaRestrictionResponse":"invalid"}),
            json!({"schemaRestrictionResponse":{"activeMetricRestrictions":[{}]}}),
        ] {
            let mut metadata = metadata;
            metadata["timeZone"] = json!("Europe/Istanbul");
            let result = ga_metadata(&json!({"metadata":metadata}));
            assert!(result.partial);
            assert!(!crate::quality::comparable_periods(
                Some(&result),
                Some(&result)
            ));
        }
        let m = ga_metadata(&json!({"metadata":{"schemaRestrictionResponse":42}}));
        assert!(m.restricted("sessions"));
    }

    #[test]
    fn adsense_summary_prefers_complete_row_and_rejects_malformed_cells() {
        let good = json!({"rows":[{"cells":[{"value":"4.5"},{"value":"0.2"}]}],
            "totals":{"cells":[{"value":"4.5"},{"value":""}]}});
        assert_eq!(
            parse_ad(&good, 0, 2).unwrap()[&Vec::<String>::new()],
            vec![4.5, 0.2]
        );
        assert!(parse_ad(&json!({"rows":[{"cells":{}}]}), 0, 2).is_err());
        assert!(parse_ad(&json!({"totals":{"cells":"invalid"}}), 0, 2).is_err());
        assert!(parse_ad(&json!({"rows":[{"cells":[]},{"cells":[]}]}), 0, 2).is_err());
        assert!(parse_ad(&json!({}), 0, 2).unwrap().is_empty());
    }

    #[test]
    fn adsense_header_type_is_bound_to_requested_metric() {
        let mut value = json!({
            "headers":[{"name":"DATE","type":"DIMENSION"},{"name":"PAGE_VIEWS_CTR","type":"METRIC_RATIO"}],
            "startDate":{"year":2026,"month":12,"day":1},
            "endDate":{"year":2026,"month":12,"day":1}
        });
        assert!(validate_ad(&value, &["DATE"], &["PAGE_VIEWS_CTR"]).is_ok());
        value["headers"][1]["type"] = json!("METRIC_CURRENCY");
        assert!(validate_ad(&value, &["DATE"], &["PAGE_VIEWS_CTR"]).is_err());
        value["headers"][1].as_object_mut().unwrap().remove("type");
        assert!(validate_ad(&value, &["DATE"], &["PAGE_VIEWS_CTR"]).is_err());
    }
}
