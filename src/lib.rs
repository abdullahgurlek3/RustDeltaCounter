//! High-performance, low-network distributed G-Counter using Delta-State CRDTs.

use std::sync::OnceLock;

pub fn debug_enabled() -> bool {
    static DEBUG: OnceLock<bool> = OnceLock::new();
    *DEBUG.get_or_init(|| std::env::var("DEBUG").is_ok_and(|v| v == "1" || v == "true"))
}

#[macro_export]
macro_rules! dlog {
    ($($arg:tt)*) => { if $crate::debug_enabled() { eprintln!($($arg)*); } };
}

pub mod codec;
pub mod driver;
pub mod gcounter;
pub mod local;
pub mod multikey;
pub mod node;
pub mod pncounter;
pub mod server;
pub mod snapshot;
pub mod udp_driver;
