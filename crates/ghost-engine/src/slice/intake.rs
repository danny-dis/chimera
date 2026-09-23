//! Deterministic first-pass spec intake. This is not an LLM ambiguity judge:
//! it checks missing fields and a deliberately small set of wholly vague criteria.

use ghost_core::spec::NLSpec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct ValidationReport {
    pub diagnostics: Vec<Diagnostic>,
}

impl ValidationReport {
    pub fn blocked(&self) -> bool {
        !self.diagnostics.is_empty()
    }

    pub fn summary(&self) -> String {
        self.diagnostics
            .iter()
            .map(|d| format!("{}: {}", d.code, d.message))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Validate the markdown parser's NLSpec representation (`title\\n\\ngoal`).
/// Each wholly vague criterion blocks, even if another criterion is concrete:
/// an uncheckable promise must not silently become an accepted requirement.
pub fn validate(spec: &NLSpec) -> ValidationReport {
    let mut diagnostics = Vec::new();
    let goal = spec.description.split_once("\n\n").map(|(_, g)| g.trim());
    if goal.is_none_or(str::is_empty) {
        diagnostics.push(Diagnostic {
            code: "MISSING_GOAL",
            message: "Add a non-empty ## Goal section explaining what to build.".into(),
        });
    }
    if spec.acceptance_criteria.is_empty() {
        diagnostics.push(Diagnostic {
            code: "MISSING_CRITERIA",
            message: "Add at least one checkable item under ## Acceptance Criteria.".into(),
        });
    }
    for (index, criterion) in spec.acceptance_criteria.iter().enumerate() {
        let normalized = criterion
            .trim()
            .trim_end_matches(['.', '!', '?'])
            .trim()
            .to_lowercase();
        if normalized.is_empty() {
            diagnostics.push(Diagnostic {
                code: "EMPTY_CRITERION",
                message: format!("Acceptance criterion {} is blank.", index + 1),
            });
        } else if matches!(
            normalized.as_str(),
            "make it better"
                | "improve ux"
                | "improve performance"
                | "make the dashboard better"
                | "make it user friendly"
        ) {
            diagnostics.push(Diagnostic {
                code: "UNCHECKABLE_CRITERION",
                message: format!("Acceptance criterion {} ('{}') has no checkable outcome. State what changes and how to verify it.", index + 1, criterion.trim()),
            });
        }
    }
    ValidationReport { diagnostics }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::spec::NLSpec;

    fn spec(goal: &str, criteria: &[&str]) -> NLSpec {
        NLSpec {
            description: format!("Example\n\n{goal}"),
            target_language: None,
            target_platform: None,
            constraints: vec![],
            acceptance_criteria: criteria.iter().map(|s| s.to_string()).collect(),
            references: vec![],
        }
    }

    #[test]
    fn empty_goal_is_blocked_with_actionable_diagnostic() {
        let report = validate(&spec("", &["hello() returns Hello"]));
        assert!(report.blocked());
        assert!(report
            .diagnostics
            .iter()
            .any(|d| d.code == "MISSING_GOAL" && d.message.contains("## Goal")));
    }

    #[test]
    fn missing_criteria_are_blocked() {
        let report = validate(&spec("Add hello()", &[]));
        assert!(report.blocked());
        assert!(report
            .diagnostics
            .iter()
            .any(|d| d.code == "MISSING_CRITERIA"));
    }

    #[test]
    fn vague_only_criterion_is_blocked() {
        let report = validate(&spec("Improve the dashboard", &["Make it better"]));
        assert!(report.blocked());
        assert!(report
            .diagnostics
            .iter()
            .any(|d| d.code == "UNCHECKABLE_CRITERION"));
    }

    #[test]
    fn vague_criterion_is_not_hidden_by_a_concrete_one() {
        let report = validate(&spec(
            "Improve the dashboard",
            &["Make it better", "Status appears on a 375px viewport"],
        ));
        assert!(report.blocked());
    }

    #[test]
    fn concrete_criteria_pass_without_claiming_semantic_proof() {
        let report = validate(&spec(
            "Show status on mobile",
            &["Status appears on a 375px viewport"],
        ));
        assert!(!report.blocked());
        assert!(report.diagnostics.is_empty());
    }

    #[test]
    fn words_inside_a_concrete_criterion_are_not_a_keyword_blacklist() {
        let report = validate(&spec(
            "Improve the dashboard",
            &["Improve UX by showing the last error on 375px screens"],
        ));
        assert!(!report.blocked());
    }
}
