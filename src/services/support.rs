//! Supporting activity services (empty — log only).

use tracing::info;

pub fn dispute_begin_review() {
    info!(
        activity = "dispute.begin-review",
        service = "support.dispute.begin_review",
        "service invoked (empty)"
    );
}

pub fn dispute_approve() {
    info!(
        activity = "dispute.approve",
        service = "support.dispute.approve",
        "service invoked (empty)"
    );
}

pub fn dispute_reject() {
    info!(
        activity = "dispute.reject",
        service = "support.dispute.reject",
        "service invoked (empty)"
    );
}

pub fn dispute_resolve() {
    info!(
        activity = "dispute.resolve",
        service = "support.dispute.resolve",
        "service invoked (empty)"
    );
}

pub fn refund_assess() {
    info!(
        activity = "refund.assess",
        service = "support.refund.assess",
        "service invoked (empty)"
    );
}

pub fn refund_complete() {
    info!(
        activity = "refund.complete",
        service = "support.refund.complete",
        "service invoked (empty)"
    );
}

pub fn subscription_suspend() {
    info!(
        activity = "subscription.suspend",
        service = "support.subscription.suspend",
        "service invoked (empty)"
    );
}

pub fn subscription_restore() {
    info!(
        activity = "subscription.restore",
        service = "support.subscription.restore",
        "service invoked (empty)"
    );
}
