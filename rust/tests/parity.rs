use chrono::NaiveDate;
use gmetrics_desk::{
    core::{self, Cell, Column, Kind, Rows, Table},
    export::{self, Snapshot, Tables},
    google,
    settings::Settings,
};
use serde_json::json;
fn d(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}
#[test]
fn python_date_presets() {
    let t = d("2026-12-08");
    for (label, s, e) in [
        ("Bugün", "2026-12-08", "2026-12-08"),
        ("Dün", "2026-12-07", "2026-12-07"),
        ("Son 7 gün", "2026-12-01", "2026-12-07"),
        ("Bu ay", "2026-12-01", "2026-12-08"),
        ("Geçen ay", "2026-11-01", "2026-11-30"),
    ] {
        assert_eq!(core::resolve_range(label, "", "", t).unwrap(), (d(s), d(e)));
    }
    assert_eq!(
        core::previous((d("2026-12-01"), d("2026-12-07"))).unwrap(),
        (d("2026-11-24"), d("2026-11-30"))
    );
}
#[test]
fn python_summary_and_breakdown() {
    let cur = Rows::from([(vec![], vec![100., 0.5])]);
    let prev = Rows::from([(vec![], vec![80., 0.4])]);
    let t = core::compose(
        &[],
        &[("Kullanıcı", Kind::Int), ("Hemen çıkma", Kind::Percent)],
        &cur,
        Some(&prev),
        false,
    );
    assert_eq!(t.row_invert, vec![false, true]);
    assert_eq!(t.rows[0][3], Cell::Number(25.));
    let key = |s: &str| vec![s.to_owned()];
    let c = Rows::from([(key("/a"), vec![10.]), (key("/b"), vec![0.])]);
    let p = Rows::from([
        (key("/a"), vec![5.]),
        (key("/b"), vec![1.]),
        (key("/c"), vec![50.]),
    ]);
    let t = core::compose(
        &["Sayfa"],
        &[("Görüntüleme", Kind::Int)],
        &c,
        Some(&p),
        false,
    );
    assert_eq!(
        t.rows.iter().map(|r| r[0].clone()).collect::<Vec<_>>(),
        vec![
            Cell::Text("/a".into()),
            Cell::Text("/c".into()),
            Cell::Text("/b".into())
        ]
    );
}
#[test]
fn formatting_compatibility() {
    for (k, v, s) in [
        (Kind::Int, 12345., "12.345"),
        (Kind::Money, 1234.5, "1.234,50"),
        (Kind::Percent, 0.1234, "%12,3"),
        (Kind::Duration, 3665., "1sa 1dk"),
        (Kind::Duration, 65., "1dk 05sn"),
        (Kind::Duration, 2.5, "2sn"),
    ] {
        assert_eq!(core::format_cell(&Cell::Number(v), k), s);
    }
}
#[test]
fn api_shapes_and_filters() {
    let range = (d("2026-12-01"), d("2026-12-07"));
    let q = google::ad_query(
        &["DATE"],
        &["ESTIMATED_EARNINGS"],
        range,
        Some("example.com"),
        true,
    );
    assert!(q.contains(&(
        "filters".into(),
        "OWNED_SITE_DOMAIN_NAME==example.com".into()
    )));
    assert!(!google::ad_query(
        &[],
        &["ESTIMATED_EARNINGS"],
        range,
        Some("(Tüm hesap)"),
        false
    )
    .iter()
    .any(|(k, _)| k == "filters"));
    let ga = google::ga_body(
        &["country"],
        &["sessions"],
        range,
        core::previous(range),
        1,
        &["Direct".into()],
        false,
    );
    assert_eq!(ga["dateRanges"].as_array().unwrap().len(), 2);
    assert_eq!(
        ga["dimensionFilter"]["notExpression"]["filter"]["inListFilter"]["values"],
        json!(["Direct"])
    );
    let summary = json!({"dimensionHeaders":[{"name":"dateRange"}],"rows":[{"dimensionValues":[{"value":"date_range_0"}],"metricValues":[{"value":"100"}]},{"dimensionValues":[{"value":"date_range_1"}],"metricValues":[{"value":"80"}]}]});
    let (c, p) = google::parse_ga(&summary, &[], true).unwrap();
    assert_eq!(c[&Vec::<String>::new()], vec![100.]);
    assert_eq!(p.unwrap()[&Vec::<String>::new()], vec![80.]);
}
#[test]
fn malformed_responses_fail() {
    assert!(google::parse_ga(&json!({"rows":{}}), &[], false).is_err());
    assert!(google::parse_sc(&json!({"error":{"code":403}}), &[]).is_err());
    assert!(google::parse_ad(&json!({"rows":"bad"}), 0, 1).is_err());
    let r = json!({"dimensionValues":[{"value":"TR"}],"metricValues":[{"value":"NaN"}]});
    assert!(google::parse_ga(&json!({"rows":[r]}), &["country"], false).is_err());
    let r = json!({"keys":["tur"],"clicks":1,"impressions":2,"ctr":0.5,"position":1});
    assert!(google::parse_sc(&json!({"rows":[r.clone(),r]}), &["country"]).is_err());
}
#[test]
fn settings_preserve_python_and_replace() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let python = r#"{"prop":"Python (1)","mode":1}"#;
    std::fs::write(dir.join("ayarlar.json"), python).unwrap();
    let (mut s, w) = Settings::load(dir);
    assert!(w.is_none());
    assert_eq!(s.prop, "Python (1)");
    s.prop = "Rust (2)".into();
    s.save(dir).unwrap();
    s.mode = 2;
    s.save(dir).unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.join("ayarlar.json")).unwrap(),
        python
    );
    assert_eq!(Settings::load(dir).0.mode, 2);
}
#[test]
fn exports_partial_and_no_overwrite() {
    let tmp = tempfile::tempdir().unwrap();
    let cols = vec![
        Column {
            label: "Sayfa".into(),
            kind: Kind::Text,
        },
        Column {
            label: "Görüntüleme".into(),
            kind: Kind::Int,
        },
    ];
    let t = Table {
        cols,
        rows: (0..250)
            .map(|i| vec![Cell::Text(format!("/p-{i}|x")), Cell::Number(i as f64)])
            .collect(),
        ..Default::default()
    };
    let a = export::csv(tmp.path(), "Sayfalar", &t).unwrap();
    let b = export::csv(tmp.path(), "Sayfalar", &t).unwrap();
    assert_ne!(a, b);
    assert!(std::fs::read(a).unwrap().starts_with(&[0xef, 0xbb, 0xbf]));
    let snapshot = Snapshot {
        settings: Settings {
            prop: "Test (123)".into(),
            ..Default::default()
        },
        range: (d("2026-12-01"), d("2026-12-07")),
        previous: None,
        complete: false,
        expected: 33,
    };
    let tables = Tables::from([
        ("GA · Sayfalar".into(), Ok(t)),
        ("SC · Özet".into(), Err("fixture error".into())),
    ]);
    let md = export::markdown(&tables, &snapshot);
    assert!(md.contains("kısmi / durduruldu"));
    assert!(md.contains("/p-0&#124;x"));
    assert!(!md.contains("/p-0/x"));
    assert!(md.contains("Toplam 250 satır"));
    assert!(!md.contains("/p-249/x"));
    assert!(md.contains("fixture error"));
}

#[test]
fn sc_parser_to_table_to_exports_preserves_distinct_metrics() {
    let response = json!({"rows":[
        {"keys":["/alpha"],"clicks":12,"impressions":345,"ctr":0.0348,"position":6.75}
    ]});
    let rows = google::parse_sc(&response, &["page"]).unwrap();
    let table = core::compose(
        &["Sayfa"],
        &[
            ("Tıklama", Kind::Int),
            ("Gösterim", Kind::Int),
            ("TO", Kind::Percent),
            ("Ort. sıra", Kind::Position),
        ],
        &rows,
        None,
        false,
    );
    assert_eq!(
        table.rows[0],
        vec![
            Cell::Text("/alpha".into()),
            Cell::Number(12.),
            Cell::Number(345.),
            Cell::Number(0.0348),
            Cell::Number(6.75),
        ]
    );
    let mut bytes = Vec::new();
    core::write_csv(&mut bytes, &table).unwrap();
    let csv = String::from_utf8(bytes).unwrap();
    assert!(csv.contains("/alpha;12;345;0,0348;6,7500"));
    let md = core::markdown_table(&table, 200);
    assert!(md.contains("| /alpha | 12 | 345 | %3,5 |"));
}
