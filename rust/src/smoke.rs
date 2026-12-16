//! Release binary smoke test, no network, files or credentials.
use crate::{
    core::{self, Cell, Rows},
    google,
    reports::REPORTS,
};
use chrono::NaiveDate;
use serde_json::json;
pub fn run() -> Result<(), String> {
    if REPORTS.len() != 33 {
        return Err("Report inventory".into());
    }
    let day = NaiveDate::from_ymd_opt(2026, 12, 8).ok_or("Date")?;
    let (s, e) = core::resolve_range("Son 7 gün", "", "", day)?;
    if s.to_string() != "2026-12-01" || e.to_string() != "2026-12-07" {
        return Err("Range".into());
    }
    let response = json!({"rows":[{"dimensionValues":[{"value":"20261201"}],"metricValues":[{"value":"200"}]}]});
    let (clean, _) = google::parse_ga(&response, &["date"], false)?;
    let ads = Rows::from([(vec!["2026-12-01".into()], vec![4., 300.])]);
    let table = core::combined(&clean, &Rows::new(), &ads);
    if table.rows.first().and_then(|r| r.get(5)) != Some(&Cell::Number(20.)) {
        return Err("Revenue".into());
    }
    let mut csv = vec![];
    core::write_csv(&mut csv, &table).map_err(|_| "CSV")?;
    if !csv.starts_with(&[0xef, 0xbb, 0xbf]) {
        return Err("CSV BOM".into());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    #[test]
    fn offline_smoke() {
        super::run().unwrap();
    }
}
