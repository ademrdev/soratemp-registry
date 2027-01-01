//! Domain services: pure business rules that span entities or
//! value objects and belong to none of them, one service per
//! file.
//!
//! The example notes slice has no such rule — title/body
//! validation lives in the value objects, the timestamp
//! invariant in the entity — so this module is intentionally
//! empty rather than shipping a forwarding service (KISS/YAGNI).
//! Add a service here when a rule genuinely spans entities
//! (for example a pricing rule over an order and a discount
//! policy): keep it pure and synchronous, take values in and
//! return values or invariant errors, and let use cases call
//! it. Orchestration that needs I/O belongs in use cases, not
//! here; there is deliberately no application `services/` layer
//! either — a use-case struct is the application service until
//! shared orchestration genuinely appears.
