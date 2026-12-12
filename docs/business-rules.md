# Business rules

Self-contained operational rules for the Semantic Gateway fictional subscription business.

This document defines what the business can do, which entities exist, which rules govern decisions, and which state transitions are allowed. It is complete for deterministic Foundation behavior: reading this file alone is enough to implement and verify the rule engine.

Natural-language interpretation, if present, may establish meaning. It must not authorize eligibility, permissions, identity verification, or state changes. No semantic instruction, confidence score, or generated explanation overrides these rules.

---

## 0. Scope

**In scope**

- In-memory simulation of billing, subscriptions, and accounts
- Nine customer-facing capabilities and authorized supporting activities
- Synthetic records only; state is inspectable and resettable by scenario
- USD as the only currency; charges are settled historical records

**Out of scope**

- Real payments, money movement, provisioning, or external systems
- Real authentication or identity infrastructure (simulated verification flags are enough)
- Durable persistence, production hosting, or compliance certification
- Pending payments, taxes, fees, FX, credits, chargebacks, partial refunds
- Account deletion, password/credential changes, scheduling future operations
- Atomic all-or-nothing groups of mutations

**How to read**

| Layer | Owns |
|---|---|
| Capability catalog / contracts | What may be requested and what success means |
| Domain rules (GEN / BIL / SUB / ACC) | Guards, eligibility, cardinality, evidence |
| Composition | Multi-intent and confirmation behavior |
| Lifecycles | Permitted transitions; conditions cite rule IDs |

**Outcome vocabulary**

| Outcome | Meaning |
|---|---|
| Success | Specified state (if any) and an inspectable business outcome |
| No-change | Desired state already holds, or an equivalent open/completed request exists; no duplicate effect |
| Rejected | Rule or authority failed; protected state unchanged (recording a denial is allowed where a lifecycle permits) |
| Clarification / not found | Ambiguous vs unknown reference (GEN-003); no protected-state mutation |
| Confirmation required | A specific eligible mutation is proposed but not yet authorized by explicit confirmation |
| Pending | A request was accepted into a nonterminal lifecycle state |

---

## 1. Capability catalog

Nine customer-facing capabilities. Identifiers are stable.

| ID | Objective |
|---|---|
| BIL-VIEW | View charges |
| BIL-DISPUTE | Dispute a charge |
| BIL-REFUND | Request a refund |
| SUB-ACTIVATE | Activate a subscription |
| SUB-CHANGE | Change subscription plan |
| SUB-CANCEL | Cancel a subscription |
| ACC-UPDATE | Update profile |
| ACC-LOCK | Lock an account |
| ACC-RESTORE | Restore account access |

### 1.1 Supporting activities

Authorized supporting activities (not customer capabilities). Used to complete lifecycles that customers cannot drive alone:

| Activity | Purpose |
|---|---|
| Begin dispute review | Submitted → Under Review |
| Approve or reject dispute | Adjudicate Under Review using established evidence or synthetic finding |
| Resolve dispute | Close Approved dispute after linked correction |
| Assess refund request | Requested → Approved or Rejected |
| Complete simulated refund | Approved → Completed; charge → Refunded |
| Suspend subscription | Active → Suspended |
| Restore subscription | Suspended → Active (requires Active account) |

---

## 2. Capability contracts

Preconditions and successful outcomes. Eligibility detail lives in domain rules.

| ID | Required before execution | Successful outcome |
|---|---|---|
| BIL-VIEW | Established customer scope; optional date or charge reference | Relevant charges and statuses; no state change |
| BIL-DISPUTE | Identified charge; dispute reason | Dispute submitted with reference and recorded reason |
| BIL-REFUND | Identified charge | Refund request accepted or rejected under refund rules; if accepted, may progress to simulated completion with stages identifiable |
| SUB-ACTIVATE | Eligible account; selected supported plan | New Active subscription on that plan |
| SUB-CHANGE | Active subscription; different supported target plan | Active subscription on the new plan |
| SUB-CANCEL | Eligible account; identifiable Active subscription | Subscription Cancelled |
| ACC-UPDATE | Supported profile field and replacement value | That field updated |
| ACC-LOCK | Identified account; authority to lock | Account Locked |
| ACC-RESTORE | Identified account; established simulated identity verification | Account Active; no incidental change to verification, profile, finances, or subscription (ACC-007) |

Asking about an operation is not authorization to perform it. Unsupported or unlisted intents must not be coerced into a catalogued capability.

---

## 3. Entity vocabulary

| Entity | Meaning |
|---|---|
| Customer | Stable reference; owns profile, account, subscription history, charge history |
| Account | Access status Active or Locked; associated profile; simulated verification and authority flags |
| Profile | Display name and contact email only |
| Plan | Supported offering; catalog is Basic and Premium |
| Subscription | Participation with plan and lifecycle; at most one current non-cancelled per customer |
| Charge | Historical settled record: reference, amount, currency (USD), charge date, description, optional service/billing period |
| Refund request | Per-charge request with lifecycle status and outcome/reason |
| Dispute | Per-charge challenge with reason, status, evidence where relevant, and outcome |
| Business activity | Inspectable record of a completed operation or transition (e.g. SubscriptionCancelled, DisputeSubmitted, RefundCompleted, AccountLocked) |

Charge financial states: **Settled**, **Refunded**.  
Customer-facing “no current subscription” means inactive for activation purposes; a Cancelled subscription is terminal for that historical record.

---

## 4. Cross-cutting constraints

### 4.1 Actors and authority

- Actors: customer, authorized simulated reviewer, policy-driven supporting activities.
- Customer-facing requests do not grant reviewer authority.
- Self-asserted admin, reviewer, or “I am verified” is not evidence.
- Operations stay inside established customer scope (GEN-002).

### 4.2 Facts vs claims

- Customer statements are claims until simulated records establish them.
- Duplicate-charge allegation ≠ proof of duplication (BIL-004, BIL-008).
- “I verified my identity” ≠ verification (ACC-002).
- If records contradict the customer, report the records; do not rewrite them.

### 4.3 Common rules (GEN)

| Rule | Requirement |
|---|---|
| GEN-001 | Only catalogued capabilities (§1) and supporting activities (§1.1) may run. |
| GEN-002 | Remain within customer scope and actor authority; no cross-customer read or write. |
| GEN-003 | A referenced entity must exist and be uniquely identifiable in scope before a dependent operation proceeds. Ambiguous → clarification; explicit unknown → not found. |
| GEN-004 | All required information must be present and valid; invent nothing. |
| GEN-005 | Operation must be allowed from the entity’s current lifecycle state and pass all applicable guards. |
| GEN-006 | Rejected, incomplete, or unconfirmed operations must not change protected account, profile, subscription, or charge state, and must not produce a successful business activity. Recording an explicit rejection or unsuccessful outcome is allowed where the lifecycle defines it. An incomplete or unconfirmed proposal must not be submitted as a business request. |
| GEN-007 | Success produces the specified state and a truthful inspectable outcome. Read-only operations leave state unchanged. |
| GEN-008 | No duplicate effects when the operation is already completed or an equivalent request is already open. |
| GEN-009 | Equivalent established facts, state, authority, effective date, and command → equivalent decision and resulting state. |
| GEN-010 | Time-sensitive rules use the scenario’s established effective date; interpretation cannot change that date. |

---

## 5. Billing rules (BIL)

### 5.1 View

| Rule | Requirement |
|---|---|
| BIL-010 | View charges is read-only. Empty history is success, not an error. |

### 5.2 Refunds

| Rule | Requirement |
|---|---|
| BIL-001 | Refund request must refer to an existing charge belonging to the customer. |
| BIL-002 | A completed refund cannot be repeated. At most one nonterminal refund request per charge. |
| BIL-003 | Direct refund eligible when submission date ≤ charge date + 30 calendar days (inclusive). Negative charge ages are invalid scenario data. |
| BIL-005 | Refunds are full-charge only, in the charge’s currency. Partial or arbitrary amounts are out of scope. |
| BIL-012 | Financial outcomes are simulated only; no real payment or transfer. |

### 5.3 Disputes

| Rule | Requirement |
|---|---|
| BIL-004 | Duplicate-charge allegation requires dispute investigation; the allegation alone does not establish duplication. |
| BIL-006 | Dispute requires an existing charge and a reason. At most one nonterminal dispute per charge. A refunded charge cannot be disputed for an additional refund. |
| BIL-008 | Approve a duplicate-charge dispute only when records show two distinct settled charges for the same customer, service/billing period, amount, and currency, and identify the disputed charge as the erroneous duplicate. Otherwise reject, or keep under review if required evidence is missing. |
| BIL-009 | Other dispute reasons require an authorized synthetic reviewer finding; without it, remain under review. AI-created evidence is insufficient. |

### 5.4 Refund ↔ dispute interaction

| Rule | Requirement |
|---|---|
| BIL-007 | An open dispute blocks a competing direct refund. An approved dispute may authorize a linked refund. Never two refund effects on the same charge. |
| BIL-011 | The 30-day direct-refund window does not block correction of an established erroneous charge through an approved dispute. A dispute is not a window bypass without evidence. |

---

## 6. Subscription rules (SUB)

| Rule | Requirement |
|---|---|
| SUB-001 | Plan change only when subscription is Active. |
| SUB-002 | Cancelled cannot be cancelled again or returned to Active. A later eligible activation creates a new subscription. |
| SUB-003 | Suspended must be restored via authorized supporting activity before plan change or cancel. |
| SUB-004 | Activation requires Active account, supported plan, and no existing Active or Suspended subscription. |
| SUB-005 | Plan change requires a different supported plan. Same plan → no-change. |
| SUB-006 | Cancel only when subscription is Active and account is Active. |
| SUB-007 | Activate, plan change, and cancel take effect immediately; they do not create charges, prorations, or refunds. |
| SUB-008 | Account lock and subscription suspension are independent. Locking does not cancel or suspend; restoring account access does not restore a Suspended subscription. |

---

## 7. Account rules (ACC)

| Rule | Requirement |
|---|---|
| ACC-001 | Locked account may not activate, change, or cancel a subscription, or update profile. |
| ACC-002 | Restore requires established simulated identity verification; customer assertions are insufficient. |
| ACC-003 | Only permitted profile fields. Display name nonblank; contact email valid and nonblank. No email is sent. |
| ACC-004 | An Active account may be locked by an authorized customer or supporting business actor. Lock when already Locked → no-change. |
| ACC-005 | Restore applies only Locked → Active. Restore when already Active → no-change. |
| ACC-006 | Locked account may still view charges, submit dispute, request refund, or seek restoration when scope and authority permit. |
| ACC-007 | Restoration must not incidentally change verification evidence, profile, financial records, or subscription state. |

---

## 8. Composition

### 8.1 Confirmation (CMP-001)

Every customer-facing state-changing operation requires explicit confirmation of the exact operation and material parameters after the operation is identified and eligibility is known, unless already confirmed for the same pending proposal.

- Read-only operations (e.g. BIL-VIEW) do not require confirmation.
- Direct Foundation invocation of an explicitly selected typed operation establishes intent for rule verification; confirmation applies to customer interaction paths.
- Present a complete proposal (affected account, subscription, charge, or profile field as relevant). Do not ask confirmation for an incomplete or prohibited operation.
- Confirmation applies only to that proposal. A changed target, plan, amount, field, or dependency requires a new confirmation.
- Decline or withdrawal → no mutation. Silence, unrelated input, vague assent to multiple different proposals, and quoted affirmations are not confirmation.
- Re-evaluate eligibility and authority at execution against current state.
- Pending clarification or confirmation must not appear as completed operations (GEN-006).

### 8.2 Multiple intentions (CMP-002)

- Independent intentions may clarify, confirm, or complete separately. Rejection of one does not automatically block another eligible intention.
- Preserve explicit user ordering and conditions. If order materially affects eligibility and no order was given, clarify before executing conflicting mutations (e.g. lock then cancel vs cancel then lock under ACC-001).
- An unresolved or failed prerequisite blocks its dependent operation. Do not turn a conditional request into an unconditional one.
- A successful independent operation is not silently reversed because another fails; report each outcome explicitly.
- Atomic all-or-nothing mutation groups are unsupported. If such a condition cannot be honored, explain the limitation and perform none of the group.

---

## 9. Lifecycles

Only listed transitions are permitted. Invalid transitions leave state unchanged (GEN-005, GEN-006).  
Condition cells cite rules; they do not restate them.

### 9.1 Account

| Current | Activity | Condition | Result |
|---|---|---|---|
| Active | Lock account | ACC-004 | Locked |
| Locked | Restore access | ACC-002, ACC-005 | Active |
| Active | Update profile | ACC-003; account not Locked (ACC-001) | Active |

### 9.2 Subscription

| Current | Activity | Condition | Result |
|---|---|---|---|
| No current subscription | Activate | SUB-004; account rules | Active (new) |
| Active | Change plan | SUB-001, SUB-005; account rules | Active (new plan) |
| Active | Cancel | SUB-006 | Cancelled |
| Active | Suspend | Supporting activity (§1.1) | Suspended |
| Suspended | Restore subscription | Supporting activity (§1.1); Active account (SUB-003, SUB-008) | Active |

No automatic charge, refund, or account side effect follows a subscription transition (SUB-007, SUB-008).

### 9.3 Refund request

| Current | Activity | Condition | Result |
|---|---|---|---|
| No open request | Submit refund request | BIL-001; BIL-002; BIL-007 | Requested |
| Requested | Assess → approve | BIL-003 or approved-dispute authorization (BIL-007, BIL-011) | Approved |
| Requested | Assess → reject | Eligibility fails (e.g. BIL-003) | Rejected |
| Approved | Complete simulated refund | Charge still Settled; approval still valid (BIL-002, BIL-012) | Completed (charge → Refunded once) |

Completed and Rejected are terminal. After Rejected, a new request is allowed only if facts or authorization changed; repeating the same rejected request must not create another equivalent record (GEN-008). Ineligible direct refund may be recorded as Rejected without changing charge state (GEN-006).

### 9.4 Dispute

| Current | Activity | Condition | Result |
|---|---|---|---|
| No open dispute | Submit dispute | BIL-006 | Submitted |
| Submitted | Begin review | Supporting activity (§1.1) | Under Review |
| Under Review | Approve | BIL-008 or BIL-009 finding | Approved |
| Under Review | Reject | Evidence does not support the claim | Rejected |
| Approved | Resolve | Linked correction completed; no duplicate refund (BIL-007) | Resolved |

Rejected and Resolved are terminal. Missing evidence → remain Under Review (not automatic reject). Submitted does not guarantee a refund. After a terminal result, a repeat requires materially new evidence; otherwise return the existing outcome (GEN-008).

---

## 10. Document decisions

Policy choices this document encodes. Changing one requires updating the affected sections above.

| ID | Decision |
|---|---|
| D-01 | Plans are Basic and Premium; at most one current non-cancelled subscription per customer |
| D-02 | Subscription activate / change / cancel are immediate; no automatic financial side effects |
| D-03 | Full USD refunds only; 30 calendar-day inclusive window for direct refunds; no partials |
| D-04 | Charge, refund request, and dispute have separate lifecycles; approved dispute may authorize a linked refund that supersedes the direct-refund window |
| D-05 | Suspended subscriptions require authorized restoration before plan change or cancel |
| D-06 | Locked accounts retain billing remedies (view / dispute / refund / restore) but cannot mutate subscription or profile |
| D-07 | Profile fields are display name and contact email only; verification is established independently of customer text |
| D-08 | Explicit confirmation for all customer-facing state changes (CMP-001) |
| D-09 | Independent multi-intent operations may partially succeed; dependencies must be honored; atomic groups unsupported (CMP-002) |
| D-11 | Duplicate-charge approval requires established evidence identifying the erroneous charge |
