pub mod adapters;
pub mod campaign;
pub mod compare;
pub mod confirmation_registry;
pub mod contracts;
pub mod error;
pub mod evidence;
pub mod identity;
pub mod pilot;
pub mod ports;
pub mod program;
pub mod state;
pub mod strict_json;

pub use error::{ResearchError, Result};
pub use strict_json::parse_strict;
