//! Supporting activity handlers (empty — log only).

use tracing::info;

pub fn dispute_begin_review() {
    info!(
        activity = "dispute.begin-review",
        command = "support dispute begin-review",
        "handler invoked (empty)"
    );
}

pub fn dispute_approve() {
    info!(
        activity = "dispute.approve",
        command = "support dispute approve",
        "handler invoked (empty)"
    );
}

pub fn dispute_reject() {
    info!(
        activity = "dispute.reject",
        command = "support dispute reject",
        "handler invoked (empty)"
    );
}

pub fn dispute_resolve() {
    info!(
        activity = "dispute.resolve",
        command = "support dispute resolve",
        "handler invoked (empty)"
    );
}

pub fn refund_assess() {
    info!(
        activity = "refund.assess",
        command = "support refund assess",
        "handler invoked (empty)"
    );
}

pub fn refund_complete() {
    info!(
        activity = "refund.complete",
        command = "support refund complete",
        "handler invoked (empty)"
    );
}

pub fn subscription_suspend() {
    info!(
        activity = "subscription.suspend",
        command = "support subscription suspend",
        "handler invoked (empty)"
    );
}

pub fn subscription_restore() {
    info!(
        activity = "subscription.restore",
        command = "support subscription restore",
        "handler invoked (empty)"
    );
}
