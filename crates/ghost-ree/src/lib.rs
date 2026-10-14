//! Optional, trusted-local REA-backed reverse engineering adapter.
mod coverage;
mod evidence;
pub mod factory;
mod provider;
mod scope;
pub use evidence::{summarize, Report};
pub use provider::{inspect, Config, Request};
