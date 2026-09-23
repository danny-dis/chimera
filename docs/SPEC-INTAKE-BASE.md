# Spec intake: first deterministic gate

This is a narrow foundation for the future Ouroboros-inspired discovery and BuildContract flow. It is **not** an ambiguity score, interview, semantic judge, or approved contract.

Run `ghost check --spec examples/concrete-intake.md` to check a spec without creating run state. `ghost run --spec ... --repo ...` and direct `ghost-engine` slice runs use the same gate before creating run logs, worktrees or workers. A blocked spec exits with actionable diagnostics. Dry runs use the same preflight.

Current checks: a `# Spec:` heading is required by the parser; a nonempty `## Goal` and at least one `## Acceptance Criteria` item are required by intake. Empty criteria and a *small exact set* of standalone uncheckable phrases (such as “Make it better” and “Improve UX”) are blocked. A concrete criterion containing those words is not rejected by keyword alone. **Passing means only that these basic structural checks passed; it does not prove a request is clear, safe, or adequately testable.** Other vague wording can pass and requires human review.

Next layer: evidence-backed repository discovery, clarifying questions, an approved versioned BuildContract and explicit criteria-to-test mapping. Do not treat a green intake result or the CLI's current no-op worker pass as approval or completed software.
