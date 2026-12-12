//! Commands layer — CLI prompt, navigation tree, and one-shot dispatch.

mod prompt;
pub mod tree;

use clap::{Parser, Subcommand};
use tracing::info;

use crate::services;

use self::tree::{
    AccountCmd, BillingCmd, Command, SupportCmd, SupportDisputeCmd, SupportRefundCmd,
    SupportSubscriptionCmd, SubscriptionCmd,
};

#[derive(Debug, Parser)]
#[command(
    name = "semantic-gateway",
    about = "Semantic Gateway — deterministic business simulation CLI",
    long_about = "Interactive prompt by default. Pass a command path for one-shot execution.\n\n\
Examples:\n  \
  semantic-gateway\n  \
  semantic-gateway billing view\n  \
  semantic-gateway support dispute begin-review"
)]
pub struct Cli {
    #[command(subcommand)]
    command: Option<RootCommand>,
}

#[derive(Debug, Subcommand)]
enum RootCommand {
    /// Start the interactive hierarchical prompt (default)
    Prompt,
    /// Billing capabilities
    Billing {
        #[command(subcommand)]
        action: BillingAction,
    },
    /// Subscription capabilities
    Subscription {
        #[command(subcommand)]
        action: SubscriptionAction,
    },
    /// Account capabilities
    Account {
        #[command(subcommand)]
        action: AccountAction,
    },
    /// Supporting business activities
    Support {
        #[command(subcommand)]
        action: SupportAction,
    },
}

#[derive(Debug, Subcommand)]
enum BillingAction {
    /// BIL-VIEW — view charges
    View,
    /// BIL-DISPUTE — dispute a charge
    Dispute,
    /// BIL-REFUND — request a refund
    Refund,
}

#[derive(Debug, Subcommand)]
enum SubscriptionAction {
    /// SUB-ACTIVATE — activate a subscription
    Activate,
    /// SUB-CHANGE — change plan
    Change,
    /// SUB-CANCEL — cancel subscription
    Cancel,
}

#[derive(Debug, Subcommand)]
enum AccountAction {
    /// ACC-UPDATE — update profile
    Update,
    /// ACC-LOCK — lock account
    Lock,
    /// ACC-RESTORE — restore access
    Restore,
}

#[derive(Debug, Subcommand)]
enum SupportAction {
    Dispute {
        #[command(subcommand)]
        action: SupportDisputeAction,
    },
    Refund {
        #[command(subcommand)]
        action: SupportRefundAction,
    },
    Subscription {
        #[command(subcommand)]
        action: SupportSubscriptionAction,
    },
}

#[derive(Debug, Subcommand)]
enum SupportDisputeAction {
    #[command(name = "begin-review")]
    BeginReview,
    Approve,
    Reject,
    Resolve,
}

#[derive(Debug, Subcommand)]
enum SupportRefundAction {
    Assess,
    Complete,
}

#[derive(Debug, Subcommand)]
enum SupportSubscriptionAction {
    Suspend,
    Restore,
}

/// Parse CLI args and run prompt or one-shot command.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        None | Some(RootCommand::Prompt) => prompt::run(),
        Some(other) => {
            let command = map_root(other);
            info!(event = "oneshot", "dispatching one-shot command");
            services::dispatch(command);
            Ok(())
        }
    }
}

fn map_root(cmd: RootCommand) -> Command {
    match cmd {
        RootCommand::Prompt => unreachable!("prompt handled above"),
        RootCommand::Billing { action } => Command::Billing(match action {
            BillingAction::View => BillingCmd::View,
            BillingAction::Dispute => BillingCmd::Dispute,
            BillingAction::Refund => BillingCmd::Refund,
        }),
        RootCommand::Subscription { action } => Command::Subscription(match action {
            SubscriptionAction::Activate => SubscriptionCmd::Activate,
            SubscriptionAction::Change => SubscriptionCmd::Change,
            SubscriptionAction::Cancel => SubscriptionCmd::Cancel,
        }),
        RootCommand::Account { action } => Command::Account(match action {
            AccountAction::Update => AccountCmd::Update,
            AccountAction::Lock => AccountCmd::Lock,
            AccountAction::Restore => AccountCmd::Restore,
        }),
        RootCommand::Support { action } => Command::Support(match action {
            SupportAction::Dispute { action } => SupportCmd::Dispute(match action {
                SupportDisputeAction::BeginReview => SupportDisputeCmd::BeginReview,
                SupportDisputeAction::Approve => SupportDisputeCmd::Approve,
                SupportDisputeAction::Reject => SupportDisputeCmd::Reject,
                SupportDisputeAction::Resolve => SupportDisputeCmd::Resolve,
            }),
            SupportAction::Refund { action } => SupportCmd::Refund(match action {
                SupportRefundAction::Assess => SupportRefundCmd::Assess,
                SupportRefundAction::Complete => SupportRefundCmd::Complete,
            }),
            SupportAction::Subscription { action } => SupportCmd::Subscription(match action {
                SupportSubscriptionAction::Suspend => SupportSubscriptionCmd::Suspend,
                SupportSubscriptionAction::Restore => SupportSubscriptionCmd::Restore,
            }),
        }),
    }
}
