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
}
impl Metadata {
    pub fn restricted(&self, name: &str) -> bool {
        self.unknown_restriction || self.restricted_metrics.contains(name)
    }
}
pub fn comparable_periods(current: Option<&Metadata>, previous: Option<&Metadata>) -> bool {
    matches!((current, previous), (Some(c), Some(p)) if !c.partial && !p.partial && c.zone.is_some() && c.zone == p.zone)
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScopeMapping {
    pub property: String,
    pub site: String,
    pub account: String,
    pub ad_site: String,
}
impl ScopeMapping {
    pub fn valid(&self) -> bool {
        let domain = self.ad_site.as_str();
        !domain.is_empty()
            && domain.contains('.')
            && domain
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
            && self.property.starts_with("properties/")
            && self.account.starts_with("accounts/")
            && self
                .site
                .strip_prefix("sc-domain:")
                .is_some_and(|s| s.eq_ignore_ascii_case(domain))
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
    let (Some(m), Some(c), Some(b), Some(a)) = (mapping, clean, bot, ad) else {
        return false;
    };
    m.valid()
        && hosts_verified
        && !c.partial
        && !b.partial
        && !a.partial
        && !c.restricted("sessions")
        && !b.restricted("sessions")
        && c.zone.is_some()
        && c.zone == b.zone
        && c.zone == a.zone
        && a.currency.is_some()
        && a.actual == Some(range)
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
        assert!(allow_rate(Some(&mapping), Some(&ga), Some(&ga), Some(&ad), requested, true));
        ad.actual = Some((day("2026-12-02"), day("2026-12-08")));
        assert!(!allow_rate(Some(&mapping), Some(&ga), Some(&ga), Some(&ad), requested, true), "shifted range must reject RPM");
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
