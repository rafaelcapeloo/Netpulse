// src/lib.rs — Public library API for netpulse

pub mod config;
pub mod error;
pub mod export;
pub mod probers;
pub mod state;
pub mod stats;
pub mod trace;
pub mod tui;

pub use error::NetPulseError;
pub use probers::{ProbeResult, Prober};
pub use state::AppState;
pub use stats::engine::StatsSnapshot;
