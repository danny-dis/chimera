use ghost_core::error::{Error, Result};
use ghost_engine::slice::{intake, specparse};
use std::path::Path;

/// Read-only preflight shared by `ghost check` and `ghost run`.
pub fn check_spec(path: &Path) -> Result<intake::ValidationReport> {
    let spec = specparse::parse(path)?;
    Ok(intake::validate(&spec))
}

pub fn check_command(path: &Path) -> Result<()> {
    let report = check_spec(path)?;
    if report.blocked() {
        return Err(Error::Validation(report.summary()));
    }
    println!("Spec intake passed (structural checks only; not semantic approval).");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_rejects_vague_spec_without_writing_anything() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vague.md");
        std::fs::write(&path, "# Spec: Dashboard\n## Goal\nImprove dashboard\n## Acceptance Criteria\n- [ ] Make it better\n").unwrap();
        let report = check_spec(&path).unwrap();
        assert!(report.blocked());
        assert!(report.summary().contains("UNCHECKABLE_CRITERION"));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn check_accepts_concrete_spec() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("concrete.md");
        std::fs::write(&path, "# Spec: Dashboard\n## Goal\nShow status on mobile\n## Acceptance Criteria\n- [ ] Status appears on a 375px viewport\n").unwrap();
        assert!(!check_spec(&path).unwrap().blocked());
    }
}
