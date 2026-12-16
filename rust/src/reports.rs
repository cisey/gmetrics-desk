//! Report inventory matching the Python implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Ga,
    Search,
    Ads,
    Combined,
}
#[derive(Debug, Clone, Copy)]
pub struct Report {
    pub source: Source,
    pub name: &'static str,
    pub dims: &'static [&'static str],
    pub metrics: &'static [&'static str],
    pub compare: bool,
    pub order_dim: bool,
    pub special: Option<&'static str>,
}
const TRAF: &[&str] = &[
    "sessions",
    "activeUsers",
    "newUsers",
    "engagementRate",
    "averageSessionDuration",
];
const AD: &[&str] = &[
    "totalAdRevenue",
    "publisherAdImpressions",
    "publisherAdClicks",
];
const ADS: &[&str] = &[
    "ESTIMATED_EARNINGS",
    "PAGE_VIEWS",
    "IMPRESSIONS",
    "CLICKS",
    "PAGE_VIEWS_RPM",
    "COST_PER_CLICK",
    "PAGE_VIEWS_CTR",
];
const SC: &[&str] = &["clicks", "impressions", "ctr", "position"];
macro_rules! rep {
    ($s:ident,$n:expr,$d:expr,$m:expr,$c:expr,$o:expr) => {
        Report {
            source: Source::$s,
            name: $n,
            dims: $d,
            metrics: $m,
            compare: $c,
            order_dim: $o,
            special: None,
        }
    };
}
pub const REPORTS: &[Report] = &[
    rep!(
        Ga,
        "Özet",
        &[],
        &[
            "activeUsers",
            "newUsers",
            "sessions",
            "engagedSessions",
            "screenPageViews",
            "screenPageViewsPerSession",
            "averageSessionDuration",
            "engagementRate",
            "bounceRate",
            "eventCount"
        ],
        true,
        false
    ),
    Report {
        special: Some("split_summary"),
        ..rep!(
            Ga,
            "Temiz / şüpheli özet",
            &[],
            &[
                "sessions",
                "activeUsers",
                "newUsers",
                "engagedSessions",
                "screenPageViews",
                "engagementRate",
                "averageSessionDuration"
            ],
            true,
            false
        )
    },
    Report {
        special: Some("split_daily"),
        ..rep!(
            Ga,
            "Temiz / şüpheli günlük",
            &["date"],
            &["sessions", "engagedSessions"],
            false,
            true
        )
    },
    rep!(
        Ga,
        "Sayfalar",
        &["pageTitle", "pagePath"],
        &[
            "screenPageViews",
            "activeUsers",
            "averageSessionDuration",
            "engagementRate",
            "bounceRate"
        ],
        true,
        false
    ),
    rep!(Ga, "Giriş sayfaları", &["landingPage"], TRAF, true, false),
    rep!(
        Ga,
        "Kanallar",
        &["sessionDefaultChannelGroup"],
        TRAF,
        true,
        false
    ),
    rep!(
        Ga,
        "Kaynak / ortam",
        &["sessionSource", "sessionMedium"],
        TRAF,
        true,
        false
    ),
    rep!(Ga, "Ülke", &["country"], TRAF, true, false),
    rep!(Ga, "Şehir", &["country", "city"], TRAF, true, false),
    rep!(Ga, "Cihaz", &["deviceCategory"], TRAF, true, false),
    rep!(Ga, "Tarayıcı", &["browser"], TRAF, true, false),
    rep!(
        Ga,
        "İşletim sistemi",
        &["operatingSystem"],
        TRAF,
        true,
        false
    ),
    rep!(Ga, "Yeni / dönen", &["newVsReturning"], TRAF, true, false),
    rep!(
        Ga,
        "Günlük trend",
        &["date"],
        &[
            "activeUsers",
            "sessions",
            "screenPageViews",
            "newUsers",
            "engagementRate"
        ],
        false,
        true
    ),
    rep!(
        Ga,
        "Saat bazında",
        &["hour"],
        &["sessions", "activeUsers"],
        true,
        true
    ),
    rep!(
        Ga,
        "Haftanın günü",
        &["dayOfWeekName"],
        &["sessions", "activeUsers", "screenPageViews"],
        true,
        false
    ),
    rep!(
        Ga,
        "Olaylar",
        &["eventName"],
        &["eventCount", "activeUsers"],
        true,
        false
    ),
    rep!(Ga, "Reklam geliri (sayfa)", &["pagePath"], AD, true, false),
    rep!(Ga, "Reklam geliri (gün)", &["date"], AD, false, true),
    rep!(Search, "Özet", &[], SC, true, false),
    rep!(Search, "Sorgular", &["query"], SC, true, false),
    rep!(Search, "Sayfalar", &["page"], SC, true, false),
    rep!(Search, "Sorgu + sayfa", &["query", "page"], SC, true, false),
    rep!(Search, "Ülke", &["country"], SC, true, false),
    rep!(Search, "Cihaz", &["device"], SC, true, false),
    rep!(Search, "Günlük", &["date"], SC, false, true),
    rep!(Ads, "Özet", &[], ADS, true, false),
    rep!(Ads, "Site", &["OWNED_SITE_DOMAIN_NAME"], ADS, true, false),
    rep!(Ads, "Günlük", &["DATE"], ADS, false, true),
    rep!(Ads, "Ülke", &["COUNTRY_NAME"], ADS, true, false),
    rep!(Ads, "Platform", &["PLATFORM_TYPE_NAME"], ADS, true, false),
    rep!(
        Ads,
        "Reklam birimi",
        &["AD_UNIT_NAME"],
        &["ESTIMATED_EARNINGS", "IMPRESSIONS", "CLICKS"],
        true,
        false
    ),
    Report {
        special: Some("combined"),
        ..rep!(
            Combined,
            "AD+GA · Gelir ve trafik (günlük)",
            &["date"],
            &[],
            false,
            true
        )
    },
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory() {
        assert_eq!(REPORTS.len(), 33);
        assert_eq!(
            REPORTS.iter().filter(|r| r.source == Source::Ga).count(),
            19
        );
        assert_eq!(
            REPORTS
                .iter()
                .filter(|r| r.source == Source::Search)
                .count(),
            7
        );
        assert_eq!(
            REPORTS.iter().filter(|r| r.source == Source::Ads).count(),
            6
        );
    }
}
