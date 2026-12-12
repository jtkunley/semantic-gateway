//! Business services — domain operations (empty stubs for now).

pub mod account;
pub mod billing;
pub mod subscription;
pub mod support;

use crate::commands::tree::{
    AccountCmd, BillingCmd, Command, SupportCmd, SupportDisputeCmd, SupportRefundCmd,
    SupportSubscriptionCmd, SubscriptionCmd,
};

/// Route a resolved command to the matching service.
pub fn dispatch(command: Command) {
    match command {
        Command::Billing(cmd) => match cmd {
            BillingCmd::View => billing::view(),
            BillingCmd::Dispute => billing::dispute(),
            BillingCmd::Refund => billing::refund(),
        },
        Command::Subscription(cmd) => match cmd {
            SubscriptionCmd::Activate => subscription::activate(),
            SubscriptionCmd::Change => subscription::change(),
            SubscriptionCmd::Cancel => subscription::cancel(),
        },
        Command::Account(cmd) => match cmd {
            AccountCmd::Update => account::update(),
            AccountCmd::Lock => account::lock(),
            AccountCmd::Restore => account::restore(),
        },
        Command::Support(cmd) => match cmd {
            SupportCmd::Dispute(d) => match d {
                SupportDisputeCmd::BeginReview => support::dispute_begin_review(),
                SupportDisputeCmd::Approve => support::dispute_approve(),
                SupportDisputeCmd::Reject => support::dispute_reject(),
                SupportDisputeCmd::Resolve => support::dispute_resolve(),
            },
            SupportCmd::Refund(r) => match r {
                SupportRefundCmd::Assess => support::refund_assess(),
                SupportRefundCmd::Complete => support::refund_complete(),
            },
            SupportCmd::Subscription(s) => match s {
                SupportSubscriptionCmd::Suspend => support::subscription_suspend(),
                SupportSubscriptionCmd::Restore => support::subscription_restore(),
            },
        },
    }
}
