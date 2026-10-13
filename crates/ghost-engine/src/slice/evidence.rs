// evidence.rs - The evidence bundle for PR body

use ghost_core::runlog::Verdict;
use ghost_core::worker::UsageReport;

/// Evidence bundle for the PR body
#[derive(Debug, Clone)]
pub struct EvidenceBundle {
    pub spec_title: String,
    pub acceptance_criteria: Vec<String>,
    pub diff_files_changed: usize,
    pub test_verdict: Verdict,
    pub test_output_tail: String,
    pub attempts: u32,
    pub usage: UsageReport,
}

impl EvidenceBundle {
    /// Render the evidence bundle as markdown for the PR body
    pub fn render_markdown(&self) -> String {
        let mut md = String::new();

        // Title
        md.push_str(&format!("# Evidence: {}\n\n", self.spec_title));

        // Acceptance Criteria
        md.push_str("## Acceptance Criteria\n\n");
        for (i, criterion) in self.acceptance_criteria.iter().enumerate() {
            md.push_str(&format!(
                "{}. [ ] {} — not independently assessed\n",
                i + 1,
                criterion
            ));
        }
        md.push('\n');

        // Diff Summary
        md.push_str("## Changes\n\n");
        md.push_str(&format!("- Files changed: {}\n\n", self.diff_files_changed));

        // Test Results
        md.push_str("## Test Results\n\n");
        let verdict_str = match self.test_verdict {
            Verdict::Pass => "✅ **PASS**",
            Verdict::Fail => "❌ **FAIL**",
            Verdict::Escalated => "⚠️ **ESCALATED**",
        };
        md.push_str(&format!("- **Verdict:** {}\n\n", verdict_str));

        md.push_str("### Output (tail)\n\n");
        md.push_str("```\n");
        md.push_str(&self.test_output_tail);
        md.push_str("\n```\n\n");

        // Attempts
        md.push_str("## Attempts\n\n");
        md.push_str(&format!("- Attempts: {}\n\n", self.attempts));

        // Usage / Cost
        md.push_str("## Usage\n\n");
        if let Some(input) = self.usage.input_tokens {
            md.push_str(&format!("- **Input tokens:** {}\n", input));
        }
        if let Some(output) = self.usage.output_tokens {
            md.push_str(&format!("- **Output tokens:** {}\n", output));
        }
        if let Some(cost) = self.usage.cost_usd {
            md.push_str(&format!("- **Cost (USD):** ${:.4}\n", cost));
        }
        if let Some(wall) = self.usage.wall_secs {
            md.push_str(&format!("- **Wall time:** {:.1}s\n", wall));
        }

        md
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::worker::UsageReport;

    #[test]
    fn evidence_render_contains_criteria_and_verdict() {
        let evidence = EvidenceBundle {
            spec_title: "Add Hello Function".to_string(),
            acceptance_criteria: vec![
                "Function hello() returns \"Hello, World!\"".to_string(),
                "Function is public".to_string(),
            ],
            diff_files_changed: 2,
            test_verdict: Verdict::Pass,
            test_output_tail:
                "running 2 tests\ntest test_hello ... ok\n\ntest result: ok. 2 passed".to_string(),
            attempts: 1,
            usage: UsageReport {
                input_tokens: Some(100),
                output_tokens: Some(50),
                cost_usd: Some(0.001),
                wall_secs: Some(5.5),
            },
        };

        let markdown = evidence.render_markdown();

        assert!(markdown.contains("Add Hello Function"));
        assert!(markdown.contains("Function hello() returns \"Hello, World!\""));
        assert!(markdown.contains("Function is public"));
        assert!(markdown.contains("✅"));
        assert!(markdown.contains("Files changed: 2"));
        assert!(markdown.contains("PASS"));
        assert!(markdown.contains("test result: ok"));
        assert!(markdown.contains("Attempts: 1"));
        assert!(markdown.contains("100"));
        assert!(markdown.contains("0.001"));
    }

    #[test]
    fn evidence_render_fail_verdict() {
        let evidence = EvidenceBundle {
            spec_title: "Test".to_string(),
            acceptance_criteria: vec!["Should pass".to_string()],
            diff_files_changed: 1,
            test_verdict: Verdict::Fail,
            test_output_tail: "test failed".to_string(),
            attempts: 2,
            usage: UsageReport::default(),
        };

        let markdown = evidence.render_markdown();

        assert!(markdown.contains("❌"));
        assert!(markdown.contains("FAIL"));
        assert!(markdown.contains("Attempts: 2"));
    }

    #[test]
    fn evidence_render_escalated_verdict() {
        let evidence = EvidenceBundle {
            spec_title: "Test".to_string(),
            acceptance_criteria: vec!["Should pass".to_string()],
            diff_files_changed: 0,
            test_verdict: Verdict::Escalated,
            test_output_tail: "no changes".to_string(),
            attempts: 3,
            usage: UsageReport::default(),
        };

        let markdown = evidence.render_markdown();

        assert!(markdown.contains("⚠️"));
        assert!(markdown.contains("ESCALATED"));
    }

    #[test]
    fn evidence_render_empty_usage() {
        let evidence = EvidenceBundle {
            spec_title: "Test".to_string(),
            acceptance_criteria: vec![],
            diff_files_changed: 0,
            test_verdict: Verdict::Pass,
            test_output_tail: "".to_string(),
            attempts: 1,
            usage: UsageReport::default(),
        };

        let markdown = evidence.render_markdown();

        // Should not panic and should still render
        assert!(markdown.contains("Test"));
        assert!(markdown.contains("PASS"));
    }
}
