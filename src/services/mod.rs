//! Business services — one handler file per operation, grouped by domain.

pub mod account;
pub mod billing;
pub mod outcome_print;
pub mod session;
pub mod subscription;
pub mod support;

use crate::commands::tree::{
    AccountCmd, BillingCmd, Command, SupportCmd, SupportDisputeCmd, SupportRefundCmd,
    SupportSubscriptionCmd, SubscriptionCmd,
};
use crate::domain::Outcome;

pub use outcome_print::print_outcome;
pub use session::Session;

/// Route a resolved command to the matching service handler.
pub fn dispatch(session: &mut session::Session<'_>, command: Command, args: &[&str]) -> Outcome {
    match command {
        Command::Billing(cmd) => match cmd {
            BillingCmd::View => billing::view::run(session),
            BillingCmd::Dispute => billing::dispute::run(session),
            BillingCmd::Refund => billing::refund::run(session),
        },
        Command::Subscription(cmd) => match cmd {
            SubscriptionCmd::Activate => subscription::activate::run(session),
            SubscriptionCmd::Change => subscription::change::run(session),
            SubscriptionCmd::Cancel => subscription::cancel::run(session),
        },
        Command::Account(cmd) => match cmd {
            AccountCmd::Update => account::update::run(session, args),
            AccountCmd::Lock => account::lock::run(session),
            AccountCmd::Restore => account::restore::run(session),
        },
        Command::Support(cmd) => match cmd {
            SupportCmd::Dispute(d) => match d {
                SupportDisputeCmd::BeginReview => support::dispute::begin_review::run(session),
                SupportDisputeCmd::Approve => support::dispute::approve::run(session),
                SupportDisputeCmd::Reject => support::dispute::reject::run(session),
                SupportDisputeCmd::Resolve => support::dispute::resolve::run(session),
            },
            SupportCmd::Refund(r) => match r {
                SupportRefundCmd::Assess => support::refund::assess::run(session),
                SupportRefundCmd::Complete => support::refund::complete::run(session),
            },
            SupportCmd::Subscription(s) => match s {
                SupportSubscriptionCmd::Suspend => support::subscription::suspend::run(session),
                SupportSubscriptionCmd::Restore => support::subscription::restore::run(session),
            },
        },
    }
}
