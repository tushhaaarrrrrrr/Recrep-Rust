use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FormTable {
    Recruitment,
    ProgressReport,
    PurchaseInvoice,
    MallShop,
    Supplier,
    DemolitionReport,
    DemolitionRequest,
    EvictionReport,
    ScrollCompletion,
}

impl FormTable {
    pub fn table_name(&self) -> &'static str {
        match self {
            Self::Recruitment      => "recruitment",
            Self::ProgressReport   => "progress_report",
            Self::PurchaseInvoice  => "purchase_invoice",
            Self::MallShop         => "mall_shop",
            Self::Supplier         => "supplier",
            Self::DemolitionReport => "demolition_report",
            Self::DemolitionRequest => "demolition_request",
            Self::EvictionReport   => "eviction_report",
            Self::ScrollCompletion => "scroll_completion",
        }
    }

    /// Human-readable title used in embed headings.
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::Recruitment      => "Recruitment",
            Self::ProgressReport   => "Progress Report",
            Self::PurchaseInvoice  => "Purchase Invoice",
            Self::MallShop         => "Mall Shop",
            Self::Supplier         => "Supplier",
            Self::DemolitionReport => "Demolition Report",
            Self::DemolitionRequest => "Demolition Request",
            Self::EvictionReport   => "Eviction Report",
            Self::ScrollCompletion => "Scroll Completion",
        }
    }

    pub fn prefix(&self) -> &'static str {
        match self {
            Self::Recruitment      => "rec",
            Self::ProgressReport   => "rep",
            Self::PurchaseInvoice  => "inv",
            Self::MallShop         => "msh",
            Self::Supplier         => "sup",
            Self::DemolitionReport => "dem",
            Self::DemolitionRequest => "dmr",
            Self::EvictionReport   => "evc",
            Self::ScrollCompletion => "scr",
        }
    }

    pub fn channel_config_key(&self) -> &'static str {
        match self {
            Self::Recruitment      => "recruitment_channel_id",
            Self::ProgressReport   => "progress_channel_id",
            Self::PurchaseInvoice  => "invoice_channel_id",
            Self::MallShop         => "mall_shop_channel_id",
            Self::Supplier         => "supplier_channel_id",
            Self::DemolitionReport | Self::DemolitionRequest => "demolition_channel_id",
            Self::EvictionReport   => "eviction_channel_id",
            Self::ScrollCompletion => "scroll_channel_id",
        }
    }

    pub fn thread_label(&self) -> &'static str {
        match self {
            Self::Recruitment      => "Recruitments",
            Self::ProgressReport   => "Progress Reports",
            Self::PurchaseInvoice  => "Invoices",
            Self::MallShop         => "Mall Shops",
            Self::Supplier         => "Suppliers",
            Self::DemolitionReport => "Demolitions",
            Self::DemolitionRequest => "Demolition Requests",
            Self::EvictionReport   => "Evictions",
            Self::ScrollCompletion => "Scrolls",
        }
    }

    pub fn display_id(&self, id: i64) -> String {
        format!("{}_{}", self.prefix(), id)
    }

    pub fn from_prefix(prefix: &str) -> Option<Self> {
        match prefix {
            "rec" => Some(Self::Recruitment),
            "rep" => Some(Self::ProgressReport),
            "inv" => Some(Self::PurchaseInvoice),
            "msh" => Some(Self::MallShop),
            "sup" => Some(Self::Supplier),
            "dem" => Some(Self::DemolitionReport),
            "dmr" => Some(Self::DemolitionRequest),
            "evc" => Some(Self::EvictionReport),
            "scr" => Some(Self::ScrollCompletion),
            _ => None,
        }
    }

    pub fn from_table_name(name: &str) -> Option<Self> {
        match name {
            "recruitment"       => Some(Self::Recruitment),
            "progress_report"   => Some(Self::ProgressReport),
            "purchase_invoice"  => Some(Self::PurchaseInvoice),
            "mall_shop"         => Some(Self::MallShop),
            "supplier"          => Some(Self::Supplier),
            "demolition_report" => Some(Self::DemolitionReport),
            "demolition_request" => Some(Self::DemolitionRequest),
            "eviction_report"   => Some(Self::EvictionReport),
            "scroll_completion" => Some(Self::ScrollCompletion),
            _ => None,
        }
    }

    /// All form tables in a canonical order, useful for iteration.
    pub fn all() -> &'static [FormTable] {
        &[
            FormTable::Recruitment,
            FormTable::ProgressReport,
            FormTable::PurchaseInvoice,
            FormTable::MallShop,
            FormTable::Supplier,
            FormTable::DemolitionReport,
            FormTable::DemolitionRequest,
            FormTable::EvictionReport,
            FormTable::ScrollCompletion,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FormStatus {
    Pending,
    Approved,
    Denied,
    Hold,
}

impl FormStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending  => "pending",
            Self::Approved => "approved",
            Self::Denied   => "denied",
            Self::Hold     => "hold",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "pending"  => Some(Self::Pending),
            "approved" => Some(Self::Approved),
            "denied"   => Some(Self::Denied),
            "hold"     => Some(Self::Hold),
            _ => None,
        }
    }

    /// Returns `true` for statuses that can still be acted on.
    pub fn is_active(self) -> bool {
        matches!(self, Self::Pending | Self::Hold)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingFormRef {
    pub table: FormTable,
    pub id: i64,
    pub status: FormStatus,
    pub submitted_by: i64,
    pub submitter_display: String,
    pub submitted_at: time::OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserStatCounts {
    pub counts: HashMap<String, i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct LeaderboardRow {
    pub staff_id: i64,
    pub name: String,
    pub points: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ReputationRow {
    pub id: i64,
    pub staff_id: i64,
    pub points: i32,
    pub reason: String,
    pub form_type: String,
    pub form_id: Option<i64>,
    pub created_at: time::OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FullForm {
    pub table: FormTable,
    pub id: i64,
    pub data: serde_json::Value,
}

/// Convenience map for routing form prefixes, built from the canonical `all()` list.
pub fn form_prefix_map() -> HashMap<&'static str, FormTable> {
    FormTable::all()
        .iter()
        .map(|t| (t.prefix(), *t))
        .collect()
}
