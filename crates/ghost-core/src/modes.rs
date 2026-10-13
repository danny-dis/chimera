// modes.rs - Operational modes (M0-M5)

use serde::{Deserialize, Serialize};
use std::fmt;

/// Ghost Factory operational modes
///
/// Each mode represents a distinct way the factory can operate,
/// from interactive building to fully autonomous improvement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum OperationalMode {
    /// M0: Interactive build with human approval at each step
    Build,
    /// M1: Translate code between languages/frameworks
    Translate,
    /// M2: Reverse-engineer and document existing codebases
    Reverse,
    /// M3: Fork and modify existing repositories
    Fork,
    /// M4: Contribute back to upstream projects
    Contribute,
    /// M5: Autonomous improvement and maintenance
    Improve,
}

impl std::fmt::Display for OperationalMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OperationalMode::Build => write!(f, "build"),
            OperationalMode::Translate => write!(f, "translate"),
            OperationalMode::Reverse => write!(f, "reverse"),
            OperationalMode::Fork => write!(f, "fork"),
            OperationalMode::Contribute => write!(f, "contribute"),
            OperationalMode::Improve => write!(f, "improve"),
        }
    }
}

impl std::str::FromStr for OperationalMode {
    type Err = crate::error::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "build" | "m0" => Ok(OperationalMode::Build),
            "translate" | "m1" => Ok(OperationalMode::Translate),
            "reverse" | "m2" => Ok(OperationalMode::Reverse),
            "fork" | "m3" => Ok(OperationalMode::Fork),
            "contribute" | "m4" => Ok(OperationalMode::Contribute),
            "improve" | "m5" => Ok(OperationalMode::Improve),
            _ => Err(crate::error::Error::Validation(format!(
                "Unknown operational mode: {}",
                s
            ))),
        }
    }
}

impl OperationalMode {
    /// Get the mode number (M0-M5)
    pub fn mode_number(&self) -> u8 {
        match self {
            OperationalMode::Build => 0,
            OperationalMode::Translate => 1,
            OperationalMode::Reverse => 2,
            OperationalMode::Fork => 3,
            OperationalMode::Contribute => 4,
            OperationalMode::Improve => 5,
        }
    }

    /// Check if the mode requires human approval
    pub fn requires_approval(&self) -> bool {
        matches!(self, OperationalMode::Build)
    }

    /// Check if the mode is fully autonomous
    pub fn is_autonomous(&self) -> bool {
        matches!(self, OperationalMode::Improve)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_display() {
        assert_eq!(OperationalMode::Build.to_string(), "build");
        assert_eq!(OperationalMode::Improve.to_string(), "improve");
    }

    #[test]
    fn mode_from_str() {
        assert_eq!(
            "build".parse::<OperationalMode>().unwrap(),
            OperationalMode::Build
        );
        assert_eq!(
            "m5".parse::<OperationalMode>().unwrap(),
            OperationalMode::Improve
        );
        assert!("unknown".parse::<OperationalMode>().is_err());
    }

    #[test]
    fn mode_properties() {
        assert!(OperationalMode::Build.requires_approval());
        assert!(!OperationalMode::Build.is_autonomous());
        assert!(OperationalMode::Improve.is_autonomous());
        assert_eq!(OperationalMode::Contribute.mode_number(), 4);
    }
}
