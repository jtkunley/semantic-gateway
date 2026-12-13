//! Print operational outcomes to the console.

use crate::domain::Outcome;

pub fn print_outcome(outcome: &Outcome) {
    match outcome {
        Outcome::Success { message, .. } => {
            println!("{message}");
        }
        Outcome::NoChange { message } => {
            println!("no change: {message}");
        }
        Outcome::Rejected { rules, message } => {
            println!("rejected ({})", rules.join(", "));
            println!("{message}");
        }
        Outcome::Clarification { message } => {
            println!("clarification: {message}");
        }
        Outcome::NotFound { message } => {
            println!("not found: {message}");
        }
        Outcome::ConfirmationRequired { message } => {
            println!("confirmation required: {message}");
        }
        Outcome::Pending { message } => {
            println!("pending: {message}");
        }
    }
}
