//! What the use cases are written against: one trait per use case
//! (`inbound`), one per concern they need from outside (`outbound`), which
//! `out.rs` implements over the component's `Outbound`, and the types they
//! exchange (`types`).

pub mod inbound;
pub mod outbound;
pub mod types;

pub use inbound::*;
pub use outbound::*;
pub use types::*;
