use once_cell::sync::Lazy;
use std::collections::HashMap;

pub static REP_POINTS: Lazy<HashMap<&'static str, i32>> = Lazy::new(|| {
    [
        ("recruitment", 3),
        ("progress_report", 10),
        ("progress_help", 7),
        ("purchase_invoice", 5),
        ("mall_shop", 5),
        ("supplier", 5),
        ("demolition_report", 4),
        ("demolition_request", 1),
        ("eviction_report", 1),
        ("scroll_completion", 2),
        ("approval", 1),
    ]
    .into_iter()
    .collect()
});

pub static SCROLL_POINTS: Lazy<HashMap<&'static str, i32>> = Lazy::new(|| {
    [
        ("common", 1),
        ("special", 2),
        ("epic", 3),
        ("mystery", 3),
        ("mythic", 4),
        ("spawn_egg", 4),
        ("legendary", 5),
    ]
    .into_iter()
    .collect()
});
