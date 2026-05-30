use indexmap::IndexMap;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct CategoryTotals {
    pub auto_pay: i64,
    pub final_pay: i64,
    pub count: usize,
}

#[derive(Debug, Clone)]
pub struct ReportRecord {
    pub category: String,
    pub staff_id: i64,
    pub staff_name: String,
    pub record_id: String,
    pub submitted_at: time::OffsetDateTime,
    pub fields: IndexMap<String, String>,
    pub auto_pay: i64,
    pub final_pay: i64,
    pub is_individual: bool,
    pub screenshots: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ReportBundle {
    pub month_label: String,
    pub start: time::Date,
    pub end: time::Date,
    pub staff_map: HashMap<i64, String>,
    pub active_staff: Vec<(i64, String)>,
    pub records: Vec<ReportRecord>,
    pub total_records: usize,
    pub total_screenshots: usize,
    pub grand_auto: i64,
    pub grand_final: i64,
    pub cat_totals: IndexMap<String, CategoryTotals>,
}
