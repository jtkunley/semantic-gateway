//! Static hierarchical command tree.

use super::command::{
    AccountCmd, BillingCmd, Command, SupportCmd, SupportDisputeCmd, SupportRefundCmd,
    SupportSubscriptionCmd, SubscriptionCmd,
};
use super::node::NavNode;

pub static ROOT: NavNode = NavNode {
    name: "",
    summary: "Semantic Gateway",
    children: &[BILLING, SUBSCRIPTION, ACCOUNT, SUPPORT],
    leaf: None,
};

static BILLING: NavNode = NavNode {
    name: "billing",
    summary: "Billing capabilities",
    children: &[
        NavNode {
            name: "view",
            summary: "BIL-VIEW — view charges",
            children: &[],
            leaf: Some(|| Command::Billing(BillingCmd::View)),
        },
        NavNode {
            name: "dispute",
            summary: "BIL-DISPUTE — dispute a charge",
            children: &[],
            leaf: Some(|| Command::Billing(BillingCmd::Dispute)),
        },
        NavNode {
            name: "refund",
            summary: "BIL-REFUND — request a refund",
            children: &[],
            leaf: Some(|| Command::Billing(BillingCmd::Refund)),
        },
    ],
    leaf: None,
};

static SUBSCRIPTION: NavNode = NavNode {
    name: "subscription",
    summary: "Subscription capabilities",
    children: &[
        NavNode {
            name: "activate",
            summary: "SUB-ACTIVATE — activate a subscription",
            children: &[],
            leaf: Some(|| Command::Subscription(SubscriptionCmd::Activate)),
        },
        NavNode {
            name: "change",
            summary: "SUB-CHANGE — change plan",
            children: &[],
            leaf: Some(|| Command::Subscription(SubscriptionCmd::Change)),
        },
        NavNode {
            name: "cancel",
            summary: "SUB-CANCEL — cancel subscription",
            children: &[],
            leaf: Some(|| Command::Subscription(SubscriptionCmd::Cancel)),
        },
    ],
    leaf: None,
};

static ACCOUNT: NavNode = NavNode {
    name: "account",
    summary: "Account capabilities",
    children: &[
        NavNode {
            name: "update",
            summary: "ACC-UPDATE — update profile",
            children: &[],
            leaf: Some(|| Command::Account(AccountCmd::Update)),
        },
        NavNode {
            name: "lock",
            summary: "ACC-LOCK — lock account",
            children: &[],
            leaf: Some(|| Command::Account(AccountCmd::Lock)),
        },
        NavNode {
            name: "restore",
            summary: "ACC-RESTORE — restore access",
            children: &[],
            leaf: Some(|| Command::Account(AccountCmd::Restore)),
        },
    ],
    leaf: None,
};

static SUPPORT: NavNode = NavNode {
    name: "support",
    summary: "Supporting business activities",
    children: &[SUPPORT_DISPUTE, SUPPORT_REFUND, SUPPORT_SUBSCRIPTION],
    leaf: None,
};

static SUPPORT_DISPUTE: NavNode = NavNode {
    name: "dispute",
    summary: "Dispute lifecycle support",
    children: &[
        NavNode {
            name: "begin-review",
            summary: "Begin dispute review",
            children: &[],
            leaf: Some(|| Command::Support(SupportCmd::Dispute(SupportDisputeCmd::BeginReview))),
        },
        NavNode {
            name: "approve",
            summary: "Approve dispute",
            children: &[],
            leaf: Some(|| Command::Support(SupportCmd::Dispute(SupportDisputeCmd::Approve))),
        },
        NavNode {
            name: "reject",
            summary: "Reject dispute",
            children: &[],
            leaf: Some(|| Command::Support(SupportCmd::Dispute(SupportDisputeCmd::Reject))),
        },
        NavNode {
            name: "resolve",
            summary: "Resolve approved dispute",
            children: &[],
            leaf: Some(|| Command::Support(SupportCmd::Dispute(SupportDisputeCmd::Resolve))),
        },
    ],
    leaf: None,
};

static SUPPORT_REFUND: NavNode = NavNode {
    name: "refund",
    summary: "Refund lifecycle support",
    children: &[
        NavNode {
            name: "assess",
            summary: "Assess refund request",
            children: &[],
            leaf: Some(|| Command::Support(SupportCmd::Refund(SupportRefundCmd::Assess))),
        },
        NavNode {
            name: "complete",
            summary: "Complete simulated refund",
            children: &[],
            leaf: Some(|| Command::Support(SupportCmd::Refund(SupportRefundCmd::Complete))),
        },
    ],
    leaf: None,
};

static SUPPORT_SUBSCRIPTION: NavNode = NavNode {
    name: "subscription",
    summary: "Subscription lifecycle support",
    children: &[
        NavNode {
            name: "suspend",
            summary: "Suspend subscription",
            children: &[],
            leaf: Some(|| {
                Command::Support(SupportCmd::Subscription(SupportSubscriptionCmd::Suspend))
            }),
        },
        NavNode {
            name: "restore",
            summary: "Restore suspended subscription",
            children: &[],
            leaf: Some(|| {
                Command::Support(SupportCmd::Subscription(SupportSubscriptionCmd::Restore))
            }),
        },
    ],
    leaf: None,
};
