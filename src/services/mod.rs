//! Business services — one handler file per operation, grouped by domain.

pub mod account;
pub mod billing;
pub mod subscription;
pub mod support;

use crate::commands::tree::{
    AccountCmd, BillingCmd, Command, SupportCmd, SupportDisputeCmd, SupportRefundCmd,
    SupportSubscriptionCmd, SubscriptionCmd,
};

/// Route a resolved command to the matching service handler.
pub fn dispatch(command: Command) {
    match command {
        Command::Billing(cmd) => match cmd {
            BillingCmd::View => billing::view::run(),
            BillingCmd::Dispute => billing::dispute::run(),
            BillingCmd::Refund => billing::refund::run(),
        },
        Command::Subscription(cmd) => match cmd {
            SubscriptionCmd::Activate => subscription::activate::run(),
            SubscriptionCmd::Change => subscription::change::run(),
            SubscriptionCmd::Cancel => subscription::cancel::run(),
        },
        Command::Account(cmd) => match cmd {
            AccountCmd::Update => account::update::run(),
            AccountCmd::Lock => account::lock::run(),
            AccountCmd::Restore => account::restore::run(),
        },
        Command::Support(cmd) => match cmd {
            SupportCmd::Dispute(d) => match d {
                SupportDisputeCmd::BeginReview => support::dispute::begin_review::run(),
                SupportDisputeCmd::Approve => support::dispute::approve::run(),
                SupportDisputeCmd::Reject => support::dispute::reject::run(),
                SupportDisputeCmd::Resolve => support::dispute::resolve::run(),
            },
            SupportCmd::Refund(r) => match r {
                SupportRefundCmd::Assess => support::refund::assess::run(),
                SupportRefundCmd::Complete => support::refund::complete::run(),
            },
            SupportCmd::Subscription(s) => match s {
                SupportSubscriptionCmd::Suspend => support::subscription::suspend::run(),
                SupportSubscriptionCmd::Restore => support::subscription::restore::run(),
            },
        },
    }
}
