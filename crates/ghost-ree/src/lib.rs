//! Optional, trusted-local REA-backed reverse engineering adapter.
mod coverage;
mod evidence;
pub mod factory;
pub mod handoff;
pub mod parity;
mod provider;
pub mod reconstruction;
mod scope;
pub mod streaming;
mod workflows;
pub use evidence::{summarize, Report};
pub use provider::{inspect, Config, Request};
