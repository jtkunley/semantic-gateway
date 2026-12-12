//! Serde DTOs for scenario JSON files (data only — no policy).

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ScenarioFile {
    pub id: String,
    #[serde(default)]
    pub description: Option<String>,
    pub effective_date: String,
    pub customers: Vec<CustomerFile>,
}

#[derive(Debug, Deserialize)]
pub struct CustomerFile {
    pub id: String,
    pub account: AccountFile,
    #[serde(default)]
    pub subscriptions: Vec<SubscriptionFile>,
    #[serde(default)]
    pub charges: Vec<ChargeFile>,
    #[serde(default)]
    pub refund_requests: Vec<RefundRequestFile>,
    #[serde(default)]
    pub disputes: Vec<DisputeFile>,
}

#[derive(Debug, Deserialize)]
pub struct AccountFile {
    pub id: String,
    pub status: String,
    #[serde(default)]
    pub identity_verified: bool,
    pub profile: ProfileFile,
}

#[derive(Debug, Deserialize)]
pub struct ProfileFile {
    pub display_name: String,
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct SubscriptionFile {
    pub id: String,
    pub plan: String,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct ChargeFile {
    pub id: String,
    pub amount_cents: u64,
    pub currency: String,
    pub charge_date: String,
    pub description: String,
    #[serde(default)]
    pub billing_period: Option<String>,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct RefundRequestFile {
    pub id: String,
    pub charge_id: String,
    pub status: String,
    #[serde(default)]
    pub outcome_reason: Option<String>,
    #[serde(default)]
    pub authorized_by_dispute: bool,
}

#[derive(Debug, Deserialize)]
pub struct DisputeFile {
    pub id: String,
    pub charge_id: String,
    pub reason: DisputeReasonFile,
    pub status: String,
    #[serde(default)]
    pub reviewer_finding: Option<String>,
    #[serde(default)]
    pub outcome_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", content = "detail")]
pub enum DisputeReasonFile {
    #[serde(rename = "duplicate_charge")]
    DuplicateCharge,
    #[serde(rename = "other")]
    Other(String),
}
