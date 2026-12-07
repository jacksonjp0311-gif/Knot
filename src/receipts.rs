//! Evidence receipts for invariant updates.
//!
//! Labels: Exact (pure math primitives), Observed (synthetic fault behavior),
//! Open (production claims until measured).

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimLabel {
    Exact,
    Observed,
    Open,
}

impl fmt::Display for ClaimLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClaimLabel::Exact => write!(f, "Exact"),
            ClaimLabel::Observed => write!(f, "Observed"),
            ClaimLabel::Open => write!(f, "Open"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub label: ClaimLabel,
    pub description: String,
    pub value: i64,
    pub timestamp_ns: u64,
}

impl Receipt {
    pub fn new(label: ClaimLabel, description: impl Into<String>, value: i64) -> Self {
        let timestamp_ns = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        Self {
            label,
            description: description.into(),
            value,
            timestamp_ns,
        }
    }
}
