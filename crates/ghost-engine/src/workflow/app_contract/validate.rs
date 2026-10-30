use super::types::{Bindings, Contract, Proposal};
use crate::slice::intake;
use ghost_core::error::{Error, Result};
use ghost_core::spec::NLSpec;
use ghost_core::workflow::{Workflow, WorkflowTask};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

fn ensure(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(Error::Validation(message.to_owned()))
    }
}

fn nonblank(value: &str, limit: usize, label: &str) -> Result<()> {
    ensure(
        !value.trim().is_empty() && value.len() <= limit,
        &format!("{label} must be nonblank and at most {limit} UTF-8 bytes"),
    )
}

fn single_line(value: &str, limit: usize, label: &str) -> Result<()> {
    nonblank(value, limit, label)?;
    ensure(
        !value
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')),
        &format!("{label} must be a single line without control characters"),
    )
}

fn text(value: &str, label: &str) -> Result<()> {
    single_line(value, 8192, label)?;
    ensure(value.trim() == value, &format!("{label} must be trimmed"))
}

fn id(value: &str) -> Result<()> {
    ensure(
        !value.is_empty()
            && value.len() <= 64
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')),
        "IDs must contain 1..64 ASCII alphanumeric, underscore or hyphen characters",
    )
}

fn command(value: &str) -> Result<()> {
    nonblank(value, 16384, "operator command")?;
    ensure(
        !value.contains('\0'),
        "operator commands must not contain NUL",
    )
}

fn ownership_key(value: &str) -> Result<String> {
    ensure(
        !value.is_empty()
            && value.len() <= 240
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/')),
        "ownership paths must contain 1..240 safe ASCII relative-path characters",
    )?;
    let path = value.strip_suffix('/').unwrap_or(value);
    for segment in path.split('/') {
        let lower = segment.to_ascii_lowercase();
        let stem = lower.split('.').next().unwrap_or("");
        let numbered_device = stem.len() == 4
            && (stem.starts_with("com") || stem.starts_with("lpt"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9');
        ensure(
            !segment.is_empty()
                && !matches!(lower.as_str(), "." | ".." | ".git")
                && !segment.ends_with('.')
                && !matches!(stem, "aux" | "con" | "prn" | "nul")
                && !numbered_device,
            "ownership path contains an empty, reserved or aliased segment",
        )?;
    }
    Ok(path.to_ascii_lowercase())
}

fn overlaps(left: &str, right: &str) -> bool {
    left == right
        || left
            .strip_prefix(right)
            .is_some_and(|tail| tail.starts_with('/'))
        || right
            .strip_prefix(left)
            .is_some_and(|tail| tail.starts_with('/'))
}

pub(super) fn validate(
    original: &[u8],
    contract: &Contract,
    proposal: &Proposal,
    bindings: &Bindings,
    contract_json: &[u8],
    proposal_json: &[u8],
) -> Result<()> {
    ensure(
        contract.schema_version == 1
            && proposal.schema_version == 1
            && bindings.schema_version == 1,
        "contract, proposal and bindings must use schema version 1",
    )?;
    ensure(
        contract.profile == "python-sqlite-web-v1",
        "unsupported app profile",
    )?;
    let pinned = [
        (contract.original_request_sha256.as_str(), original),
        (bindings.contract_sha256.as_str(), contract_json),
        (bindings.proposal_sha256.as_str(), proposal_json),
    ];
    // Validate every literal before computing any digest; never normalize a pin.
    for (pin, _) in &pinned {
        ensure(
            pin.len() == 64
                && pin
                    .bytes()
                    .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f')),
            "SHA256 pins must be exactly 64 lowercase hexadecimal ASCII characters",
        )?;
    }
    for (pin, bytes) in pinned {
        ensure(
            pin == format!("{:x}", Sha256::digest(bytes)),
            "input bytes do not match their SHA256 pin",
        )?;
    }
    ensure(
        (1..=256).contains(&contract.requirements.len()),
        "contract must contain 1..256 requirements",
    )?;
    ensure(
        (1..=64).contains(&proposal.tasks.len()),
        "proposal must contain 1..64 tasks",
    )?;
    text(&contract.title, "contract title")?;
    text(&contract.goal, "contract goal")?;
    for value in contract.assumptions.iter().chain(&contract.non_goals) {
        nonblank(value, 8192, "assumption or non-goal")?;
    }
    single_line(&bindings.policy_id, 256, "policy ID")?;
    command(&bindings.final_command)?;

    let mut requirement_ids = HashSet::new();
    for requirement in &contract.requirements {
        id(&requirement.id)?;
        text(&requirement.text, "requirement text")?;
        ensure(
            requirement_ids.insert(requirement.id.as_str()),
            "duplicate requirement ID",
        )?;
    }
    let report = intake::validate(&NLSpec {
        description: format!("{}\n\n{}", contract.title, contract.goal),
        target_language: None,
        target_platform: None,
        constraints: vec![],
        acceptance_criteria: contract
            .requirements
            .iter()
            .map(|r| r.text.clone())
            .collect(),
        references: vec![],
    });
    ensure(!report.blocked(), &report.summary())?;
    let mut task_ids = HashSet::new();
    let mut assigned_requirements = HashSet::new();
    let mut owners: Vec<String> = Vec::new();
    let mut workflow = Workflow::new("app-contract-validation");
    for task in &proposal.tasks {
        id(&task.id)?;
        ensure(task_ids.insert(task.id.as_str()), "duplicate task ID")?;
        text(&task.goal, "task goal")?;
        ensure(
            (1..=64).contains(&task.owns.len()),
            "each task must own 1..64 paths",
        )?;
        ensure(
            owners.len() + task.owns.len() <= 256,
            "at most 256 ownership paths are allowed",
        )?;
        for path in &task.owns {
            let key = ownership_key(path)?;
            ensure(
                !owners.iter().any(|previous| overlaps(previous, &key)),
                "ownership paths overlap or alias case-insensitively",
            )?;
            owners.push(key);
        }
        ensure(
            !task.requirement_ids.is_empty(),
            "every task requires at least one approved requirement",
        )?;
        for requirement_id in &task.requirement_ids {
            ensure(
                requirement_ids.contains(requirement_id.as_str()),
                "task references an unknown requirement",
            )?;
            ensure(
                assigned_requirements.insert(requirement_id.as_str()),
                "requirement must be assigned to exactly one task without duplicate references",
            )?;
        }
        let mut dependencies = HashSet::new();
        for dependency in &task.depends_on {
            id(dependency)?;
            ensure(
                dependencies.insert(dependency.as_str()),
                "duplicate dependency ID",
            )?;
        }
        let mut native_task = WorkflowTask::new(task.id.clone(), "app-contract");
        native_task.depends_on = task.depends_on.clone();
        workflow.tasks.push(native_task);
    }
    ensure(
        assigned_requirements == requirement_ids,
        "every requirement must be assigned to exactly one task",
    )?;
    workflow
        .validate()
        .map_err(|error| Error::Validation(error.to_string()))?;

    let mut bound_requirements = HashSet::new();
    for binding in &bindings.requirements {
        ensure(
            requirement_ids.contains(binding.requirement_id.as_str()),
            "binding references an unknown requirement",
        )?;
        ensure(
            bound_requirements.insert(binding.requirement_id.as_str()),
            "duplicate requirement binding",
        )?;
        single_line(&binding.evaluator_id, 256, "evaluator ID")?;
        command(&binding.command)?;
    }
    ensure(
        bound_requirements == requirement_ids,
        "every requirement must have exactly one check binding",
    )?;
    let mut bound_tasks = HashSet::new();
    for binding in &bindings.tasks {
        ensure(
            task_ids.contains(binding.task_id.as_str()),
            "binding references an unknown task",
        )?;
        ensure(
            bound_tasks.insert(binding.task_id.as_str()),
            "duplicate task binding",
        )?;
        command(&binding.test_command)?;
    }
    ensure(
        bound_tasks == task_ids,
        "every task must have exactly one regression binding",
    )?;
    Ok(())
}
