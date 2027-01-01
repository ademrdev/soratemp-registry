//! Domain services: pure business rules that span entities or
//! value objects and belong to none of them, one service per
//! file.
//!
//! Empty until a rule genuinely spans entities; do not ship a
//! forwarding service (KISS/YAGNI). Add a service here when a rule genuinely spans entities
//! (for example a pricing rule over an order and a discount
//! policy): keep it pure and synchronous, take values in and
//! return values or invariant errors, and let use cases call
//! it. Orchestration that needs I/O belongs in use cases, not
//! here; there is deliberately no application `services/` layer
//! either — a use-case struct is the application service until
//! shared orchestration genuinely appears.
