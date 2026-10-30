use super::types::{Bindings, Contract, Proposal};
use ghost_core::error::{Error, Result};
use serde_json::json;
use std::collections::BTreeMap;

fn insert(files: &mut BTreeMap<String, Vec<u8>>, path: String, bytes: Vec<u8>) -> Result<()> {
    if bytes.len() > 2 * 1024 * 1024
        || files.values().map(Vec::len).sum::<usize>() + bytes.len() > 4 * 1024 * 1024
    {
        return Err(Error::Validation(
            "compiled app bundle exceeds native input bounds".into(),
        ));
    }
    files.insert(path, bytes);
    Ok(())
}

pub(super) fn render(
    original: &[u8],
    contract_json: &[u8],
    proposal_json: &[u8],
    bindings_json: &[u8],
    contract: &Contract,
    proposal: &Proposal,
    bindings: &Bindings,
) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut files = BTreeMap::new();
    for (path, bytes) in [
        ("original-request.txt", original),
        ("contract.json", contract_json),
        ("proposal.json", proposal_json),
        ("operator-bindings.json", bindings_json),
    ] {
        insert(&mut files, path.into(), bytes.to_vec())?;
    }
    let request = serde_json::to_string(std::str::from_utf8(original).unwrap())?;
    let contract_text = serde_json::to_string(std::str::from_utf8(contract_json).unwrap())?;
    let mut nodes = Vec::new();
    let mut mapping = Vec::new();
    for (index, task) in proposal.tasks.iter().enumerate() {
        let path = format!("specs/task-{:03}.md", index + 1);
        let mut text = format!("# Spec: Approved task {}\n\n## Goal\nApproved task goal: {}\n\n## Context\nProfile: {}\nOriginal request JSON: {}\nApproved contract JSON: {}\n\n## Acceptance Criteria\n",
                               task.id, task.goal, contract.profile, request, contract_text);
        let mut checks = Vec::new();
        for (local, id) in task.requirement_ids.iter().enumerate() {
            let requirement = contract.requirements.iter().find(|r| &r.id == id).unwrap();
            let approved = bindings
                .requirements
                .iter()
                .find(|b| &b.requirement_id == id)
                .unwrap();
            let criterion_id = format!("criterion-{}", local + 1);
            let criterion_text = format!("{}: {}", id, requirement.text);
            text.push_str(&format!("- [ ] {criterion_text}\n"));
            checks.push(
                json!({"criterion_id":criterion_id,"criterion_text":criterion_text,
                               "evaluator_id":approved.evaluator_id,"command":approved.command}),
            );
            mapping.push(
                json!({"requirement_id":id,"task_id":task.id,"criterion_id":criterion_id,
                                "evaluator_id":approved.evaluator_id,"owned_paths":task.owns}),
            );
        }
        text.push_str("\n## Out of Scope\n");
        for excluded in &contract.non_goals {
            text.push_str(&format!(
                "Approved non-goal JSON: {}\n",
                serde_json::to_string(excluded)?
            ));
        }
        insert(&mut files, path.clone(), text.into_bytes())?;
        insert(
            &mut files,
            format!("{path}.checks.json"),
            serde_json::to_vec_pretty(&json!({
                "schema_version":1,"policy_id":bindings.policy_id,"checks":checks
            }))?,
        )?;
        let task_binding = bindings
            .tasks
            .iter()
            .find(|binding| binding.task_id == task.id)
            .unwrap();
        nodes.push(
            json!({"id":task.id,"depends_on":task.depends_on,"spec":path,
                          "test_command":task_binding.test_command,"owns":task.owns}),
        );
    }
    insert(
        &mut files,
        "mapping.json".into(),
        serde_json::to_vec_pretty(&mapping)?,
    )?;
    insert(
        &mut files,
        "plan.json".into(),
        serde_json::to_vec_pretty(&json!({
            "schema_version":1,"nodes":nodes,"final_command":bindings.final_command
        }))?,
    )?;
    Ok(files)
}
