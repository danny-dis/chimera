// governance.rs - Governance layer (gates, RBAC, perimeter)

use serde::{Deserialize, Serialize};
use std::fmt;

/// Approval gates (G0-G6) from the specification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Gate {
    /// G0: Spec validation — is the input spec valid?
    SpecValidation,
    /// G1: Budget check — is budget available?
    BudgetCheck,
    /// G2: Scope check — is this in scope?
    ScopeCheck,
    /// G3: Security scan — is this safe to execute?
    SecurityScan,
    /// G4: Quality bar — does output meet quality standards?
    QualityBar,
    /// G5: Human approval — does a human approve this action?
    HumanApproval,
    /// G6: Deployment — is deployment authorized?
    Deployment,
}

impl std::fmt::Display for Gate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Gate::SpecValidation => write!(f, "G0_spec_validation"),
            Gate::BudgetCheck => write!(f, "G1_budget_check"),
            Gate::ScopeCheck => write!(f, "G2_scope_check"),
            Gate::SecurityScan => write!(f, "G3_security_scan"),
            Gate::QualityBar => write!(f, "G4_quality_bar"),
            Gate::HumanApproval => write!(f, "G5_human_approval"),
            Gate::Deployment => write!(f, "G6_deployment"),
        }
    }
}

impl std::str::FromStr for Gate {
    type Err = crate::error::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "G0" | "spec_validation" => Ok(Gate::SpecValidation),
            "G1" | "budget_check" => Ok(Gate::BudgetCheck),
            "G2" | "scope_check" => Ok(Gate::ScopeCheck),
            "G3" | "security_scan" => Ok(Gate::SecurityScan),
            "G4" | "quality_bar" => Ok(Gate::QualityBar),
            "G5" | "human_approval" => Ok(Gate::HumanApproval),
            "G6" | "deployment" => Ok(Gate::Deployment),
            _ => Err(crate::error::Error::Validation(format!(
                "Unknown gate: {}",
                s
            ))),
        }
    }
}

impl Gate {
    /// Get the gate number (0-6)
    pub fn number(&self) -> u8 {
        match self {
            Gate::SpecValidation => 0,
            Gate::BudgetCheck => 1,
            Gate::ScopeCheck => 2,
            Gate::SecurityScan => 3,
            Gate::QualityBar => 4,
            Gate::HumanApproval => 5,
            Gate::Deployment => 6,
        }
    }
}

/// Gate evaluation result
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GateStatus {
    /// Gate passed — execution may proceed
    Passed,
    /// Gate failed — execution must stop
    Failed(String),
    /// Gate requires human decision
    Pending,
}

impl GateStatus {
    pub fn is_passed(&self) -> bool {
        matches!(self, GateStatus::Passed)
    }

    pub fn is_failed(&self) -> bool {
        matches!(self, GateStatus::Failed(_))
    }
}

/// Roles for RBAC
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Can submit jobs and approve gates
    Operator,
    /// Can configure the factory and manage users,
    Admin,
    /// Read-only access to monitoring
    Viewer,
}

impl std::fmt::Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Role::Operator => write!(f, "operator"),
            Role::Admin => write!(f, "admin"),
            Role::Viewer => write!(f, "viewer"),
        }
    }
}

impl std::str::FromStr for Role {
    type Err = crate::error::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "operator" => Ok(Role::Operator),
            "admin" => Ok(Role::Admin),
            "viewer" => Ok(Role::Viewer),
            _ => Err(crate::error::Error::Validation(format!(
                "Unknown role: {}",
                s
            ))),
        }
    }
}

/// Budget tracker for cost control (from Ouroboros pattern)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Budget {
    /// Maximum tokens allowed
    pub max_tokens: u64,
    /// Tokens consumed so far
    pub consumed_tokens: u64,
    /// Maximum cost in cents
    pub max_cost_cents: u64,
    /// Cost incurred in cents
    pub incurred_cost_cents: u64,
}

impl Budget {
    pub fn new(max_tokens: u64, max_cost_cents: u64) -> Self {
        Self {
            max_tokens,
            consumed_tokens: 0,
            max_cost_cents,
            incurred_cost_cents: 0,
        }
    }

    /// Check if budget allows a request
    pub fn can_afford(&self, estimated_tokens: u64, estimated_cost_cents: u64) -> bool {
        self.consumed_tokens + estimated_tokens <= self.max_tokens
            && self.incurred_cost_cents + estimated_cost_cents <= self.max_cost_cents
    }

    /// Record consumption
    pub fn record(&mut self, tokens: u64, cost_cents: u64) {
        self.consumed_tokens += tokens;
        self.incurred_cost_cents += cost_cents;
    }

    /// Get remaining budget as a fraction (0.0 to 1.0)
    pub fn remaining_fraction(&self) -> f64 {
        let token_frac = 1.0 - (self.consumed_tokens as f64 / self.max_tokens as f64);
        let cost_frac = 1.0 - (self.incurred_cost_cents as f64 / self.max_cost_cents as f64);
        token_frac.min(cost_frac).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_from_str() {
        assert_eq!("G0".parse::<Gate>().unwrap(), Gate::SpecValidation);
        assert_eq!(
            "human_approval".parse::<Gate>().unwrap(),
            Gate::HumanApproval
        );
        assert!("invalid".parse::<Gate>().is_err());
    }

    #[test]
    fn role_from_str() {
        assert_eq!("operator".parse::<Role>().unwrap(), Role::Operator);
        assert_eq!("admin".parse::<Role>().unwrap(), Role::Admin);
    }

    #[test]
    fn budget_tracking() {
        let mut budget = Budget::new(1000, 100);
        assert!(budget.can_afford(500, 50));
        budget.record(500, 50);
        assert_eq!(budget.consumed_tokens, 500);
        assert_eq!(budget.incurred_cost_cents, 50);
        assert!(!budget.can_afford(600, 60));
    }

    #[test]
    fn gate_status() {
        assert!(GateStatus::Passed.is_passed());
        assert!(GateStatus::Failed("x".into()).is_failed());
        assert!(!GateStatus::Pending.is_passed());
    }
}
