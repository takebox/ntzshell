//! Re-exports signature-aware named flag helpers from `ntz-protocol`.
//!
//! Kept as a thin module so existing `crate::named_flags::…` call sites stay stable.

pub use ntz_protocol::engine::named_flags::*;
