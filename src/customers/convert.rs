//! Convert customer DTOs into domain objects and store state.

use std::path::Path;
use std::str::FromStr;

use crate::domain::{
    Account, AccountId, AccountStatus, CalendarDate, Charge, ChargeId, ChargeStatus, Currency,
    Customer, CustomerId, Dispute, DisputeId, DisputeReason, DisputeStatus, Money, Plan, Profile,
    RefundRequest, RefundRequestId, RefundRequestStatus, Subscription, SubscriptionId,
    SubscriptionStatus,
};
use crate::store::{SimulationState, StoreError};

use super::error::CustomerLoadError;
use super::model::{
    AccountFile, ChargeFile, CustomerFile, DisputeFile, DisputeReasonFile, RefundRequestFile,
    SubscriptionFile,
};

pub struct ConvertedCustomer {
    pub handle: String,
    pub setup: String,
    pub state: SimulationState,
}

pub fn customer_to_state(
    file: CustomerFile,
    path: &Path,
) -> Result<ConvertedCustomer, CustomerLoadError> {
    let effective_date =
        parse_date(&file.effective_date).map_err(|message| CustomerLoadError::Invalid {
            path: path.to_path_buf(),
            message: format!("effective_date: {message}"),
        })?;

    let handle = file.handle.trim().to_string();
    if handle.is_empty() {
        return Err(CustomerLoadError::Invalid {
            path: path.to_path_buf(),
            message: "handle must be nonblank".into(),
        });
    }

    let setup = file.setup.clone();
    let customer = convert_customer(file, path)?;
    let mut state = SimulationState::new(effective_date);
    state
        .insert_customer(customer)
        .map_err(|err| map_store(path, err))?;

    Ok(ConvertedCustomer {
        handle,
        setup,
        state,
    })
}

fn convert_customer(file: CustomerFile, path: &Path) -> Result<Customer, CustomerLoadError> {
    let account = convert_account(file.account, path)?;
    let mut customer = Customer::new(CustomerId::new(file.handle.trim()), account);

    for sub in file.subscriptions {
        customer
            .subscriptions
            .push(convert_subscription(sub, path)?);
    }
    for charge in file.charges {
        customer.charges.push(convert_charge(charge, path)?);
    }
    for refund in file.refund_requests {
        customer
            .refund_requests
            .push(convert_refund(refund, path)?);
    }
    for dispute in file.disputes {
        customer.disputes.push(convert_dispute(dispute, path)?);
    }

    Ok(customer)
}

fn convert_account(file: AccountFile, path: &Path) -> Result<Account, CustomerLoadError> {
    let profile = Profile::try_new(file.profile.display_name, file.profile.email).map_err(|err| {
        CustomerLoadError::Invalid {
            path: path.to_path_buf(),
            message: format!("profile: {err}"),
        }
    })?;

    let status = match file.status.to_ascii_lowercase().as_str() {
        "active" => AccountStatus::Active,
        "locked" => AccountStatus::Locked,
        other => {
            return Err(CustomerLoadError::Invalid {
                path: path.to_path_buf(),
                message: format!("unknown account status '{other}'"),
            });
        }
    };

    Ok(Account {
        id: AccountId::new(file.id),
        status,
        profile,
        identity_verified: file.identity_verified,
    })
}

fn convert_subscription(
    file: SubscriptionFile,
    path: &Path,
) -> Result<Subscription, CustomerLoadError> {
    let plan = Plan::from_str(&file.plan).map_err(|_| CustomerLoadError::Invalid {
        path: path.to_path_buf(),
        message: format!("unsupported plan '{}'", file.plan),
    })?;
    let status = match file.status.to_ascii_lowercase().as_str() {
        "active" => SubscriptionStatus::Active,
        "suspended" => SubscriptionStatus::Suspended,
        "cancelled" | "canceled" => SubscriptionStatus::Cancelled,
        other => {
            return Err(CustomerLoadError::Invalid {
                path: path.to_path_buf(),
                message: format!("unknown subscription status '{other}'"),
            });
        }
    };

    Ok(Subscription {
        id: SubscriptionId::new(file.id),
        plan,
        status,
    })
}

fn convert_charge(file: ChargeFile, path: &Path) -> Result<Charge, CustomerLoadError> {
    let currency = match file.currency.to_ascii_uppercase().as_str() {
        "USD" => Currency::Usd,
        other => {
            return Err(CustomerLoadError::Invalid {
                path: path.to_path_buf(),
                message: format!("unsupported currency '{other}'"),
            });
        }
    };
    let charge_date = parse_date(&file.charge_date).map_err(|message| CustomerLoadError::Invalid {
        path: path.to_path_buf(),
        message: format!("charge_date: {message}"),
    })?;
    let status = match file.status.to_ascii_lowercase().as_str() {
        "settled" => ChargeStatus::Settled,
        "refunded" => ChargeStatus::Refunded,
        other => {
            return Err(CustomerLoadError::Invalid {
                path: path.to_path_buf(),
                message: format!("unknown charge status '{other}'"),
            });
        }
    };

    Ok(Charge {
        id: ChargeId::new(file.id),
        amount: Money::new(file.amount_cents, currency),
        charge_date,
        description: file.description,
        billing_period: file.billing_period,
        status,
    })
}

fn convert_refund(file: RefundRequestFile, path: &Path) -> Result<RefundRequest, CustomerLoadError> {
    let status = match file.status.to_ascii_lowercase().as_str() {
        "requested" => RefundRequestStatus::Requested,
        "approved" => RefundRequestStatus::Approved,
        "rejected" => RefundRequestStatus::Rejected,
        "completed" => RefundRequestStatus::Completed,
        other => {
            return Err(CustomerLoadError::Invalid {
                path: path.to_path_buf(),
                message: format!("unknown refund status '{other}'"),
            });
        }
    };

    Ok(RefundRequest {
        id: RefundRequestId::new(file.id),
        charge_id: ChargeId::new(file.charge_id),
        status,
        outcome_reason: file.outcome_reason,
        authorized_by_dispute: file.authorized_by_dispute,
    })
}

fn convert_dispute(file: DisputeFile, path: &Path) -> Result<Dispute, CustomerLoadError> {
    let status = match file.status.to_ascii_lowercase().as_str() {
        "submitted" => DisputeStatus::Submitted,
        "under_review" | "under-review" => DisputeStatus::UnderReview,
        "approved" => DisputeStatus::Approved,
        "rejected" => DisputeStatus::Rejected,
        "resolved" => DisputeStatus::Resolved,
        other => {
            return Err(CustomerLoadError::Invalid {
                path: path.to_path_buf(),
                message: format!("unknown dispute status '{other}'"),
            });
        }
    };

    let reason = match file.reason {
        DisputeReasonFile::DuplicateCharge => DisputeReason::DuplicateCharge,
        DisputeReasonFile::Other(detail) => DisputeReason::Other(detail),
    };

    Ok(Dispute {
        id: DisputeId::new(file.id),
        charge_id: ChargeId::new(file.charge_id),
        reason,
        status,
        reviewer_finding: file.reviewer_finding,
        outcome_reason: file.outcome_reason,
    })
}

fn parse_date(value: &str) -> Result<CalendarDate, String> {
    let parts: Vec<_> = value.split('-').collect();
    if parts.len() != 3 {
        return Err(format!("expected YYYY-MM-DD, got '{value}'"));
    }
    let year: i32 = parts[0]
        .parse()
        .map_err(|_| format!("bad year in '{value}'"))?;
    let month: u8 = parts[1]
        .parse()
        .map_err(|_| format!("bad month in '{value}'"))?;
    let day: u8 = parts[2]
        .parse()
        .map_err(|_| format!("bad day in '{value}'"))?;
    CalendarDate::try_new(year, month, day).map_err(|err| err.to_string())
}

fn map_store(path: &Path, err: StoreError) -> CustomerLoadError {
    CustomerLoadError::Invalid {
        path: path.to_path_buf(),
        message: err.to_string(),
    }
}
