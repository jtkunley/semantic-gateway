//! Domain vocabulary and state shapes from `docs/business-rules.md`.
//!
//! No I/O and no eligibility policy beyond structural validation
//! (e.g. profile field shape, calendar date validity).

pub mod account;
pub mod activity;
pub mod actor;
pub mod charge;
pub mod customer;
pub mod date;
pub mod dispute;
pub mod ids;
pub mod money;
pub mod outcome;
pub mod plan;
pub mod profile;
pub mod refund_request;
pub mod subscription;

pub use account::{Account, AccountStatus};
pub use activity::{ActivityKind, BusinessActivity};
pub use actor::Actor;
pub use charge::{Charge, ChargeStatus};
pub use customer::Customer;
pub use date::{CalendarDate, DateError};
pub use dispute::{Dispute, DisputeReason, DisputeStatus};
pub use ids::{
    AccountId, ActivityId, ChargeId, CustomerId, DisputeId, RefundRequestId, SubscriptionId,
};
pub use money::{Currency, Money};
pub use outcome::Outcome;
pub use plan::Plan;
pub use profile::{Profile, ProfileError};
pub use refund_request::{RefundRequest, RefundRequestStatus};
pub use subscription::{Subscription, SubscriptionStatus};
