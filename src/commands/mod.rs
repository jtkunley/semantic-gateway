//! Commands layer — CLI prompt, navigation tree, and one-shot dispatch.

mod prompt;
pub mod tree;

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use tracing::info;

use crate::customers::load_customer;
use crate::domain::CustomerId;
use crate::services::{self, Session};

use self::tree::{
    AccountCmd, BillingCmd, Command, SupportCmd, SupportDisputeCmd, SupportRefundCmd,
    SupportSubscriptionCmd, SubscriptionCmd,
};

#[derive(Debug, Parser)]
#[command(
    name = "semantic-gateway",
    about = "Semantic Gateway — deterministic business simulation CLI",
    long_about = "Load a canned customer by handle, then open the prompt or run a command.\n\n\
Examples:\n  \
  ./scripts/run jordan\n  \
  ./scripts/run sam billing view\n  \
  cargo run -- --customer jordan\n  \
  cargo run -- --customer sam billing view"
)]
pub struct Cli {
    /// Customer handle (`data/customers/{handle}.json`)
    #[arg(short = 'c', long = "customer", default_value = "alex", value_name = "HANDLE")]
    customer: String,

    /// Directory containing canned customer JSON files
    #[arg(long, default_value = "data/customers")]
    data_dir: PathBuf,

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
    Update {
        /// New display name
        #[arg(long)]
        name: Option<String>,
        /// New contact email
        #[arg(long)]
        email: Option<String>,
    },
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

/// Parse CLI args, load canned customer, and run prompt or one-shot command.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let mut loaded = load_customer(&cli.data_dir, &cli.customer)?;
    match cli.command {
        None | Some(RootCommand::Prompt) => prompt::run(loaded),
        Some(other) => {
            let (command, arg_storage) = map_root(other);
            let args: Vec<&str> = arg_storage.iter().map(String::as_str).collect();
            info!(
                event = "oneshot",
                customer = %loaded.handle,
                setup = %loaded.setup,
                "dispatching one-shot command"
            );
            let mut session = Session::new(
                CustomerId::new(loaded.handle.clone()),
                &mut loaded.state,
            );
            let outcome = services::dispatch(&mut session, command, &args);
            services::print_outcome(&outcome);
            Ok(())
        }
    }
}

fn map_root(cmd: RootCommand) -> (Command, Vec<String>) {
    match cmd {
        RootCommand::Prompt => unreachable!("prompt handled above"),
        RootCommand::Billing { action } => (
            Command::Billing(match action {
                BillingAction::View => BillingCmd::View,
                BillingAction::Dispute => BillingCmd::Dispute,
                BillingAction::Refund => BillingCmd::Refund,
            }),
            Vec::new(),
        ),
        RootCommand::Subscription { action } => (
            Command::Subscription(match action {
                SubscriptionAction::Activate => SubscriptionCmd::Activate,
                SubscriptionAction::Change => SubscriptionCmd::Change,
                SubscriptionAction::Cancel => SubscriptionCmd::Cancel,
            }),
            Vec::new(),
        ),
        RootCommand::Account { action } => match action {
            AccountAction::Update { name, email } => {
                let mut args = Vec::new();
                if let Some(name) = name {
                    args.push("name".into());
                    args.push(name);
                } else if let Some(email) = email {
                    args.push("email".into());
                    args.push(email);
                }
                (Command::Account(AccountCmd::Update), args)
            }
            AccountAction::Lock => (Command::Account(AccountCmd::Lock), Vec::new()),
            AccountAction::Restore => (Command::Account(AccountCmd::Restore), Vec::new()),
        },
        RootCommand::Support { action } => (
            Command::Support(match action {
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
            Vec::new(),
        ),
    }
}
