//! Export the compiled report inventory for the independent Python comparison.
use gmetrics_desk::reports::{Source, REPORTS};
use serde_json::json;

fn main() {
    let reports: Vec<_> = REPORTS
        .iter()
        .map(|r| {
            let source = match r.source {
                Source::Ga => "ga",
                Source::Search => "sc",
                Source::Ads => "ad",
                Source::Combined => "combo",
            };
            json!({
                "source": source,
                "name": r.name,
                "dims": r.dims,
                "metrics": r.metrics,
                "compare": r.compare,
                "order_dim": r.order_dim,
                "special": r.special,
            })
        })
        .collect();
    println!("{}", serde_json::to_string(&reports).unwrap());
}
