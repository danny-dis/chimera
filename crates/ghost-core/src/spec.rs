// spec.rs - Specification layer (NLSpec, Gherkin, PRD)

use serde::{Deserialize, Serialize};

/// A Natural Language Specification — the primary input format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NLSpec {
    /// The natural language description of what to build
    pub description: String,
    /// Target language/framework
    pub target_language: Option<String>,
    /// Target platform
    pub target_platform: Option<String>,
    /// Constraints and requirements
    pub constraints: Vec<String>,
    /// Acceptance criteria
    pub acceptance_criteria: Vec<String>,
    /// References to existing codebases
    pub references: Vec<String>,
}

impl NLSpec {
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            target_language: None,
            target_platform: None,
            constraints: Vec::new(),
            acceptance_criteria: Vec::new(),
            references: Vec::new(),
        }
    }

    pub fn with_language(mut self, lang: impl Into<String>) -> Self {
        self.target_language = Some(lang.into());
        self
    }

    pub fn with_platform(mut self, platform: impl Into<String>) -> Self {
        self.target_platform = Some(platform.into());
        self
    }

    pub fn add_constraint(mut self, constraint: impl Into<String>) -> Self {
        self.constraints.push(constraint.into());
        self
    }

    pub fn add_acceptance(mut self, criterion: impl Into<String>) -> Self {
        self.acceptance_criteria.push(criterion.into());
        self
    }

    pub fn add_reference(mut self, reference: impl Into<String>) -> Self {
        self.references.push(reference.into());
        self
    }
}

/// A Gherkin scenario for behavior specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GherkinScenario {
    /// Scenario name
    pub name: String,
    /// Given clauses (preconditions)
    pub given: Vec<String>,
    /// When clauses (actions)
    pub when: Vec<String>,
    /// Then clauses (expected outcomes)
    pub then: Vec<String>,
}

impl GherkinScenario {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            given: Vec::new(),
            when: Vec::new(),
            then: Vec::new(),
        }
    }

    pub fn given(mut self, precondition: impl Into<String>) -> Self {
        self.given.push(precondition.into());
        self
    }

    pub fn when(mut self, action: impl Into<String>) -> Self {
        self.when.push(action.into());
        self
    }

    pub fn then(mut self, outcome: impl Into<String>) -> Self {
        self.then.push(outcome.into());
        self
    }
}

/// Product Requirements Document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PRD {
    /// Project name
    pub name: String,
    /// Problem statement
    pub problem: String,
    /// Proposed solution
    pub solution: String,
    /// Target users
    pub target_users: Vec<String>,
    /// Success metrics
    pub success_metrics: Vec<String>,
    /// Non-goals (explicitly out of scope)
    pub non_goals: Vec<String>,
    /// Related Gherkin scenarios
    pub scenarios: Vec<GherkinScenario>,
}

impl PRD {
    pub fn new(
        name: impl Into<String>,
        problem: impl Into<String>,
        solution: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            problem: problem.into(),
            solution: solution.into(),
            target_users: Vec::new(),
            success_metrics: Vec::new(),
            non_goals: Vec::new(),
            scenarios: Vec::new(),
        }
    }

    pub fn add_scenario(mut self, scenario: GherkinScenario) -> Self {
        self.scenarios.push(scenario);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nlspec_builder() {
        let spec = NLSpec::new("Build a REST API")
            .with_language("rust")
            .with_platform("linux")
            .add_constraint("Must use Axum")
            .add_acceptance("Returns 200 OK");
        assert_eq!(spec.target_language.as_deref(), Some("rust"));
        assert_eq!(spec.constraints.len(), 1);
    }

    #[test]
    fn gherkin_scenario() {
        let scenario = GherkinScenario::new("API health check")
            .given("the server is running")
            .when("I GET /health")
            .then("I receive 200 OK");
        assert_eq!(scenario.given.len(), 1);
        assert_eq!(scenario.then.len(), 1);
    }

    #[test]
    fn prd_builder() {
        let prd = PRD::new("MyApp", "Problem", "Solution")
            .add_scenario(GherkinScenario::new("Basic flow"));
        assert_eq!(prd.name, "MyApp");
        assert_eq!(prd.scenarios.len(), 1);
    }
}
