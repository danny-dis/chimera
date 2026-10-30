// specparse.rs - Minimal spec parser for NLSpec markdown files

use ghost_core::error::Result;
use ghost_core::spec::NLSpec;
use std::path::Path;

/// Parse a markdown NLSpec file into NLSpec
pub fn parse(path: &Path) -> Result<NLSpec> {
    let content = std::fs::read_to_string(path).map_err(ghost_core::error::Error::Io)?;

    let lines: Vec<&str> = content.lines().collect();

    let mut title = None;

    // Parse sections
    let mut goal_text = String::new();
    let mut context_lines = Vec::new();
    let mut acceptance_criteria = Vec::new();
    let mut out_of_scope_lines = Vec::new();

    let mut current_section = Some("context");
    let mut seen_sections = std::collections::HashSet::new();
    let mut fence: Option<(char, usize)> = None;

    for line in &lines {
        let trimmed = line.trim();
        let marker = trimmed.chars().next().filter(|c| matches!(c, '`' | '~'));
        let width = marker.map_or(0, |c| trimmed.chars().take_while(|x| *x == c).count());
        let fenced = if let Some((delimiter, minimum)) = fence {
            if marker == Some(delimiter) && width >= minimum && trimmed[width..].trim().is_empty() {
                fence = None;
            }
            true
        } else {
            let opening = width >= 3 && (marker == Some('~') || !trimmed[width..].contains('`'));
            if opening {
                fence = marker.map(|c| (c, width));
            }
            opening
        };
        if fenced {
            if current_section == Some("out_of_scope") {
                out_of_scope_lines.push(format!("OUT OF SCOPE: {line}"));
            } else {
                context_lines.push((*line).to_string());
            }
            continue;
        }
        if trimmed.starts_with("# Spec:") {
            if title.is_some() {
                return Err(ghost_core::error::Error::Validation(
                    "Duplicate # Spec: header".into(),
                ));
            }
            title = Some(trimmed.trim_start_matches("# Spec:").trim().to_string());
            continue;
        }
        let section = match trimmed {
            "## Goal" => Some("goal"),
            "## Context" => Some("context"),
            "## Acceptance Criteria" => Some("acceptance"),
            "## Out of Scope" => Some("out_of_scope"),
            _ => None,
        };
        if let Some(section) = section {
            if !seen_sections.insert(section) {
                return Err(ghost_core::error::Error::Validation(format!(
                    "Duplicate {trimmed} section"
                )));
            }
            current_section = Some(section);
            continue;
        }
        if trimmed.starts_with("## ") {
            current_section = Some("context");
            context_lines.push(trimmed.to_string());
            continue;
        }

        // Parse content based on current section
        match current_section {
            Some("goal") => {
                if !trimmed.is_empty() {
                    if !goal_text.is_empty() {
                        goal_text.push(' ');
                    }
                    goal_text.push_str(trimmed);
                }
            }
            Some("context") => {
                if trimmed.starts_with("- ") {
                    context_lines.push(trimmed.trim_start_matches("- ").to_string());
                } else if !trimmed.is_empty() {
                    context_lines.push(trimmed.to_string());
                }
            }
            Some("acceptance") => {
                if trimmed.starts_with("- [ ] ") {
                    acceptance_criteria.push(trimmed.trim_start_matches("- [ ] ").to_string());
                } else if trimmed.starts_with("- ") {
                    // Also accept items without checkbox
                    acceptance_criteria.push(trimmed.trim_start_matches("- ").to_string());
                } else if !trimmed.is_empty() {
                    acceptance_criteria.push(trimmed.to_string());
                }
            }
            Some("out_of_scope") => {
                if trimmed.starts_with("- ") {
                    out_of_scope_lines.push(format!(
                        "OUT OF SCOPE: {}",
                        trimmed.trim_start_matches("- ")
                    ));
                } else if !trimmed.is_empty() {
                    out_of_scope_lines.push(format!("OUT OF SCOPE: {}", trimmed));
                }
            }
            _ => {}
        }
    }

    if fence.is_some() {
        return Err(ghost_core::error::Error::Validation(
            "Unclosed Markdown fence".into(),
        ));
    }
    let title = title.ok_or_else(|| {
        ghost_core::error::Error::Validation("No '# Spec:' header found in spec file".into())
    })?;
    // Build description: title + goal
    let mut description = title;
    if !goal_text.is_empty() {
        description.push_str("\n\n");
        description.push_str(&goal_text);
    }

    // Constraints = context + out_of_scope
    let mut constraints = context_lines;
    constraints.extend(out_of_scope_lines);

    Ok(NLSpec {
        description,
        target_language: None,
        target_platform: None,
        constraints,
        acceptance_criteria,
        references: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn specparse_roundtrip() {
        let spec_content = r#"# Spec: Add Hello Function

## Goal
Create a simple hello world function that returns a greeting string.

## Context
- Use Rust
- Function should be in src/lib.rs
- No external dependencies

## Acceptance Criteria
- [ ] Function hello() returns "Hello, World!"
- [ ] Function is public
- [ ] Unit test passes

## Out of Scope
- CLI argument parsing
- Configuration files
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(spec_content.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let parsed = parse(temp_file.path()).unwrap();

        assert_eq!(parsed.acceptance_criteria.len(), 3);
        assert!(parsed
            .acceptance_criteria
            .contains(&"Function hello() returns \"Hello, World!\"".to_string()));
        assert!(parsed
            .acceptance_criteria
            .contains(&"Function is public".to_string()));
        assert!(parsed
            .acceptance_criteria
            .contains(&"Unit test passes".to_string()));

        // Check constraints include context and out-of-scope
        assert!(parsed.constraints.iter().any(|c| c.contains("Use Rust")));
        assert!(parsed
            .constraints
            .iter()
            .any(|c| c.contains("OUT OF SCOPE: CLI argument parsing")));
        assert!(parsed
            .constraints
            .iter()
            .any(|c| c.contains("OUT OF SCOPE: Configuration files")));

        // Check description includes title and goal
        assert!(parsed.description.contains("Add Hello Function"));
        assert!(parsed
            .description
            .contains("Create a simple hello world function"));
    }

    #[test]
    fn specparse_missing_sections() {
        let spec_content = r#"# Spec: Minimal Spec

## Goal
Just a goal.

## Acceptance Criteria
- [ ] Criterion 1
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(spec_content.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let parsed = parse(temp_file.path()).unwrap();

        assert_eq!(parsed.acceptance_criteria.len(), 1);
        assert_eq!(parsed.acceptance_criteria[0], "Criterion 1");
        assert!(parsed.constraints.is_empty());
        assert!(parsed.description.contains("Minimal Spec"));
        assert!(parsed.description.contains("Just a goal"));
    }

    #[test]
    fn specparse_no_spec_header_errors() {
        let spec_content = r#"## Goal
No spec header here.

## Acceptance Criteria
- [ ] Criterion 1
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(spec_content.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let result = parse(temp_file.path());
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("No '# Spec:' header"));
    }

    #[test]
    fn specparse_acceptance_without_checkbox() {
        let spec_content = r#"# Spec: Test

## Goal
Test

## Acceptance Criteria
- [ ] With checkbox
- Without checkbox
  - [ ] Another with checkbox
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(spec_content.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let parsed = parse(temp_file.path()).unwrap();

        assert_eq!(parsed.acceptance_criteria.len(), 3);
        assert!(parsed
            .acceptance_criteria
            .contains(&"With checkbox".to_string()));
        assert!(parsed
            .acceptance_criteria
            .contains(&"Without checkbox".to_string()));
        assert!(parsed
            .acceptance_criteria
            .contains(&"Another with checkbox".to_string()));
    }
}
