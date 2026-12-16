use chrono::{Datelike, Days, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

pub type Rows = BTreeMap<Vec<String>, Vec<f64>>;
pub type Range = (NaiveDate, NaiveDate);
pub const RANGES: &[&str] = &[
    "Bugün",
    "Dün",
    "Son 2 gün",
    "Son 7 gün",
    "Son 30 gün",
    "Bu ay",
    "Geçen ay",
    "Son 3 ay",
    "Son 6 ay",
    "Son 1 yıl",
    "Özel aralık",
];

pub fn resolve_range(
    label: &str,
    start: &str,
    end: &str,
    today: NaiveDate,
) -> Result<Range, String> {
    let back = |d: NaiveDate, n| {
        d.checked_sub_days(Days::new(n))
            .ok_or_else(|| "Tarih sınır dışında".to_owned())
    };
    let yesterday = back(today, 1)?;
    let first = today.with_day(1).ok_or("Geçersiz tarih")?;
    let range = match label {
        "Bugün" => (today, today),
        "Dün" => (yesterday, yesterday),
        "Bu ay" => (first, today),
        "Geçen ay" => {
            let e = back(first, 1)?;
            (e.with_day(1).ok_or("Geçersiz tarih")?, e)
        }
        "Son 2 gün" | "Son 7 gün" | "Son 30 gün" | "Son 3 ay" | "Son 6 ay" | "Son 1 yıl" => {
            let n = match label {
                "Son 2 gün" => 2,
                "Son 7 gün" => 7,
                "Son 30 gün" => 30,
                "Son 3 ay" => 90,
                "Son 6 ay" => 180,
                _ => 365,
            };
            (back(yesterday, n - 1)?, yesterday)
        }
        "Özel aralık" => {
            let parse = |s: &str| {
                NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")
                    .map_err(|_| "Tarih YYYY-AA-GG biçiminde olmalı".to_owned())
            };
            (parse(start)?, parse(end)?)
        }
        _ => return Err("Bilinmeyen tarih aralığı".into()),
    };
    if range.0 > range.1 {
        return Err("Başlangıç tarihi bitişten sonra olamaz.".into());
    }
    Ok(range)
}
pub fn previous((s, e): Range) -> Option<Range> {
    if s > e {
        return None;
    }
    let pe = s.pred_opt()?;
    Some((
        pe.checked_sub_days(Days::new((e - s).num_days() as u64))?,
        pe,
    ))
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Text,
    Int,
    Float,
    Money,
    Percent,
    Position,
    Duration,
    Delta,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Text(String),
    Number(f64),
    Empty,
    New,
}
#[derive(Clone, Debug)]
pub struct Column {
    pub label: String,
    pub kind: Kind,
}
#[derive(Clone, Debug, Default)]
pub struct Table {
    pub cols: Vec<Column>,
    pub rows: Vec<Vec<Cell>>,
    pub invert_delta: bool,
    pub row_invert: Vec<bool>,
    pub notes: Vec<String>,
}
pub fn delta(c: f64, p: f64) -> Cell {
    if !c.is_finite() || !p.is_finite() {
        return Cell::Empty;
    }
    if p == 0.0 {
        if c == 0.0 {
            Cell::Empty
        } else {
            Cell::New
        }
    } else {
        let change = (c - p) / p.abs() * 100.0;
        if change.is_finite() {
            Cell::Number(change)
        } else {
            Cell::Empty
        }
    }
}
pub fn number(v: f64, decimals: usize, group: bool) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let s = format!("{v:.decimals$}");
    let (whole, frac) = s.split_once('.').unwrap_or((&s, ""));
    let mut out = String::new();
    let digits = whole.trim_start_matches('-');
    if whole.starts_with('-') {
        out.push('-');
    }
    for (i, c) in digits.chars().enumerate() {
        if group && i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if !frac.is_empty() {
        out.push(',');
        out.push_str(frac);
    }
    out
}
pub fn format_cell(c: &Cell, k: Kind) -> String {
    match c {
        Cell::Text(s) => s.clone(),
        Cell::Empty => String::new(),
        Cell::New => "yeni".into(),
        Cell::Number(v) if !v.is_finite() => String::new(),
        Cell::Number(v) => match k {
            Kind::Int => number(*v, 0, true),
            Kind::Float | Kind::Money => number(*v, 2, true),
            Kind::Percent => format!("%{}", number(*v * 100.0, 1, false)),
            Kind::Position => number(*v, 1, false),
            Kind::Delta => format!(
                "{}{}%",
                if *v >= 0.0 { "+" } else { "" },
                number(*v, 1, false)
            ),
            Kind::Duration => {
                let sec = v.round_ties_even().max(0.0) as u64;
                if sec >= 3600 {
                    format!("{}sa {}dk", sec / 3600, (sec % 3600) / 60)
                } else if sec >= 60 {
                    format!("{}dk {:02}sn", sec / 60, sec % 60)
                } else {
                    format!("{sec}sn")
                }
            }
            Kind::Text => v.to_string(),
        },
    }
}
fn col(label: &str, kind: Kind) -> Column {
    Column {
        label: label.into(),
        kind,
    }
}
fn val(rows: &Rows, key: &[String], i: usize) -> f64 {
    rows.get(key).and_then(|r| r.get(i)).copied().unwrap_or(0.0)
}
fn invert(label: &str) -> bool {
    matches!(label, "Hemen çıkma" | "Ort. sıra")
}
// Only an explicit numeric observation is zero. Missing rows are unknown.
pub fn metric_cell(rows: &Rows, key: &[String], i: usize, _kind: Kind) -> Cell {
    match rows.get(key).and_then(|r| r.get(i)).copied() {
        Some(v) if v.is_finite() => Cell::Number(v),
        _ => Cell::Empty,
    }
}
pub fn cell_delta(c: &Cell, p: &Cell) -> Cell {
    match (c, p) {
        (Cell::Number(c), Cell::Number(p)) => delta(*c, *p),
        _ => Cell::Empty,
    }
}
pub fn display_cell(c: &Cell, kind: Kind) -> Cell {
    if matches!(c, Cell::Empty) {
        Cell::Empty
    } else {
        Cell::Text(format_cell(c, kind))
    }
}
pub fn compose(
    labels: &[&str],
    specs: &[(&str, Kind)],
    current: &Rows,
    prev: Option<&Rows>,
    order_dim: bool,
) -> Table {
    let mut t = Table::default();
    if specs.is_empty() {
        return t;
    }
    if labels.is_empty() {
        t.cols = vec![col("Metrik", Kind::Text), col("Bu dönem", Kind::Text)];
        if prev.is_some() {
            t.cols
                .extend([col("Önceki dönem", Kind::Text), col("Değişim", Kind::Delta)]);
        }
        for (i, (label, kind)) in specs.iter().enumerate() {
            let c = metric_cell(current, &[], i, *kind);
            let mut row = vec![Cell::Text(label.to_string()), display_cell(&c, *kind)];
            if let Some(p) = prev {
                let p = metric_cell(p, &[], i, *kind);
                row.extend([display_cell(&p, *kind), cell_delta(&c, &p)]);
            }
            t.rows.push(row);
            t.row_invert.push(invert(label));
        }
        return t;
    }
    t.cols.extend(labels.iter().map(|l| col(l, Kind::Text)));
    t.cols.extend(specs.iter().map(|(l, k)| col(l, *k)));
    if prev.is_some() {
        t.cols.extend([
            col(&format!("Önceki {}", specs[0].0), specs[0].1),
            col(&format!("Değişim {}", specs[0].0), Kind::Delta),
        ]);
    }
    let mut keys: BTreeSet<Vec<String>> = current.keys().cloned().collect();
    if let Some(p) = prev {
        keys.extend(p.keys().cloned());
    }
    let mut keys: Vec<_> = keys.into_iter().collect();
    if !order_dim {
        keys.sort_by(|a, b| {
            val(current, b, 0)
                .total_cmp(&val(current, a, 0))
                .then_with(|| {
                    prev.map(|p| val(p, b, 0).total_cmp(&val(p, a, 0)))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| a.cmp(b))
        });
    }
    for key in keys {
        let mut row: Vec<_> = key.iter().cloned().map(Cell::Text).collect();
        row.extend((0..specs.len()).map(|i| metric_cell(current, &key, i, specs[i].1)));
        if let Some(p) = prev {
            let p = metric_cell(p, &key, 0, specs[0].1);
            let c = metric_cell(current, &key, 0, specs[0].1);
            let change = cell_delta(&c, &p);
            row.extend([p, change]);
        }
        t.rows.push(row);
    }
    t.invert_delta = invert(specs[0].0);
    t
}
pub fn combined(clean: &Rows, suspicious: &Rows, ad: &Rows) -> Table {
    let keys: BTreeSet<_> = clean
        .keys()
        .chain(suspicious.keys())
        .chain(ad.keys())
        .cloned()
        .collect();
    let cols = vec![
        col("Tarih", Kind::Text),
        col("Temiz oturum (GA)", Kind::Int),
        col("Şüpheli oturum (GA)", Kind::Int),
        col("Sayfa görüntüleme (AdSense)", Kind::Int),
        col("Kazanç (AdSense)", Kind::Money),
        col("1000 temiz oturum başına kazanç", Kind::Money),
    ];
    let rows = keys
        .into_iter()
        .filter_map(|key| {
            let date = key.first()?.clone();
            let c = clean.get(&key).and_then(|v| v.first()).copied();
            let b = suspicious.get(&key).and_then(|v| v.first()).copied();
            let earn = ad.get(&key).and_then(|v| v.first()).copied();
            let views = ad.get(&key).and_then(|v| v.get(1)).copied();
            let cell = |v: Option<f64>| {
                v.filter(|x| x.is_finite())
                    .map(Cell::Number)
                    .unwrap_or(Cell::Empty)
            };
            let rpm = match (c, earn) {
                (Some(c), Some(e)) if c > 0.0 => cell(Some(e / c * 1000.0)),
                _ => Cell::Empty,
            };
            Some(vec![
                Cell::Text(date),
                cell(c),
                cell(b),
                cell(views),
                cell(earn),
                rpm,
            ])
        })
        .collect();
    Table {
        cols,
        rows,
        ..Default::default()
    }
}
fn norm(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'ç' | 'Ç' => 'c',
            'ğ' | 'Ğ' => 'g',
            'ı' | 'İ' => 'i',
            'ö' | 'Ö' => 'o',
            'ş' | 'Ş' => 's',
            'ü' | 'Ü' => 'u',
            _ => c.to_ascii_lowercase(),
        })
        .collect()
}
pub fn match_site<'a>(property: &str, candidates: &'a [String]) -> Option<&'a str> {
    if property.is_empty() || property == "(Yok)" {
        return None;
    }
    let base = norm(property.split(" (").next().unwrap_or(""));
    let raw: Vec<&str> = base
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| s.len() >= 3)
        .collect();
    let noise = [
        "ga4",
        "ga",
        "analytics",
        "universal",
        "property",
        "rehberi",
        "guide",
        "web",
        "site",
        "blog",
        "com",
        "org",
        "net",
        "tr",
    ];
    let tokens: Vec<_> = raw.iter().copied().filter(|s| !noise.contains(s)).collect();
    let tokens = if tokens.is_empty() { raw } else { tokens };
    if tokens.is_empty() {
        return None;
    }
    let joined = tokens.concat();
    let normalized: Vec<_> = candidates
        .iter()
        .map(|c| {
            let n = norm(c);
            let mut s = n.trim();
            for prefix in ["sc-domain:", "https://", "http://"] {
                if let Some(rest) = s.strip_prefix(prefix) {
                    s = rest;
                }
            }
            if let Some(rest) = s.strip_prefix("www.") {
                s = rest;
            }
            (
                c,
                s.chars()
                    .filter(|c| c.is_ascii_alphanumeric())
                    .collect::<String>(),
            )
        })
        .collect();
    if let Some((c, _)) = normalized
        .iter()
        .filter(|(_, s)| s.contains(&joined))
        .min_by_key(|(c, _)| c.len())
    {
        return Some(c.as_str());
    }
    let mut best = None;
    let mut score = (0, 0);
    for (c, n) in &normalized {
        let hits: Vec<_> = tokens.iter().filter(|t| n.contains(**t)).collect();
        let s = (hits.len(), hits.iter().map(|t| t.len()).sum());
        if s > score {
            score = s;
            best = Some(c.as_str());
        }
    }
    best
}
fn csv_text(s: &str) -> String {
    // Prevent spreadsheet formula execution from untrusted dimensions.
    if s.trim_start_matches(|c: char| {
        c.is_whitespace() || c.is_control() || matches!(c, '\u{feff}' | '\u{200b}' | '\u{2060}')
    })
    .starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠'])
        || s.starts_with(['\t', '\r', '\n'])
    {
        format!("'{s}")
    } else {
        s.into()
    }
}
pub fn write_csv<W: Write>(mut out: W, t: &Table) -> Result<(), Box<dyn std::error::Error>> {
    out.write_all(&[0xef, 0xbb, 0xbf])?;
    let mut w = csv::WriterBuilder::new()
        .delimiter(b';')
        .terminator(csv::Terminator::CRLF)
        .from_writer(out);
    let mut headers: Vec<_> = t.cols.iter().map(|c| csv_text(&c.label)).collect();
    if !t.notes.is_empty() {
        headers.push(csv_text(&format!("Rapor bilgisi: {}", t.notes.join(" | "))));
    }
    w.write_record(headers)?;
    for row in &t.rows {
        let mut record: Vec<_> = t
            .cols
            .iter()
            .zip(row)
            .map(|(col, c)| match c {
                Cell::Text(s) => csv_text(s),
                Cell::Number(v) if col.kind == Kind::Int => number(*v, 0, false),
                Cell::Number(v) if col.kind != Kind::Delta => number(*v, 4, false),
                _ => format_cell(c, col.kind),
            })
            .collect();
        if !t.notes.is_empty() {
            record.push(csv_text(&t.notes.join(" | ")));
        }
        w.write_record(record)?;
    }
    w.flush()?;
    Ok(())
}
pub fn markdown_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\r' | '\n' | '\t' => out.push(' '),
            '|' => out.push_str("&#124;"),
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\\' | '[' | ']' | '(' | ')' | '!' | '*' | '_' | '`' | '#' | '~' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}
pub fn markdown_table(t: &Table, limit: usize) -> String {
    let esc = markdown_escape;
    let mut out = String::new();
    for note in &t.notes {
        out.push_str(&format!("- {}\n", esc(note)));
    }
    if !t.notes.is_empty() {
        out.push('\n');
    }
    out.push_str(&format!(
        "| {} |\n|{}|\n",
        t.cols
            .iter()
            .map(|c| esc(&c.label))
            .collect::<Vec<_>>()
            .join(" | "),
        vec!["---"; t.cols.len()].join("|")
    ));
    for row in t.rows.iter().take(limit) {
        out.push_str(&format!(
            "| {} |\n",
            t.cols
                .iter()
                .zip(row)
                .map(|(c, v)| esc(&format_cell(v, c.kind)))
                .collect::<Vec<_>>()
                .join(" | ")
        ));
    }
    if t.rows.len() > limit {
        out.push_str(&format!(
            "\n(Toplam {} satır, ilk {limit} gösterildi)\n",
            t.rows.len()
        ));
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }
    #[test]
    fn date_presets() {
        let t = d("2024-03-01");
        assert_eq!(
            resolve_range("Geçen ay", "", "", t).unwrap(),
            (d("2024-02-01"), d("2024-02-29"))
        );
        let r = resolve_range("Son 7 gün", "", "", t).unwrap();
        assert_eq!(r, (d("2024-02-23"), d("2024-02-29")));
        assert_eq!(previous(r).unwrap(), (d("2024-02-16"), d("2024-02-22")));
        assert!(resolve_range("Özel aralık", "2024-03-02", "2024-03-01", t).is_err());
    }
    #[test]
    fn formatting() {
        assert_eq!(number(1234.5, 2, true), "1.234,50");
        assert_eq!(delta(1., 0.), Cell::New);
        assert_eq!(delta(0., 0.), Cell::Empty);
        assert_eq!(delta(15., 10.), Cell::Number(50.));
    }
    #[test]
    fn matching() {
        let s = vec![
            "https://example.org/".into(),
            "sc-domain:gezirehberi.com".into(),
        ];
        assert_eq!(
            match_site("Gezi Rehberi GA4 (123)", &s),
            Some("sc-domain:gezirehberi.com")
        );
    }
    #[test]
    fn combine() {
        let k = vec!["2024-01-01".into()];
        let c = Rows::from([(k.clone(), vec![200.])]);
        let a = Rows::from([(k, vec![5., 80.])]);
        assert_eq!(combined(&c, &Rows::new(), &a).rows[0][5], Cell::Number(25.));
    }
    #[test]
    fn safe_csv() {
        let t = Table {
            cols: vec![col("Sayfa", Kind::Text)],
            rows: vec![vec![Cell::Text("=1+1".into())]],
            ..Default::default()
        };
        let mut bytes = vec![];
        write_csv(&mut bytes, &t).unwrap();
        assert!(bytes.starts_with(&[0xef, 0xbb, 0xbf]));
        assert!(String::from_utf8(bytes).unwrap().contains("'=1+1"));
    }
}

// Conservative auto-match used by UI: a single distinct candidate must match.
pub fn unique_site_match<'a>(hint: &str, candidates: &'a [String]) -> Option<&'a str> {
    let matched: Vec<&str> = candidates
        .iter()
        .filter(|c| match_site(hint, std::slice::from_ref(*c)).is_some())
        .map(String::as_str)
        .collect();
    if matched.len() == 1 {
        Some(matched[0])
    } else {
        None
    }
}
#[cfg(test)]
mod audit_tests {
    use super::*;
    #[test]
    fn ambiguous_match_requires_manual_selection() {
        let sites = vec![
            "sc-domain:example.com".into(),
            "https://blog.example.com/".into(),
        ];
        assert_eq!(unique_site_match("Example GA4 (123)", &sites), None);
        assert_eq!(
            unique_site_match("Example GA4 (123)", &sites[..1]),
            Some("sc-domain:example.com")
        );
    }
    #[test]
    fn missing_average_is_not_zero() {
        let t = compose(
            &[],
            &[("Ort. sıra", Kind::Position), ("Tıklama", Kind::Int)],
            &Rows::new(),
            Some(&Rows::from([(vec![], vec![3., 8.])])),
            false,
        );
        assert_eq!(t.rows[0][1], Cell::Empty);
        assert_eq!(t.rows[0][3], Cell::Empty);
        assert_eq!(t.rows[1][1], Cell::Empty);
        assert_eq!(t.rows[1][3], Cell::Empty);
    }
}

#[cfg(test)]
mod combined_missing_tests {
    use super::*;
    #[test]
    fn absent_daily_source_is_blank() {
        let clean = Rows::from([(vec!["2026-12-01".into()], vec![200.])]);
        let t = combined(&clean, &Rows::new(), &Rows::new());
        assert_eq!(t.rows[0][1], Cell::Number(200.));
        assert_eq!(t.rows[0][4], Cell::Empty);
        assert_eq!(t.rows[0][5], Cell::Empty);
    }
}

#[cfg(test)]
mod observed_value_tests {
    use super::*;
    #[test]
    fn absent_income_and_explicit_zero_are_different() {
        let previous = Rows::from([(vec![], vec![20.])]);
        let absent = compose(
            &[],
            &[("Kazanç", Kind::Money)],
            &Rows::new(),
            Some(&previous),
            false,
        );
        assert_eq!(
            absent.rows[0],
            vec![
                Cell::Text("Kazanç".into()),
                Cell::Empty,
                Cell::Text("20,00".into()),
                Cell::Empty
            ]
        );
        let zero = compose(
            &[],
            &[("Kazanç", Kind::Money)],
            &Rows::from([(vec![], vec![0.])]),
            Some(&previous),
            false,
        );
        assert_eq!(zero.rows[0][1], Cell::Text("0,00".into()));
        assert_eq!(zero.rows[0][3], Cell::Number(-100.));
    }
    #[test]
    fn absent_breakdown_not_zero() {
        let old = Rows::from([(vec!["/a".into()], vec![20.])]);
        let t = compose(
            &["Sayfa"],
            &[("Kazanç", Kind::Money)],
            &Rows::new(),
            Some(&old),
            false,
        );
        assert_eq!(
            t.rows[0],
            vec![
                Cell::Text("/a".into()),
                Cell::Empty,
                Cell::Number(20.),
                Cell::Empty
            ]
        );
    }
}

pub fn compare_cells(a: &Cell, b: &Cell) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    fn turkish(s: &str) -> Vec<u32> {
        let alphabet = "abcçdefgğhıijklmnoöprsştuüvyz";
        s.chars()
            .flat_map(|c| match c {
                'I' => vec!['ı'],
                'İ' => vec!['i'],
                _ => c.to_lowercase().collect(),
            })
            .map(|c| {
                alphabet
                    .chars()
                    .position(|a| a == c)
                    .map(|n| n as u32 + 1)
                    .unwrap_or(100 + c as u32)
            })
            .collect()
    }
    match (a, b) {
        (Cell::Number(a), Cell::Number(b)) => a.total_cmp(b),
        (Cell::Text(a), Cell::Text(b)) => turkish(a).cmp(&turkish(b)).then_with(|| a.cmp(b)),
        (Cell::Empty, Cell::Empty) | (Cell::New, Cell::New) => Ordering::Equal,
        (Cell::Empty, _) => Ordering::Less,
        (_, Cell::Empty) => Ordering::Greater,
        (Cell::New, _) => Ordering::Greater,
        (_, Cell::New) => Ordering::Less,
        (Cell::Text(_), _) => Ordering::Greater,
        (_, Cell::Text(_)) => Ordering::Less,
    }
}
pub fn sort_table(t: &mut Table, column: usize, ascending: bool) {
    let mut indices: Vec<_> = (0..t.rows.len()).collect();
    indices.sort_by(|a, b| {
        let order = match (t.rows[*a].get(column), t.rows[*b].get(column)) {
            (Some(a), Some(b)) => compare_cells(a, b),
            _ => std::cmp::Ordering::Equal,
        };
        if ascending {
            order
        } else {
            order.reverse()
        }
    });
    let mut rows: Vec<_> = std::mem::take(&mut t.rows).into_iter().map(Some).collect();
    t.rows = indices
        .iter()
        .map(|&i| rows[i].take().expect("unique row index"))
        .collect();
    if !t.row_invert.is_empty() {
        let old = std::mem::take(&mut t.row_invert);
        t.row_invert = indices
            .iter()
            .map(|&i| old.get(i).copied().unwrap_or(t.invert_delta))
            .collect();
    }
}
#[cfg(test)]
mod export_safety_tests {
    use super::*;
    #[test]
    fn wide_formulas_and_numeric_negative() {
        for s in [
            "＝audit",
            " \u{feff}＋audit",
            "＠audit",
            "\u{200b}－audit",
            "\tlabel",
        ] {
            assert_eq!(csv_text(s), format!("'{s}"));
        }
        let t = Table {
            cols: vec![Column {
                label: "value".into(),
                kind: Kind::Money,
            }],
            rows: vec![vec![Cell::Number(-12.5)]],
            ..Default::default()
        };
        let mut bytes = vec![];
        write_csv(&mut bytes, &t).unwrap();
        assert!(String::from_utf8(bytes)
            .unwrap()
            .contains("\r\n-12,5000\r\n"));
    }
    #[test]
    fn markdown_escapes_untrusted_markup() {
        let s = markdown_escape("<img src=x> [link](https://example.com) ![image] # *x* |");
        assert!(!s.contains("<img"));
        assert!(s.contains("&lt;img"));
        assert!(s.contains("\\[link\\]"));
        assert!(s.contains("\\!"));
        assert!(!s.contains('|'));
        assert!(s.contains("&#124;"));
    }
    #[test]
    fn sort_preserves_row_metadata_and_export_order() {
        let mut t = Table {
            cols: vec![Column {
                label: "Ad".into(),
                kind: Kind::Text,
            }],
            rows: vec![
                vec![Cell::Text("İstanbul".into())],
                vec![Cell::Text("Isparta".into())],
            ],
            row_invert: vec![true, false],
            ..Default::default()
        };
        sort_table(&mut t, 0, true);
        assert_eq!(t.rows[0][0], Cell::Text("Isparta".into()));
        assert_eq!(t.row_invert, vec![false, true]);
        let md = markdown_table(&t, 1);
        assert!(md.contains("Isparta"));
        assert!(!md.contains("İstanbul"));
        sort_table(&mut t, 0, false);
        assert_eq!(t.rows[0][0], Cell::Text("İstanbul".into()));
        assert_eq!(t.row_invert, vec![true, false]);
    }
}
