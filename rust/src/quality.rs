//! Source scope and metadata. Unknown evidence never authorizes a combined rate.
use crate::core::Range;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Metadata {
    pub currency: Option<String>,
    pub zone: Option<String>,
    pub actual: Option<Range>,
    pub partial: bool,
    pub notes: Vec<String>,
    pub restricted_metrics: std::collections::BTreeSet<String>,
    pub unknown_restriction: bool,
    pub truncated_ranges: Vec<Range>,
    pub sc_aggregation: Option<String>,
}
impl Metadata {
    pub fn restricted(&self, name: &str) -> bool {
        self.unknown_restriction || self.restricted_metrics.contains(name)
    }
}
pub fn comparable_periods(current: Option<&Metadata>, previous: Option<&Metadata>) -> bool {
    matches!((current, previous), (Some(c), Some(p)) if !c.partial && !p.partial && c.zone.is_some() && c.zone == p.zone && c.sc_aggregation == p.sc_aggregation)
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScopeMapping {
    pub property: String,
    pub site: String,
    pub account: String,
    pub ad_site: String,
}
pub fn scope_issue(site: &str, domain: &str) -> Option<&'static str> {
    if domain.is_empty()
        || !domain.contains('.')
        || !domain
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return Some(
            "AdSense tek site alan adı seçilmeli; tüm hesap veya geçersiz alan kabul edilmez.",
        );
    }
    match site.strip_prefix("sc-domain:") {
        None => Some("Search Console URL-prefix kapsamı domain kapsamı olarak kabul edilmez."),
        Some(s) if !s.eq_ignore_ascii_case(domain) => {
            Some("Search Console domain ve AdSense site alan adı farklı.")
        }
        _ => None,
    }
}
impl ScopeMapping {
    pub fn valid(&self) -> bool {
        self.property.starts_with("properties/")
            && self.account.starts_with("accounts/")
            && scope_issue(&self.site, &self.ad_site).is_none()
    }
}
pub fn currency(s: Option<&str>) -> Option<String> {
    s.filter(|s| s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase()))
        .map(str::to_owned)
}
pub fn zone(s: Option<&str>) -> Option<String> {
    s.filter(|s| {
        !s.is_empty()
            && s.len() < 128
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/_+-".contains(&b))
    })
    .map(str::to_owned)
}
pub fn allow_rate(
    mapping: Option<&ScopeMapping>,
    clean: Option<&Metadata>,
    bot: Option<&Metadata>,
    ad: Option<&Metadata>,
    range: Range,
    hosts_verified: bool,
) -> bool {
    rate_blockers(mapping, clean, bot, ad, range, hosts_verified).is_empty()
}
pub fn rate_blockers(
    mapping: Option<&ScopeMapping>,
    clean: Option<&Metadata>,
    bot: Option<&Metadata>,
    ad: Option<&Metadata>,
    range: Range,
    hosts_verified: bool,
) -> Vec<&'static str> {
    let mut reasons = Vec::new();
    match mapping {
        None => reasons.push("Seçili kaynak kimliklerine ait açık eşleme onayı yok."),
        Some(m) if !m.valid() => {
            reasons.push(scope_issue(&m.site, &m.ad_site).unwrap_or("Kaynak kimlikleri geçersiz."))
        }
        _ => {}
    }
    if !hosts_verified {
        reasons.push("GA alan adı doğrulaması başarısız veya yapılmadı.");
    }
    let (Some(c), Some(b), Some(a)) = (clean, bot, ad) else {
        reasons.push("GA/AdSense kaynak metadata bilgisi eksik.");
        return reasons;
    };
    if c.partial || b.partial || a.partial {
        reasons.push("En az bir kaynak kısmi veya kalite uyarılı.");
    }
    if c.restricted("sessions") || b.restricted("sessions") {
        reasons.push("GA oturum metriği erişim kısıtlı.");
    }
    if c.zone.is_none() || c.zone != b.zone || c.zone != a.zone {
        reasons.push("Kaynak saat dilimleri farklı veya bilinmiyor.");
    }
    if a.currency.is_none() {
        reasons.push("AdSense para birimi bilinmiyor.");
    }
    let matching_dates = a.actual == Some(range);
    if !matching_dates {
        reasons.push("AdSense gerçekleşen tarih aralığı istekle aynı değil.");
    }
    reasons
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_shifted_ads_range() {
        let day = |s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        let requested = (day("2026-12-01"), day("2026-12-07"));
        let mapping = ScopeMapping {
            property: "properties/1".into(),
            site: "sc-domain:example.com".into(),
            account: "accounts/pub-1".into(),
            ad_site: "example.com".into(),
        };
        let ga = Metadata {
            zone: Some("Europe/Istanbul".into()),
            ..Default::default()
        };
        let mut ad = Metadata {
            zone: ga.zone.clone(),
            currency: Some("TRY".into()),
            actual: Some(requested),
            ..Default::default()
        };
        assert!(allow_rate(
            Some(&mapping),
            Some(&ga),
            Some(&ga),
            Some(&ad),
            requested,
            true
        ));
        ad.actual = Some((day("2026-12-02"), day("2026-12-08")));
        assert!(
            !allow_rate(
                Some(&mapping),
                Some(&ga),
                Some(&ga),
                Some(&ad),
                requested,
                true
            ),
            "shifted range must reject RPM"
        );
    }
    #[test]
    fn reject_wrong_scope_and_time_zone() {
        let range = (
            chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
            chrono::NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(),
        );
        let mut m = ScopeMapping {
            property: "properties/1".into(),
            site: "sc-domain:example.com".into(),
            account: "accounts/pub-1".into(),
            ad_site: "example.com".into(),
        };
        let c = Metadata {
            zone: Some("Europe/Istanbul".into()),
            ..Default::default()
        };
        let mut a = Metadata {
            zone: c.zone.clone(),
            currency: Some("TRY".into()),
            actual: Some(range),
            ..Default::default()
        };
        assert!(allow_rate(
            Some(&m),
            Some(&c),
            Some(&c),
            Some(&a),
            range,
            true
        ));
        assert!(!allow_rate(None, Some(&c), Some(&c), Some(&a), range, true));
        assert!(!allow_rate(
            Some(&m),
            Some(&c),
            Some(&c),
            Some(&a),
            range,
            false
        ));
        a.zone = Some("America/Los_Angeles".into());
        assert!(!allow_rate(
            Some(&m),
            Some(&c),
            Some(&c),
            Some(&a),
            range,
            true
        ));
        a.zone = c.zone.clone();
        a.currency = None;
        assert!(!allow_rate(
            Some(&m),
            Some(&c),
            Some(&c),
            Some(&a),
            range,
            true
        ));
        a.currency = Some("TRY".into());
        a.partial = true;
        assert!(!allow_rate(
            Some(&m),
            Some(&c),
            Some(&c),
            Some(&a),
            range,
            true
        ));
        a.partial = false;
        m.site = "https://example.com/shop/".into();
        assert!(!allow_rate(
            Some(&m),
            Some(&c),
            Some(&c),
            Some(&a),
            range,
            true
        ));
        m.site = "sc-domain:notexample.com".into();
        assert!(!m.valid());
        m.site = "sc-domain:example.com".into();
        m.ad_site = "(Tüm hesap)".into();
        assert!(!m.valid());
    }
}

#[cfg(test)]
mod scope_diagnostic_tests {
    use super::*;
    #[test]
    fn distinguish_prefix_and_domain_mismatch() {
        assert_eq!(scope_issue("sc-domain:example.com", "example.com"), None);
        assert!(scope_issue("https://example.com/", "example.com")
            .unwrap()
            .contains("URL-prefix"));
        assert!(scope_issue("sc-domain:other.com", "example.com")
            .unwrap()
            .contains("farklı"));
        assert!(scope_issue("sc-domain:example.com", "(Tüm hesap)")
            .unwrap()
            .contains("tüm hesap"));
    }
}

#[cfg(test)]
mod third_audit_period_tests {
    use super::*;
    #[test]
    fn reject_partial_previous_period() {
        let current = Metadata {
            zone: Some("Europe/Istanbul".into()),
            ..Default::default()
        };
        let previous = Metadata {
            partial: true,
            ..current.clone()
        };
        assert!(comparable_periods(Some(&current), Some(&current)));
        assert!(
            !comparable_periods(Some(&current), Some(&previous)),
            "partial previous period must reject comparison"
        );
    }
    #[test]
    fn reject_different_period_zones() {
        let current = Metadata {
            zone: Some("Europe/Istanbul".into()),
            ..Default::default()
        };
        let previous = Metadata {
            zone: Some("America/Los_Angeles".into()),
            ..current.clone()
        };
        assert!(comparable_periods(Some(&current), Some(&current)));
        assert!(
            !comparable_periods(Some(&current), Some(&previous)),
            "different period zones must reject comparison"
        );
    }
    #[test]
    fn reject_different_search_aggregation() {
        let current = Metadata {
            zone: Some("America/Los_Angeles".into()),
            sc_aggregation: Some("byProperty".into()),
            ..Default::default()
        };
        let previous = Metadata {
            sc_aggregation: Some("byPage".into()),
            ..current.clone()
        };
        assert!(comparable_periods(Some(&current), Some(&current)));
        assert!(!comparable_periods(Some(&current), Some(&previous)));
    }
}
