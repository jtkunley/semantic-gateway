//! Command navigation tree — customer capabilities and supporting activities.

use std::fmt;

/// Path segments from the prompt root (e.g. `["billing"]` or `["support", "dispute"]`).
pub type NavPath = Vec<String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Billing(BillingCmd),
    Subscription(SubscriptionCmd),
    Account(AccountCmd),
    Support(SupportCmd),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BillingCmd {
    View,
    Dispute,
    Refund,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubscriptionCmd {
    Activate,
    Change,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountCmd {
    Update,
    Lock,
    Restore,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupportCmd {
    Dispute(SupportDisputeCmd),
    Refund(SupportRefundCmd),
    Subscription(SupportSubscriptionCmd),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupportDisputeCmd {
    BeginReview,
    Approve,
    Reject,
    Resolve,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupportRefundCmd {
    Assess,
    Complete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupportSubscriptionCmd {
    Suspend,
    Restore,
}

#[derive(Debug, Clone, Copy)]
pub struct NavNode {
    pub name: &'static str,
    pub summary: &'static str,
    pub children: &'static [NavNode],
    pub leaf: Option<fn() -> Command>,
}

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

#[derive(Debug)]
pub enum ResolveError {
    Unknown { at: String, token: String },
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolveError::Unknown { at, token } => {
                write!(f, "unknown command '{token}' at {at}")
            }
        }
    }
}

impl std::error::Error for ResolveError {}

/// Resolve `path` + additional tokens into a node and optional leaf command.
pub fn resolve(path: &[String], tokens: &[&str]) -> Result<(NavPath, Option<Command>), ResolveError> {
    let mut node = &ROOT;
    let mut new_path = path.to_vec();

    for segment in path {
        node = child_named(node, segment).ok_or_else(|| ResolveError::Unknown {
            at: display_path(path),
            token: segment.clone(),
        })?;
    }

    for token in tokens {
        match child_named(node, token) {
            Some(child) => {
                node = child;
                new_path.push((*token).to_string());
            }
            None => {
                return Err(ResolveError::Unknown {
                    at: display_path(&new_path),
                    token: (*token).to_string(),
                });
            }
        }
    }

    if let Some(make) = node.leaf {
        Ok((new_path, Some(make())))
    } else {
        Ok((new_path, None))
    }
}

pub fn child_named<'a>(node: &'a NavNode, name: &str) -> Option<&'a NavNode> {
    node.children.iter().find(|c| c.name == name)
}

pub fn node_at(path: &[String]) -> Result<&'static NavNode, ResolveError> {
    let mut node = &ROOT;
    for (i, segment) in path.iter().enumerate() {
        node = child_named(node, segment).ok_or_else(|| ResolveError::Unknown {
            at: display_path(&path[..=i]),
            token: segment.clone(),
        })?;
    }
    Ok(node)
}

pub fn display_path(path: &[String]) -> String {
    if path.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", path.join("/"))
    }
}

pub fn format_help(path: &[String]) -> String {
    let node = match node_at(path) {
        Ok(n) => n,
        Err(e) => return e.to_string(),
    };

    let mut lines = Vec::new();
    lines.push(format!("Location: {}", display_path(path)));
    if !node.summary.is_empty() {
        lines.push(node.summary.to_string());
    }
    lines.push(String::new());
    lines.push("Navigation:".to_string());
    lines.push("  help                 show commands here".to_string());
    lines.push("  back | ..            go up one level".to_string());
    lines.push("  / | root             go to root".to_string());
    lines.push("  quit | exit          leave the prompt".to_string());
    lines.push(String::new());

    if node.children.is_empty() {
        lines.push("No subcommands.".to_string());
    } else {
        lines.push("Commands:".to_string());
        let width = node
            .children
            .iter()
            .map(|c| c.name.len())
            .max()
            .unwrap_or(0);
        for child in node.children {
            lines.push(format!(
                "  {:width$}  {}",
                child.name,
                child.summary,
                width = width
            ));
        }
    }

    lines.join("\n")
}
